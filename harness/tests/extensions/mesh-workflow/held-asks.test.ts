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
 * extension started first, and whichever approval of the session
 * that start raised first.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { MeshState } from "../../../extensions/mesh-workflow/peer/mesh.ts";
import { createSteerer } from "../../../extensions/mesh-workflow/peer/steerer.ts";
import { ANSWER_TAKEN } from "../../../extensions/mesh-workflow/talks.ts";
import { ANSWER_ASKED_ANEW } from "../../../lib/guardian/approval-vouch.ts";
import {
	forgetWants,
	type GivenAnswer,
	sessionWants,
} from "../../../lib/internal/session/wants.ts";
import { createPresences, type Presence } from "../../../lib/mesh/presence.ts";
import { inboxOf } from "../../../lib/mesh/steer.ts";
import { talkFile } from "../../../lib/mesh/talk.ts";
import { heldCloseSaid } from "../../support/heard-wants.ts";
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
const row = heldCloseSaid(since, 7);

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
			wanting: new Map(),
			pausing: { talked: () => undefined, paused: false },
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
		const inbox = inboxOf(join(fixture.root, "steer"), ADDRESS);
		const answer = (
			to: string,
			given: GivenAnswer,
			raised?: number,
			talk?: string,
		) =>
			createSteerer(m).answerFromAway(
				{
					text: "",
					act: "answer",
					from: "joel",
					want: to,
					given,
					...(raised === undefined ? {} : { raised }),
					...(talk === undefined ? {} : { id: talk }),
					at: "2026-12-16T12:00:00.000Z",
					file: "f",
				},
				inbox,
			);
		/** What their list is told became of the answer sent as `talk`. */
		const marked = (talk: string): unknown[] =>
			readFileSync(talkFile(inbox, talk), "utf8")
				.trim()
				.split("\n")
				.map((line) => {
					const { stage, why, text } = JSON.parse(line);
					return why ?? text ?? stage;
				});
		return { answer, emitted, marked, on: state.pi.events.on };
	}

	/** When a look of the session was laid: after the row's want began. */
	const laid = "2026-12-16T11:15:00.000Z";

	/**
	 * The session that wakes raises a look of its own before its rows,
	 * as a start does whose looks are read first, and raises its row
	 * through that start once it is asked to. Answers what each took.
	 */
	function wokenBesideLook(on: ReturnType<typeof steered>["on"]) {
		const took: string[] = [];
		sessionWants().raise("approval", "Look: the room's page", new Date(laid), {
			choices: [{ value: "yes:1", label: "Open It" }],
			take: () => took.push("look"),
		});
		on("session:held-asks-due:v1", () => {
			sessionWants().raise(
				"approval",
				row.said,
				new Date(since),
				{ choices: row.ask.choices, take: () => took.push("row") },
				undefined,
				false,
				false,
				{ raised: 7, through: true },
			);
		});
		return took;
	}

	it("is taken by its row where a look of the session was raised before its rows", () => {
		const { answer, on, marked } = steered();
		const took = wokenBesideLook(on);

		answer(want, { value: "yes:1" }, 7, "said-1-ab");

		expect(took, "the pick that woke it went to another ask").toEqual(["row"]);
		expect(marked("said-1-ab").at(-1)).toBe(ANSWER_TAKEN);
	});

	// An answer to the look carries its look's id and goes by its
	// record; one that names only the want the look stood under finds
	// the row said there, and offers a value the row offers too. The
	// row still waits, so their list is told to answer it as it shows.
	it("is given to no row where it names the start the look stood under, and their list says nothing took it", () => {
		const { answer, on, marked } = steered();
		const took = wokenBesideLook(on);

		answer(`approval@${laid}`, { value: "yes:1" }, undefined, "said-2-cd");

		expect(took, "an answer to another ask was taken").toEqual([]);
		expect(marked("said-2-cd")).toEqual([ANSWER_ASKED_ANEW]);
	});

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
