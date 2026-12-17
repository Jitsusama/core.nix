/**
 * An ordered carry that stands, through a whole session: the time it
 * stands until reaches the ordering only through the steer the session
 * takes, its withdrawal only through the same inbox, and the look
 * again only through the turn's end and the looks' clock. With any of
 * those dropped, every part still passes on its own.
 */

import {
	existsSync,
	mkdirSync,
	readFileSync,
	renameSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, describe, expect, it, vi } from "vitest";
import { LOOKS_CHECK_MS } from "../../../extensions/mesh-workflow/peer/looks.ts";
import type { MeshState } from "../../../extensions/mesh-workflow/peer/mesh.ts";
import { keepLooksClock } from "../../../extensions/mesh-workflow/peer/start-looks.ts";
import { type Host, installHost } from "../../../lib/core/session/host.ts";
import { refusedFileOf } from "../../../lib/internal/carry/ordered.ts";
import { closeLanded } from "../../../lib/internal/carry/under-way.ts";
import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import { sessionRegistryDir } from "../../../lib/internal/quest/sessions/loaded.ts";
import { questWorkspacesRoot } from "../../../lib/internal/quest/workspace/workspace-root.ts";
import { letIn } from "../../../lib/internal/session/turned-away.ts";
import type { Peer } from "../../../lib/mesh/peer.ts";
import { inboxOf } from "../../../lib/mesh/steer.ts";
import { endTurn } from "../../support/turn-end.ts";
import { until } from "../../support/until.ts";
import { fixture, session, startSession } from "./support/mesh.ts";

const QUEST = "QEST-20261217-0RD3RS";

/** How often the session looks at its inboxes again, here. */
const LOOK_MS = 200;

/** What the session refuses a node's carry for while a window views it. */
const WINDOW = "a window is open on it";

const loaded = () => join(sessionRegistryDir(), `${session}.json`);

/** Why the session refused its carry, once it has; nothing before. */
function refusedFor(): string | undefined {
	const handover = join(
		questWorkspacesRoot(),
		QUEST,
		"handover",
		thisMachine(),
	);
	const file = refusedFileOf(handover, session);
	if (!existsSync(file)) return undefined;
	return JSON.parse(readFileSync(file, "utf8")).why;
}

let unhosted: () => void = () => undefined;

afterEach(() => {
	vi.useRealTimers();
	unhosted();
	unhosted = () => undefined;
	closeLanded(session);
	letIn(session);
	rmSync(loaded(), { force: true });
	rmSync(join(questWorkspacesRoot(), QUEST), { recursive: true, force: true });
});

/**
 * The session started idle on a hypha with a window viewing it, which
 * a test closes, and what puts its node's steers in its inbox.
 */
async function viewedAndSeated() {
	mkdirSync(sessionRegistryDir(), { recursive: true });
	writeFileSync(
		loaded(),
		JSON.stringify({
			sessionId: session,
			instanceId: "i-1",
			cwd: fixture.root,
			quest: QUEST,
			openedAt: "2026-12-17T07:00:00.000Z",
		}),
	);
	const steer = join(fixture.root, "steer");
	fixture.paths = { ...fixture.paths, steer };
	const told: string[] = [];
	// Every other call a screen takes is answered with nothing.
	const ui = new Proxy(
		{},
		{
			get: (_, key) =>
				key === "notify" ? (text: string) => told.push(text) : () => undefined,
		},
	);
	const { fire } = await startSession(
		{},
		{
			hasUI: true,
			ui,
			isIdle: () => true,
			hasPendingMessages: () => false,
			abort: () => undefined,
			shutdown: () => {},
		},
		undefined,
		undefined,
		undefined,
		undefined,
		LOOK_MS,
	);
	const window = { open: true };
	// Installed once the session stands, as it reads its host at each
	// look: one there as it starts would be asked for its sessions too.
	unhosted = installHost({
		owner: { pid: process.pid, startedAt: Date.now() },
		viewed: (id: string) => window.open && id === session,
	} as unknown as Host);
	const inbox = inboxOf(steer, "7M6JKG");
	mkdirSync(inbox, { recursive: true });
	const node = `node@${thisMachine()}`;
	let nth = 0;
	const steered = (said: object) => {
		nth += 1;
		const name = join(inbox, `${Date.now()}-0a${nth}b.json`);
		writeFileSync(
			`${name}.tmp`,
			JSON.stringify({ to: "skiff", by: node, from: node, ...said }),
		);
		renameSync(`${name}.tmp`, name);
	};
	/** Its node's order, standing for an hour or spent by a refusal. */
	const ordered = async (stands: boolean) => {
		steered({
			act: "ordered-carry",
			why: "this machine is being emptied",
			...(stands
				? { standsUntil: new Date(Date.now() + 3_600_000).toISOString() }
				: {}),
		});
		await until(
			"its carry to be refused for the window",
			() => refusedFor()?.includes(WINDOW) === true,
			10_000,
		);
	};
	return { told, steered, ordered, window, fire };
}

