/**
 * A session's presence names the asks it holds for its person's word
 * and says no more, and an answer from away to an approval has the
 * session's held rows raised before it is given.
 *
 * A row that holds an act is lowered as its session parks, and the
 * person's daemon lets an ask go as soon as a presence is heard
 * without it: a park took the row off their list with no key of
 * theirs. So whoever keeps the rows says which rest, the presence
 * names them through the park and on into the session their pick
 * wakes, and the answer that woke it finds its row whichever
 * extension started first.
 */

import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { MeshState } from "../../../extensions/mesh-workflow/peer/mesh.ts";
import { createSteerer } from "../../../extensions/mesh-workflow/peer/steerer.ts";
import {
	forgetWants,
	type GivenAnswer,
	sessionWants,
} from "../../../lib/internal/session/wants.ts";
import { createPresences, type Presence } from "../../../lib/mesh/presence.ts";
import { inboxOf } from "../../../lib/mesh/steer.ts";
import { fixture, noNode, session, startSession } from "./support/mesh.ts";

// Each record a session publishes, in order: a reader may hear any
// one of them, where a case reads only the last.
const published = vi.hoisted(() => [] as unknown[]);
vi.mock("../../../lib/mesh/presence.ts", async (importOriginal) => {
	const real =
		await importOriginal<typeof import("../../../lib/mesh/presence.ts")>();
	return {
		...real,
		createPresences: (...given: Parameters<typeof real.createPresences>) => {
			const made = real.createPresences(...given);
			const publish = (one: Presence) => {
				published.push(one);
				made.publish(one);
			};
			return { ...made, publish };
		},
	};
});

const since = "2026-12-16T10:41:05.000Z";
const want = `approval@${since}`;
const held = [{ want, raised: 7 }];

/** The folder this case's presences lie in. */
const presences = () => createPresences(join(fixture.paths.mesh, "presence"));

/** This session's presence, as another reader finds it. */
const presence = () => presences().of(session);

/** The row, as its session's wants say it on the bus while it stands. */
const row = {
	kind: "approval",
	since,
	said: "Held for your word: concluding Calm Water",
	ask: {
		choices: [
			{ value: "yes:1", label: "Conclude It" },
			{ value: "leave:1", label: "Keep It Open" },
		],
		raised: 7,
	},
};

describe("the asks a session's presence says it holds and says no more", () => {
	it("are those said before the peer was made, where they were said of this session", async () => {
		await startSession(noNode(), {}, [], undefined, undefined, (emit) => {
			emit("session:held-asks:v1", { session, held });
			emit("session:held-asks:v1", {
				session: "another",
				held: [{ want, raised: 9 }],
			});
		});

		expect(presence()?.heldAsks).toEqual(held);
	});

	it("follow what is said after, for its own session alone", async () => {
		const { emit } = await startSession(noNode());
		expect(presence()).not.toHaveProperty("heldAsks");

		emit("session:held-asks:v1", { session, held });
		emit("session:held-asks:v1", { session: "another", held: [] });
		const named = presence()?.heldAsks;
		emit("session:held-asks:v1", { session, held: [] });

		expect(named).toEqual(held);
		expect(presence()).not.toHaveProperty("heldAsks");
	});

	it("stand in what a park leaves once the row is lowered, the ask gone from it", async () => {
		const { emit } = await startSession(noNode());
		emit("session:wants:v1", row);

		// As whoever keeps the rows hears of the park: named, then lowered.
		emit("session:held-asks:v1", { session, held });
		emit("session:wants:v1", { kind: "approval", said: null });
		emit("session:parking:v1", { session, addresses: [] });

		expect(presence()).toMatchObject({ state: "parked", heldAsks: held });
		expect(presence()).not.toHaveProperty("wants");
	});

	it("are carried from the parked presence by the session that wakes, until its rows are said", async () => {
		const before = await startSession(noNode());
		before.emit("session:held-asks:v1", { session, held });
		before.emit("session:parking:v1", { session, addresses: [] });

		// Their pick woke it: another start, which has said nothing yet.
		const { emit } = await startSession(noNode());
		const woken = presence();
		emit("session:wants:v1", row);
		emit("session:held-asks:v1", { session, held: [] });

		expect(woken?.state, "it read as parked still").not.toBe("parked");
		expect(woken?.heldAsks, "a record lacked the ask and its name").toEqual(
			held,
		);
		expect(presence()).toMatchObject({ wants: { id: want } });
		expect(presence()).not.toHaveProperty("heldAsks");
	});

	it("are those the session that wakes said before its peer was made, not what the park left", async () => {
		const before = await startSession(noNode());
		before.emit("session:held-asks:v1", { session, held });
		before.emit("session:parking:v1", { session, addresses: [] });

		published.length = 0;

		await startSession(noNode(), {}, [], undefined, undefined, (emit) => {
			emit("session:wants:v1", row);
			emit("session:held-asks:v1", { session, held: [] });
		});

		const own = (published as Presence[]).filter(
			(one) => one.session === session,
		);
		expect(own.length, "its start published nothing").toBeGreaterThan(0);
		expect(
			own.filter(
				(one) =>
					one.wants?.id !== want &&
					one.heldAsks?.some((named) => named.want === want) !== true,
			),
			"a record lacked the ask and its name",
		).toEqual([]);
		expect(presence()).toMatchObject({ wants: { id: want } });
		expect(presence()).not.toHaveProperty("heldAsks");
	});
});

