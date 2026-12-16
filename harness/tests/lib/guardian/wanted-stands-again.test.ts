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
 * was, answered once.
 */

import { rmSync } from "node:fs";
import {
	createEventBus,
	type ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { beforeEach, describe, expect, it } from "vitest";
import { keptRowsDir, readKeptRows } from "../../../lib/guardian/kept-rows.ts";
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
 * A process's wants, bound to a bus as the mesh binds them: the row
 * that stands, and a pick of the answer it offers as `label`.
 */
function rows() {
	const bus = createEventBus();
	const heard: WantEvent[] = [];
	onWants(bus, (want) => heard.push(want));
	const wants = createWants();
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
 * The session's process ends and another starts on the same session:
 * nothing the first held in memory is there, and its wants went with
 * it. Answers the new process's rows, raised as a start raises them.
 */
function startsAgain(session = SESSION) {
	delete (globalThis as Record<symbol, unknown>)[
		Symbol.for("pi:held-for-the-persons-word")
	];
	const next = rows();
	tellHeldThrough(session, (text) => heardOfPick.push(text));
	raiseKeptRows(session, { wants: next.wants, now: () => clock });
	return next;
}

beforeEach(() => {
	forgetWanted(SESSION);
	rmSync(keptRowsDir(), { recursive: true, force: true });
	heardOfPick.length = 0;
	clock = NOON + MINUTE;
	tellHeldThrough(SESSION, (text) => heardOfPick.push(text));
});

describe("a row held for the person's word, through a start of its session", () => {
	it("stands again as the ask it was: its start, its words and its answers' values", () => {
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
		expect(standing()?.since).toBe(was?.since);
		expect(standing()?.said).toBe(was?.said);
		expect(standing()?.asked).toBe(was?.asked);
		expect(standing()?.ask?.choices).toEqual(was?.ask?.choices);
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
		expect(pick("Conclude It")).toBe(true);
	});

	it("stays left where they left it: a start raises nothing, and the act is not asked anew", () => {
		const before = rows();
		holds(before.wants);
		before.pick("Keep It Open");

		const { wants, standing } = startsAgain();

		expect(standing(), "a row they left came back").toBeUndefined();
		expect(leftOnItsRow(SESSION, "seal:conclude:H1")).toBe(true);
		expect(holds(wants, "seal:conclude:H1", clock), "it was asked anew").toBe(
			false,
		);
	});

	it("is let go once it has waited half a day, and its act is asked anew", () => {
		holds(rows().wants);
		clock = NOON + 12 * HOUR;

		const { wants, standing } = startsAgain();

		expect(standing(), "a row half a day old stood").toBeUndefined();
		expect(readKeptRows("s-1")).toEqual([]);
		expect(holds(wants, "seal:conclude:H1", clock), "asked anew").toBe(true);
	});

	it("is raised once where the process that held it still runs, as after a reload", () => {
		const { wants, standing, pick } = rows();
		holds(wants);

		raiseKeptRows(SESSION, { wants, now: () => clock });

		expect(pick("Conclude It")).toBe(true);
		expect(standing(), "a second row stood beneath it").toBeUndefined();
	});

	it("stands beside each other row its session held, each answered by itself", () => {
		const before = rows();
		holds(before.wants);
		noteWanted(SESSION, "merge:a#1", "merging a#1", NOON + MINUTE, {
			yes: "Merge a#1",
			typed: false,
			wants: before.wants,
			now: () => clock,
		});

		const { standing, pick } = startsAgain();

		expect(standing()?.said).toBe("Held for your word: merging a#1");
		expect(pick("Merge a#1")).toBe(true);
		expect(standing()?.said).toBe(
			"Held for your word: concluding the hypha Calm Water",
		);
		expect(pick("Conclude It")).toBe(true);
		expect(standing()).toBeUndefined();
		expect(yesTo(SESSION, "seal:conclude:H1", clock)).toBeDefined();
		expect(yesTo(SESSION, "merge:a#1", clock)).toBeDefined();
	});

	it("keeps its session from parking again, as before the start", () => {
		holds(rows().wants);
		startsAgain();
		const ask = { session: "s-1", refusals: [] as string[] };

		rowsHoldPark(SESSION, () => clock)(ask);

		expect(ask.refusals).toEqual([
			"an act waits on a row for the person's word",
		]);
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

	it("is one a park let go after half a day", () => {
		holds(rows().wants);
		rowsHoldPark(
			SESSION,
			() => NOON + 12 * HOUR,
		)({ session: "s-1", refusals: [] });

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
