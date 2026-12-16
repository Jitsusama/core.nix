/**
 * A row that holds an act for the person's word stands through a
 * start of its session.
 *
 * On 16 December the close of a hypha, held for the person's yes
 * since 10:41, left their list at 11:39 with no key of theirs: a new
 * harness had been laid on its machine, its session was started
 * again on it, and the row had lived only in the process that ended.
 * A look standing on another session that hour came back ten seconds
 * after its start, dated as before. So a row is kept in a file of its
 * session and the start that follows raises it again: the ask it
 * was, answered once. The person's daemon knows an ask by its
 * session, its kind, its start and the count of its raising
 * (modules/agents/src/wants.rs, `known`), so a row that says all it
 * said, its count with it, rings no second time and stays put off
 * where they put it off.
 */

import { rmSync, utimesSync } from "node:fs";
import { join } from "node:path";
import {
	createEventBus,
	type ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { beforeEach, describe, expect, it } from "vitest";
import {
	type KeptRow,
	keptRowsDir,
	readKeptRows,
	writeKeptRows,
} from "../../../lib/guardian/kept-rows.ts";
import {
	answerWanted,
	dropWanted,
	forgetWanted,
	leftOnItsRow,
	noteWanted,
	raiseKeptRows,
	rowsHoldPark,
	tellHeldThrough,
	yesTo,
} from "../../../lib/guardian/wanted.ts";
import {
	createWants,
	onWants,
	type WantEvent,
	wantId,
} from "../../../lib/internal/session/wants.ts";

const NOON = 1_800_000_000_000;
const MINUTE = 60_000;
const HOUR = 60 * MINUTE;

/** A session's context, by the id its rows are kept under. */
const sessionOf = (id: string) =>
	({
		ui: { notify: () => {} },
		sessionManager: { getSessionId: () => id },
	}) as unknown as ExtensionContext;

const SESSION = sessionOf("s-1");

/** What the session was told of a pick. */
const heardOfPick: string[] = [];

/** The time a pick is taken at, and a start looks at its rows. */
let clock = NOON + MINUTE;

/**
 * A process's wants, made at the clock's time and bound to a bus as
 * the mesh binds them: the row that stands, and a pick of the answer
 * it offers as `label`.
 */
function rows() {
	const bus = createEventBus();
	const heard: WantEvent[] = [];
	onWants(bus, (want) => heard.push(want));
	const wants = createWants(clock);
	wants.bind(bus);
	const standing = () => {
		const last = heard.at(-1);
		return last?.kind === "approval" && last.said !== null ? last : undefined;
	};
	const pick = (label: string) => {
		const row = standing();
		const choice = row?.ask?.choices.find((one) => one.label === label);
		if (row === undefined || choice === undefined) return false;
		return wants.answer?.(wantId("approval", row.since), {
			value: choice.value,
		});
	};
	return { wants, standing, pick };
}

/** Hold `key` on a row of `wants`, since `at`, for `session`. */
const holds = (
	wants: ReturnType<typeof createWants>,
	key = "seal:conclude:H1",
	at = NOON,
	session = SESSION,
	typed = false,
) =>
	noteWanted(session, key, "concluding the hypha Calm Water", at, {
		yes: "Conclude It",
		leave: "Keep It Open",
		since: "you asked for this hypha",
		typed,
		wants,
		now: () => clock,
	});

/**
 * The session's process ends and another starts on the same session,
 * some seconds on: nothing the first held in memory is there, and
 * its wants went with it. Answers the new process's rows, raised as
 * a start raises them.
 */
function startsAgain(session = SESSION, before?: string) {
	delete (globalThis as Record<symbol, unknown>)[
		Symbol.for("pi:held-for-the-persons-word")
	];
	clock += 10_000;
	const next = rows();
	tellHeldThrough(session, (text) => heardOfPick.push(text));
	raiseKeptRows(session, { wants: next.wants, now: () => clock }, before);
	return next;
}

/** Hold the merge of a#1 on a row of `wants`, a minute after noon. */
const holdsMerge = (wants: ReturnType<typeof createWants>) =>
	noteWanted(SESSION, "merge:a#1", "merging a#1", NOON + MINUTE, {
		yes: "Merge a#1",
		typed: false,
		wants,
		now: () => clock,
	});

/** Ask `session` to park at `at`, answering what refuses it. */
function parkAsked(at: number, session = SESSION): string[] {
	const ask = { session: "s-1", refusals: [] as string[] };
	rowsHoldPark(session, () => at)(ask);
	return ask.refusals;
}

beforeEach(() => {
	forgetWanted(SESSION);
	rmSync(keptRowsDir(), { recursive: true, force: true });
	heardOfPick.length = 0;
	clock = NOON + MINUTE;
	tellHeldThrough(SESSION, (text) => heardOfPick.push(text));
});

describe("a row held for the person's word, through a start of its session", () => {
	it("stands again as the ask it was: its start, its words, its answers' values and its count", () => {
		const before = rows();
		holds(before.wants);
		const was = before.standing();
		clock = NOON + 58 * MINUTE;

		const { standing } = startsAgain();

		expect(was?.said).toBe(
			"Held for your word: concluding the hypha Calm Water",
		);
		expect(standing()?.since, "its start moved").toBe(
			new Date(NOON).toISOString(),
		);
		expect(was?.ask?.raised, "it said no count").toBeGreaterThan(0);
		expect(standing()?.ask?.raised, "it was counted anew").toBe(
			was?.ask?.raised,
		);
		expect(standing(), "something it says changed").toEqual(was);
	});

	it("is answered under the count they were shown, as a pick made while its session was away is", () => {
		const before = rows();
		holds(before.wants);
		const shown = before.standing();
		const { wants } = startsAgain();

		const taken = wants.answer?.(
			wantId("approval", shown?.since ?? ""),
			{ value: shown?.ask?.choices[0]?.value ?? "" },
			shown?.ask?.raised,
		);

		expect(taken, "the pick named a raising the row no longer was").toBe(true);
		expect(yesTo(SESSION, "seal:conclude:H1", clock)).toContain("Conclude It");
	});

	it("counts anew, and stands all the same, where its file kept no count", () => {
		holds(rows().wants);
		const [kept] = readKeptRows("s-1");
		const { raised: _raised, ...uncounted } = kept ?? {};
		writeKeptRows("s-1", [uncounted as KeptRow]);

		const { standing, pick } = startsAgain();

		expect(standing()?.ask?.raised).not.toBe(kept?.raised);
		expect(pick("Conclude It"), "the pick was taken").toBe(true);
	});

	it("is their word on its yes, told to the session once, and stands no more", () => {
		holds(rows().wants);
		const { standing, pick } = startsAgain();

		expect(pick("Conclude It"), "the pick was taken").toBe(true);

		expect(yesTo(SESSION, "seal:conclude:H1", clock)).toContain("Conclude It");
		expect(heardOfPick).toEqual([
			expect.stringMatching(/concluding the hypha Calm Water.*do it now/su),
		]);
		expect(standing(), "the row answered still stood").toBeUndefined();
		expect(pick("Conclude It"), "it was answered twice").toBe(false);
	});

	it("is answered once: no start after its answer raises it again", () => {
		holds(rows().wants);
		startsAgain().pick("Conclude It");

		const { standing } = startsAgain();

		expect(standing(), "a row answered came back").toBeUndefined();
		expect(heardOfPick).toHaveLength(1);
		expect(
			yesTo(SESSION, "seal:conclude:H1", clock),
			"a yes outlived the process it was given to",
		).toBeUndefined();
	});

	it("stands through a second start as through the first", () => {
		holds(rows().wants);
		startsAgain();
		clock = NOON + 3 * HOUR;

		const { standing, pick } = startsAgain();

		expect(standing()?.since).toBe(new Date(NOON).toISOString());
		expect(pick("Conclude It"), "the pick was taken").toBe(true);
	});

	it("stays left where they left it: a start raises nothing, and the act is not asked anew", () => {
		const before = rows();
		holds(before.wants);
		before.pick("Keep It Open");

		const { wants, standing } = startsAgain();

		expect(standing(), "a row they left came back").toBeUndefined();
		expect(
			leftOnItsRow(SESSION, "seal:conclude:H1"),
			"that they left it is said",
		).toBe(true);
		expect(holds(wants, "seal:conclude:H1", clock), "it was asked anew").toBe(
			false,
		);
	});

	it("stands again however long it waited: held in the evening, it is theirs to answer after a start the next day", () => {
		holds(rows().wants);
		clock = NOON + 13 * HOUR;

		const { standing, pick } = startsAgain();

		expect(standing()?.since, "a row half a day old was let go").toBe(
			new Date(NOON).toISOString(),
		);
		expect(pick("Conclude It"), "the pick was taken").toBe(true);
		expect(yesTo(SESSION, "seal:conclude:H1", clock)).toContain("Conclude It");
	});

	it("holds a park for half a day from the start that raised it, however long it waited before", () => {
		holds(rows().wants);
		clock = NOON + 13 * HOUR;
		const { standing } = startsAgain();
		const started = clock;

		expect(parkAsked(started + MINUTE), "it parked minutes on").toEqual([
			"an act waits on a row for the person's word",
		]);
		expect(standing(), "the park's ask lowered it").toBeDefined();
		expect(parkAsked(started + 12 * HOUR), "it waited on").toEqual([]);
		expect(standing(), "it stood on through the park").toBeUndefined();
	});

	it("comes back as its session wakes from a park that lowered it after half a day", () => {
		const before = rows();
		holds(before.wants);
		const was = before.standing();
		const refusals = parkAsked(NOON + 12 * HOUR);
		clock = NOON + 20 * HOUR;

		const { standing } = startsAgain();

		expect(refusals, "the park was refused").toEqual([]);
		expect(before.standing(), "it stood on through the park").toBeUndefined();
		expect(standing(), "the wake raised another ask").toEqual(was);
	});

	it("comes back as the ask it was in a process that outlived the park that lowered it", () => {
		const { wants, standing } = rows();
		holds(wants);
		const was = standing();
		parkAsked(NOON + 12 * HOUR);

		raiseKeptRows(SESSION, { wants, now: () => clock });

		expect(standing(), "it was counted or dated anew").toEqual(was);
	});

	it("stays in its file, lowered by a park, while another row of its session is answered", () => {
		const { wants, pick } = rows();
		holds(wants, "seal:conclude:H1", NOON - HOUR);
		holdsMerge(wants);
		const [kept] = readKeptRows("s-1");
		parkAsked(NOON + 11 * HOUR + MINUTE);

		pick("Merge a#1");

		expect(kept?.raised, "its count was never kept").toBeGreaterThan(0);
		expect(readKeptRows("s-1"), "the park forgot its act").toEqual([kept]);
	});

	it("is theirs on its row alone after a start: a yes typed in the new window takes nothing", () => {
		holds(rows().wants, "seal:conclude:H1", NOON, SESSION, true);
		const { standing, pick } = startsAgain();

		answerWanted(SESSION, true, { text: "yes", at: clock }, true);

		expect(
			yesTo(SESSION, "seal:conclude:H1", clock),
			"a yes typed after the start took it",
		).toBeUndefined();
		expect(standing(), "the typed line lowered it").toBeDefined();
		expect(pick("Conclude It"), "its row's answer was taken").toBe(true);
	});

	it("stands under the start its want had, where the older row it stood beside went before the start", () => {
		const before = rows();
		holds(before.wants);
		holdsMerge(before.wants);
		dropWanted(SESSION, "seal:conclude:H1");
		const was = before.standing();

		const { standing } = startsAgain();

		expect(was?.since, "its want began with the older row").toBe(
			new Date(NOON).toISOString(),
		);
		expect(standing(), "it came back as another ask").toEqual(was);
	});

	it("goes on to the next row where one can't be said", () => {
		const before = rows();
		holds(before.wants);
		holdsMerge(before.wants);
		delete (globalThis as Record<symbol, unknown>)[
			Symbol.for("pi:held-for-the-persons-word")
		];
		const next = rows();
		let asked = 0;
		const wants = {
			...next.wants,
			raise: (...said: Parameters<typeof next.wants.raise>) => {
				if (asked++ === 0) throw new RangeError("Invalid time value");
				return next.wants.raise(...said);
			},
		};

		raiseKeptRows(SESSION, { wants, now: () => clock });

		expect(next.standing()?.said).toBe("Held for your word: merging a#1");
	});

	it("is raised once where the process that held it still runs, as after a reload", () => {
		const { wants, standing, pick } = rows();
		holds(wants);

		raiseKeptRows(SESSION, { wants, now: () => clock });

		expect(pick("Conclude It"), "the pick was taken").toBe(true);
		expect(standing(), "a second row stood beneath it").toBeUndefined();
	});

	it("stands beside each other row its session held, each answered by itself", () => {
		const before = rows();
		holds(before.wants);
		holdsMerge(before.wants);
		const was = before.standing();

		const { standing, pick } = startsAgain();

		expect(standing(), "the newer row is another ask").toEqual(was);
		expect(pick("Merge a#1"), "the newer row's pick was taken").toBe(true);
		expect(standing()?.said).toBe(
			"Held for your word: concluding the hypha Calm Water",
		);
		expect(pick("Conclude It"), "the older row's pick was taken").toBe(true);
		expect(standing()).toBeUndefined();
		expect(yesTo(SESSION, "seal:conclude:H1", clock)).toBeDefined();
		expect(yesTo(SESSION, "merge:a#1", clock)).toBeDefined();
	});

	it("keeps its session from parking again, as before the start", () => {
		holds(rows().wants);
		startsAgain();

		expect(parkAsked(clock)).toEqual([
			"an act waits on a row for the person's word",
		]);
	});
});

// A log that rolls onto a fresh one carries its session on under
// another id, and the one it was is started no more.
describe("a row of a session whose log rolled onto a fresh one", () => {
	const FRESH = sessionOf("s-2");

	it("stands again in the session that carries on, as the ask it was", () => {
		const before = rows();
		holds(before.wants);
		const was = before.standing();

		const { standing, pick } = startsAgain(FRESH, "s-1");

		expect(standing(), "it came back as another ask").toEqual(was);
		expect(pick("Conclude It"), "the pick was taken").toBe(true);
		expect(yesTo(FRESH, "seal:conclude:H1", clock)).toContain("Conclude It");
	});

	it("is taken once: the session it was holds none, and the fresh one keeps it through its own starts", () => {
		holds(rows().wants);
		startsAgain(FRESH, "s-1");

		expect(readKeptRows("s-1"), "the rolled log's session kept it").toEqual([]);
		expect(startsAgain(FRESH, "s-1").standing()?.said).toBe(
			"Held for your word: concluding the hypha Calm Water",
		);
		expect(startsAgain().standing(), "both sessions raised it").toBeUndefined();
	});
});

describe("the files a start sweeps", () => {
	const DAY = 24 * HOUR;
	/** Say the file of the session `id` was last written at `at`. */
	const writtenAt = (id: string, at: number) =>
		utimesSync(join(keptRowsDir(), `${id}.json`), at / 1000, at / 1000);

	it("are those of other sessions that nothing wrote to in thirty days", () => {
		holds(rows().wants);
		for (const id of ["gone", "away"]) writeKeptRows(id, readKeptRows("s-1"));
		clock = NOON + 40 * DAY;
		writtenAt("s-1", NOON);
		writtenAt("gone", clock + 10_000 - 30 * DAY);
		writtenAt("away", clock + 10_000 - 30 * DAY + 1);

		const { standing } = startsAgain();

		expect(standing(), "its own file was swept").toBeDefined();
		expect(readKeptRows("gone")).toEqual([]);
		expect(readKeptRows("away")).toHaveLength(1);
	});
});

describe("a row that no longer waits as its session starts again", () => {
	it("is one a line they typed answered", () => {
		holds(rows().wants, "seal:conclude:H1", NOON, SESSION, true);
		answerWanted(SESSION, true, { text: "yes", at: clock }, true);

		expect(startsAgain().standing()).toBeUndefined();
	});

	it("is one whose act went ahead with nothing left to hold it", () => {
		holds(rows().wants);
		dropWanted(SESSION, "seal:conclude:H1");

		expect(startsAgain().standing()).toBeUndefined();
	});

	it("is another session's: a session takes only its own", () => {
		holds(rows().wants);

		expect(startsAgain(sessionOf("s-2")).standing()).toBeUndefined();
	});

	it("is an act held with no row, which a start has nothing to say of", () => {
		noteWanted(SESSION, "merge:a#1", "merging a#1", NOON);

		expect(startsAgain().standing()).toBeUndefined();
	});
});

describe("a session that becomes another in place", () => {
	it("leaves its rows to the session it was, which raises them when it is started again", () => {
		const before = rows();
		holds(before.wants);

		forgetWanted(SESSION);

		expect(before.standing(), "its row stood on").toBeUndefined();
		expect(startsAgain().standing()?.said).toBe(
			"Held for your word: concluding the hypha Calm Water",
		);
	});
});
