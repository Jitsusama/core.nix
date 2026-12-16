/**
 * A session takes back an act it holds for the person's word, once
 * it no longer wants it.
 *
 * On 16 December six sessions left rows asking the person a yes for
 * nothing: a close of a hypha refused over a merge not yet on their
 * machine, an edit later done by another road, and four more. Each
 * session knew its act was no longer wanted and had no call that
 * said so: a row left their list only by their own pick, a line they
 * typed, a park or half a day, and since rows are kept in a file of
 * their session a start raised each one again. So a session takes
 * its own act back by the name it is held under: the row goes, from
 * their list and from the file, and nothing else happens. The act is
 * not done, nothing is closed, no answer of theirs is given or
 * undone, and no other session's row is in reach.
 */

import { chmodSync, rmSync } from "node:fs";
import {
	createEventBus,
	type ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { keptRowsDir, readKeptRows } from "../../../lib/guardian/kept-rows.ts";
import {
	answerWanted,
	forgetWanted,
	heldActs,
	leftOnItsRow,
	noteWanted,
	raiseKeptRows,
	rowsHoldPark,
	takeBackWanted,
	tellHeldThrough,
	yesTo,
} from "../../../lib/guardian/wanted.ts";
import {
	createWants,
	onWants,
	type WantEvent,
	wantId,
} from "../../../lib/internal/session/wants.ts";
import { installTestHost } from "../../support/session-host.ts";

const NOON = 1_800_000_000_000;
const MINUTE = 60_000;
const HALF_A_DAY = 12 * 60 * MINUTE;
const MERGE = "merge:https://example.test/a/pull/1";
const CLOSE = "seal:conclude:H1";

/** What the person was told in a session's own window. */
const told: string[] = [];

/** A session's context, by the id its rows are kept under. */
const sessionOf = (id: string) =>
	({
		ui: { notify: (text: string) => told.push(text) },
		sessionManager: { getSessionId: () => id },
	}) as unknown as ExtensionContext;

const SESSION = sessionOf("s-1");

/** What each session was told of a pick. */
const heardOfPick: string[] = [];

/**
 * A process's wants, bound to a bus as the mesh binds them: the rows
 * that stand, by what each says, and a pick of the answer the row
 * saying `said` offers as `label`.
 */
function rows() {
	const bus = createEventBus();
	const heard: WantEvent[] = [];
	onWants(bus, (want) => heard.push(want));
	const wants = createWants(NOON);
	wants.bind(bus);
	const standing = () => {
		const last = heard.at(-1);
		return last?.kind === "approval" && last.said !== null ? last : undefined;
	};
	const pick = (label: string, row = standing()) => {
		const choice = row?.ask?.choices.find((one) => one.label === label);
		if (row === undefined || choice === undefined) return false;
		return wants.answer?.(
			wantId("approval", row.since),
			{ value: choice.value },
			row.ask?.raised,
		);
	};
	return { wants, standing, pick };
}

/** Hold the merge of a#1 on a row of `wants`, for `session`, a pick of it taken a minute on. */
const holdsMerge = (
	wants: ReturnType<typeof createWants>,
	session = SESSION,
	at = NOON,
) =>
	noteWanted(session, MERGE, "merging a#1", at, {
		yes: "Merge a#1",
		typed: false,
		wants,
		now: () => NOON + MINUTE,
	});

/** Hold the close of a hypha on a row of `wants`, for `session`. */
const holdsClose = (wants: ReturnType<typeof createWants>) =>
	noteWanted(SESSION, CLOSE, "concluding the hypha Calm Water", NOON, {
		yes: "Conclude It",
		leave: "Keep It Open",
		typed: false,
		wants,
		now: () => NOON + MINUTE,
	});

beforeEach(() => {
	forgetWanted(SESSION);
	rmSync(keptRowsDir(), { recursive: true, force: true });
	told.length = 0;
	heardOfPick.length = 0;
	tellHeldThrough(SESSION, (text) => heardOfPick.push(text));
});

describe("an act held for the person's word, taken back by its session", () => {
	it("leaves their list: its row stands no more", () => {
		const { wants, standing } = rows();
		holdsMerge(wants);
		expect(standing()?.said).toBe("Held for your word: merging a#1");

		const taken = takeBackWanted(SESSION, MERGE);

		expect(taken).toEqual({ key: MERGE, what: "merging a#1", left: false });
		expect(standing(), "the row still stood").toBeUndefined();
		expect(heldActs(SESSION)).toEqual([]);
	});

	it("leaves its session's file, so no start raises it again", () => {
		holdsMerge(rows().wants);
		expect(readKeptRows("s-1").map((row) => row.key)).toEqual([MERGE]);

		takeBackWanted(SESSION, MERGE);

		expect(readKeptRows("s-1"), "the file kept it").toEqual([]);
		const next = rows();
		raiseKeptRows(SESSION, { wants: next.wants });
		expect(next.standing(), "a start raised it again").toBeUndefined();
	});

	it("does nothing but stop asking: no yes stands, and the session is told of no pick", () => {
		holdsMerge(rows().wants);

		takeBackWanted(SESSION, MERGE);

		expect(
			yesTo(SESSION, MERGE, NOON + MINUTE),
			"taking it back was read as their word for it",
		).toBeUndefined();
		expect(heardOfPick, "the session was told to do it").toEqual([]);
		expect(told, "the person was told something").toEqual([]);
	});

	it("is answered by nothing after: a pick on the row they still saw is taken by none", () => {
		const { wants, standing, pick } = rows();
		holdsMerge(wants);
		const shown = standing();

		takeBackWanted(SESSION, MERGE);

		expect(pick("Merge a#1", shown), "a late pick was taken").toBeFalsy();
		expect(yesTo(SESSION, MERGE, NOON + MINUTE)).toBeUndefined();
		expect(heardOfPick).toEqual([]);
	});

	it("takes that act alone: another the session holds stands on", () => {
		const { wants, standing } = rows();
		holdsMerge(wants);
		holdsClose(wants);

		takeBackWanted(SESSION, MERGE);

		expect(standing()?.said).toBe(
			"Held for your word: concluding the hypha Calm Water",
		);
		expect(readKeptRows("s-1").map((row) => row.key)).toEqual([CLOSE]);
		expect(heldActs(SESSION).map((act) => act.key)).toEqual([CLOSE]);
	});

	it("is asked anew where the session comes to want it again", () => {
		const { wants, standing } = rows();
		holdsMerge(wants);
		takeBackWanted(SESSION, MERGE);

		expect(
			holdsMerge(wants, SESSION, NOON + MINUTE),
			"it was the old wait",
		).toBe(true);
		expect(standing()?.said).toBe("Held for your word: merging a#1");
	});

	it("is taken back by its name whole, the case of its letters aside", () => {
		const { wants, standing } = rows();
		holdsClose(wants);

		expect(
			takeBackWanted(SESSION, "seal:conclude:H"),
			"a part",
		).toBeUndefined();
		expect(takeBackWanted(SESSION, `${CLOSE}1`), "a longer").toBeUndefined();
		expect(standing(), "a near name took it").toBeDefined();

		expect(takeBackWanted(SESSION, ` ${CLOSE.toLowerCase()} `)?.key).toBe(
			CLOSE,
		);
		expect(standing(), "the row still stood").toBeUndefined();
	});

	it("is taken back where a park lowered its row: the wake raises nothing", () => {
		holdsMerge(rows().wants);
		const ask = { session: "s-1", refusals: [] as string[] };
		rowsHoldPark(SESSION, () => NOON + HALF_A_DAY)(ask);
		expect(ask.refusals, "the row held the park").toEqual([]);

		expect(takeBackWanted(SESSION, MERGE)?.key).toBe(MERGE);

		expect(readKeptRows("s-1")).toEqual([]);
		const woken = rows();
		raiseKeptRows(SESSION, { wants: woken.wants });
		expect(woken.standing(), "the wake raised it again").toBeUndefined();
	});

	it("undoes no yes of theirs: one given before stands, and nothing is held to take", () => {
		const { wants, pick } = rows();
		holdsMerge(wants);
		pick("Merge a#1");

		expect(takeBackWanted(SESSION, MERGE)).toBeUndefined();

		expect(yesTo(SESSION, MERGE, NOON + MINUTE)).toContain("Merge a#1");
	});

	// An account a folder's mode holds back: root writes all the same.
	it.skipIf(process.getuid?.() === 0)(
		"says so where its file can't be rewritten, since a start would raise it again",
		() => {
			const { wants, standing } = rows();
			holdsMerge(wants);
			chmodSync(keptRowsDir(), 0o500);
			try {
				const taken = takeBackWanted(SESSION, MERGE);

				expect(taken).toEqual({
					key: MERGE,
					what: "merging a#1",
					left: false,
					kept: true,
				});
				expect(standing(), "the row still stood").toBeUndefined();
			} finally {
				chmodSync(keptRowsDir(), 0o700);
			}
		},
	);

	it("takes back an act held with no row, so a yes typed after is no word for it", () => {
		noteWanted(SESSION, MERGE, "merging a#1", NOON);

		const taken = takeBackWanted(SESSION, MERGE);
		answerWanted(SESSION, true, { text: "yes", at: NOON + MINUTE }, true);

		expect(taken).toEqual({ key: MERGE, what: "merging a#1", left: false });
		expect(yesTo(SESSION, MERGE, NOON + MINUTE)).toBeUndefined();
		expect(told, "their yes took it").toEqual([]);
	});
});

describe("an act the person left on its row", () => {
	it("stays left: taking it back changes nothing, so it is not asked anew", () => {
		const { wants, standing, pick } = rows();
		holdsClose(wants);
		pick("Keep It Open");

		const taken = takeBackWanted(SESSION, CLOSE);

		expect(taken).toEqual({
			key: CLOSE,
			what: "concluding the hypha Calm Water",
			left: true,
		});
		expect(leftOnItsRow(SESSION, CLOSE), "their answer was forgotten").toBe(
			true,
		);
		expect(readKeptRows("s-1")[0]?.left, "the file forgot it").toBe(true);
		expect(holdsClose(wants), "it was asked anew").toBe(false);
		expect(standing(), "a row they left came back").toBeUndefined();
	});
});

// One process runs several sessions only under a host, which keeps
// what each holds apart by its id: on plain pi a process holds its
// own session's acts and no other's.
describe("a row another session holds, under a host that runs both", () => {
	const MINE = sessionOf("a");
	const THEIRS = sessionOf("b");
	let host: ReturnType<typeof installTestHost>;

	beforeEach(() => {
		host = installTestHost();
	});
	afterEach(() => host.dispose());

	it("is out of reach: a session takes back only what it holds itself", () => {
		const { wants, standing } = rows();
		holdsMerge(wants, THEIRS);

		expect(takeBackWanted(MINE, MERGE)).toBeUndefined();

		expect(standing()?.said).toBe("Held for your word: merging a#1");
		expect(readKeptRows("b").map((row) => row.key)).toEqual([MERGE]);
		expect(heldActs(THEIRS).map((act) => act.key)).toEqual([MERGE]);
	});

	it("stands on where both hold the same act and one takes its own back", () => {
		const mine = rows();
		const theirs = rows();
		holdsMerge(mine.wants, MINE);
		holdsMerge(theirs.wants, THEIRS);

		takeBackWanted(MINE, MERGE);

		expect(mine.standing(), "its own row still stood").toBeUndefined();
		expect(theirs.standing()?.said).toBe("Held for your word: merging a#1");
		expect(readKeptRows("a")).toEqual([]);
		expect(readKeptRows("b").map((row) => row.key)).toEqual([MERGE]);
	});
});

describe("a name no act of the session is held under", () => {
	it("takes nothing back and changes nothing", () => {
		const { wants, standing } = rows();
		holdsMerge(wants);
		const before = readKeptRows("s-1");

		expect(takeBackWanted(SESSION, "merge:another")).toBeUndefined();

		expect(standing()?.said).toBe("Held for your word: merging a#1");
		expect(readKeptRows("s-1")).toEqual(before);
		expect(heldActs(SESSION)).toEqual([
			{ key: MERGE, what: "merging a#1", left: false },
		]);
	});
});
