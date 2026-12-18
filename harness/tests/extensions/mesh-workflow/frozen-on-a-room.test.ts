/**
 * A room's session its node freezes at a park, through the extension:
 * before the freeze its log holds what a parked quit leaves and no
 * connection to its node stands; at the thaw it says it is awake on
 * connections of its own and keeps what was sent to it meanwhile.
 */

import { existsSync, mkdirSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
	type Freezing,
	SESSION_FREEZING,
	SESSION_THAWED,
	type Thawed,
} from "../../../lib/internal/session/freeze.ts";
import { PARKING } from "../../../lib/internal/session/park.ts";
import { ENVELOPE, type Message } from "../../../lib/mesh/message.ts";
import { LEASES_KEPT } from "../../../lib/mesh/worker-leases.ts";
import { PRESENCE_KEPT } from "../../../lib/mesh/worker-presences.ts";
import {
	agreed,
	dir,
	type Node,
	node,
	useStandInNode,
} from "../../support/worker-node.ts";
import { fixture, noNode, session, startSession } from "./support/mesh.ts";

useStandInNode();

afterEach(() => {
	vi.restoreAllMocks();
});

const room = () => ({
	...noNode(),
	MYCELIUM_WORKER_SOCKET: join(dir, "worker.sock"),
});

/** A presence as the node is said one. */
type Said = {
	Presence?: { presence?: { session?: string; state?: string } };
	Watch?: { since?: string; recent?: number };
};

/** Each presence of this session the node was said, in order. */
const presences = (held: Node) =>
	held.connections.flatMap((on) =>
		on.said.flatMap((said) => {
			const presence = (said as Said).Presence?.presence;
			return presence?.session === session ? [presence] : [];
		}),
	);

/** How many of the node's connections still stand. */
const standing = (held: Node) =>
	held.connections.filter((on) => !on.socket.destroyed).length;

/** A message a peer sent this session, as its node holds it. */
const sentTo = (text: string): Message => ({
	v: ENVELOPE,
	id: `${Date.now()}-KP0L6A-7-93f450e9`,
	at: new Date().toISOString(),
	from: "KP0L6A",
	to: ["*"],
	intent: "fyi",
	text,
	pid: 7,
});

/** A session on a room, parked, with what its node holds for its watch. */
async function parkedOnARoom() {
	// Another account keeps the node's store, as on a room.
	vi.spyOn(process, "getuid").mockReturnValue((process.getuid?.() ?? 0) + 1);
	mkdirSync(join(fixture.paths.mesh, "presence"), { recursive: true });
	const holds: Message[] = [];
	const held = await node((asked, on) =>
		"Watch" in asked
			? [
					'{"Ok":"Watching"}',
					JSON.stringify({ MessagesChanged: { messages: holds } }),
				]
			: agreed()(asked, on),
	);
	const started = await startSession(room());
	await vi.waitFor(() =>
		expect(
			held.connections,
			"its presence held and its watch open",
		).toHaveLength(2),
	);
	started.emit(PARKING, { session, addresses: [] });
	await vi.waitFor(() =>
		expect(presences(held).at(-1)?.state, "it says it parked").toBe("parked"),
	);
	const freeze = async () => {
		const freezing: Freezing = { session, ctx: {} as never, before: [] };
		started.emit(SESSION_FREEZING, freezing);
		await Promise.all(freezing.before);
	};
	const thaw = async () => {
		const thawed: Thawed = {
			session,
			ctx: {} as never,
			frozenMs: 9_000,
			after: [],
		};
		started.emit(SESSION_THAWED, thawed);
		await Promise.all(thawed.after);
	};
	return { held, holds, freeze, thaw, ...started };
}

const left = (
	entries: readonly { type: string; data: unknown }[],
	type: string,
) =>
	entries
		.filter((one) => one.type === type)
		.map((one) => one.data as Record<string, unknown>);

describe("a room's session its node freezes at a park", () => {
	it("leaves its presence and its leases in its log, then holds no connection to its node", async () => {
		const { held, freeze, entries } = await parkedOnARoom();

		await freeze();

		expect(left(entries, PRESENCE_KEPT)).toEqual([
			{
				presence: expect.objectContaining({ session, state: "parked" }),
				at: expect.any(String),
				machine: expect.any(String),
			},
		]);
		expect(left(entries, LEASES_KEPT)).toEqual([{ leases: [] }]);
		await vi.waitFor(() =>
			expect(standing(held), "its node hears every one hang up").toBe(0),
		);
		expect(
			presences(held).at(-1)?.state,
			"parked is the last it said: no end, as a quit says none of a park",
		).toBe("parked");
	});

	it("says it is awake on connections of its own at the thaw, its log marked taken", async () => {
		const { held, freeze, thaw, entries } = await parkedOnARoom();
		await freeze();
		await vi.waitFor(() => expect(standing(held)).toBe(0));
		const before = presences(held).length;

		await thaw();

		await vi.waitFor(() =>
			expect(held.connections, "its presence and its watch again").toHaveLength(
				4,
			),
		);
		expect(presences(held).slice(before).at(-1)?.state).not.toBe("parked");
		expect(
			left(entries, PRESENCE_KEPT).map((data) => Object.keys(data)),
			"what it left is marked taken, as a start marks it",
		).toEqual([["presence", "at", "machine"], ["taken"]]);
	});

	it("keeps what was sent to it while it stood frozen", async () => {
		const { held, holds, freeze, thaw } = await parkedOnARoom();
		await freeze();
		await vi.waitFor(() => expect(standing(held)).toBe(0));
		const meanwhile = sentTo("the build you waited on is green");
		holds.push(meanwhile);

		await thaw();

		await vi.waitFor(() =>
			expect(
				existsSync(
					join(fixture.paths.mesh, "messages", `${meanwhile.id}.json`),
				),
				"kept where the session reads its messages",
			).toBe(true),
		);
	});

	it("freezes for no other session's freeze said on its bus", async () => {
		const { held, emit, entries } = await parkedOnARoom();
		const freezing: Freezing = {
			session: "another-session",
			ctx: {} as never,
			before: [],
		};

		emit(SESSION_FREEZING, freezing);
		await Promise.all(freezing.before);

		expect(left(entries, PRESENCE_KEPT)).toEqual([]);
		expect(standing(held)).toBe(2);
	});

	it("hears no freeze once its runtime has shut down, which a reload's next one hears for itself", async () => {
		const { emit, fire } = await parkedOnARoom();
		await fire("session_shutdown", { reason: "reload" });
		const freezing: Freezing = { session, ctx: {} as never, before: [] };

		emit(SESSION_FREEZING, freezing);

		expect(freezing.before, "nothing of the old runtime joins").toEqual([]);
	});
});