describe("an answer from away to an approval of the session's", () => {
	const SESSION = "s-held";
	const ADDRESS = "A1B2C3";

	beforeEach(() => forgetWants());
	afterEach(() => forgetWants());

	/** A session whose steerer answers from away, and what its bus heard. */
	function steered() {
		const emitted: [string, unknown][] = [];
		const heard = new Map<string, ((data: unknown) => void)[]>();
		const state = {
			peer: { addresses: [ADDRESS], session: SESSION },
			paths: {},
			ctx: {
				isIdle: () => true,
				hasUI: false,
				sessionManager: { getSessionId: () => SESSION, getEntries: () => [] },
			},
			pi: {
				sendUserMessage: () => undefined,
				on: () => undefined,
				events: {
					emit: (name: string, said: unknown) => {
						emitted.push([name, said]);
						for (const handler of heard.get(name) ?? []) handler(said);
					},
					on: (name: string, handler: (data: unknown) => void) => {
						heard.set(name, [...(heard.get(name) ?? []), handler]);
						return () => undefined;
					},
				},
			},
		};
		// The steerer is wired against the whole peer state; these are
		// the parts an answer from away reaches.
		const m = state as unknown as MeshState;
		const answer = (to: string, given: GivenAnswer, raised?: number) =>
			createSteerer(m).answerFromAway(
				{
					text: "",
					act: "answer",
					from: "joel",
					want: to,
					given,
					...(raised === undefined ? {} : { raised }),
					at: "2026-12-16T12:00:00.000Z",
					file: "f",
				},
				inboxOf(join(fixture.root, "steer"), ADDRESS),
			);
		return { answer, emitted, on: state.pi.events.on };
	}

	it("has the session's held rows raised first, so a pick that woke it is taken by its row", () => {
		const { answer, on, emitted } = steered();
		const took: GivenAnswer[] = [];
		// Whoever keeps the rows raises what rests as it is asked to.
		on("session:held-asks-due:v1", () => {
			sessionWants().raise(
				"approval",
				row.said,
				new Date(since),
				{ choices: row.ask.choices, take: (given) => took.push(given) },
				undefined,
				false,
				false,
				{ raised: 7 },
			);
		});

		answer(want, { value: "yes:1" }, 7);

		expect(emitted).toContainEqual([
			"session:held-asks-due:v1",
			{ session: SESSION },
		]);
		expect(took, "the row raised for it took nothing").toEqual([
			{ value: "yes:1" },
		]);
	});

	it("asks for no rows where it answers a question, which no row is", () => {
		const { answer, emitted } = steered();

		answer(`question@${since}`, { other: "yes" });

		expect(emitted.map(([name]) => name)).not.toContain(
			"session:held-asks-due:v1",
		);
	});
});