// Given 30 s, so one that hangs says so soon: a session first looks at
// its inbox three seconds after it starts, as it does for a person.
describe("an ordered carry that stands, of a session a window views", () => {
	it("is taken up again at the first turn end after the window closes", async () => {
		const one = await viewedAndSeated();
		await one.ordered(true);

		one.window.open = false;
		await endTurn(one.fire);

		// Whether its work then goes is the carry's own to say: it is
		// taken up again where the window refuses it no more.
		await until(
			"its order to be taken up again",
			() =>
				one.told.some((text) => text.includes("Carried to")) ||
				refusedFor()?.includes(WINDOW) === false,
			10_000,
		);
	}, 30_000);

	it("is left where it was refused once its order said no time it stands until", async () => {
		const one = await viewedAndSeated();
		await one.ordered(false);
		const said = one.told.length;

		one.window.open = false;
		await endTurn(one.fire);
		await endTurn(one.fire);

		expect(refusedFor()).toContain(WINDOW);
		expect(one.told.slice(said).join("\n")).not.toContain("Carried to");
	}, 30_000);

	it("is let go where its node withdraws it, and no turn end takes it up", async () => {
		const one = await viewedAndSeated();
		await one.ordered(true);

		one.steered({ act: "ordered-carry-withdrawn" });
		await until(
			"its withdrawal to be said",
			() => one.told.some((text) => text.includes("was withdrawn")),
			10_000,
		);
		one.window.open = false;
		await endTurn(one.fire);
		await endTurn(one.fire);

		expect(refusedFor()).toContain(WINDOW);
		expect(one.told.join("\n")).not.toContain("Carried to");
	}, 30_000);
});

describe("the clock over the person's looks", () => {
	it("looks again at an order kept, at each tick", async () => {
		vi.useFakeTimers();
		let looked = 0;
		const m = {
			pi: {
				events: createEventBus(),
				on: () => undefined,
				sendMessage: () => undefined,
				exec: async () => ({ code: 1, stdout: "", stderr: "", killed: false }),
			},
			paths: {
				looks: join(fixture.root, "looks"),
				sessions: join(fixture.root, "sessions"),
				quests: join(fixture.root, "quests"),
				mesh: fixture.root,
			},
			transport: { send: () => undefined },
			seen: new Set<string>(),
			presences: { listed: () => [] },
			ordering: {
				look: async () => {
					looked += 1;
				},
			},
		} as unknown as MeshState;
		const peer = {
			session: "two",
			signature: "TWO222",
			landings: [],
			keepsHome: false,
			landed: () => undefined,
		} as unknown as Peer;

		keepLooksClock(m, peer);
		await vi.advanceTimersByTimeAsync(LOOKS_CHECK_MS - 1);
		expect(looked, "not before its tick").toBe(0);
		await vi.advanceTimersByTimeAsync(1);
		await vi.advanceTimersByTimeAsync(LOOKS_CHECK_MS);
		clearInterval(m.looksClock);

		expect(looked).toBe(2);
	});
});
