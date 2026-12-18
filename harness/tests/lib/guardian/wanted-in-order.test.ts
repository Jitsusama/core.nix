/**
 * The acts a session holds for the person's word stand in the order
 * they were held: the first is their row, and each later one waits
 * behind it.
 *
 * Each act held was pushed over the last, so their list showed the
 * newest alone. On 18 December a session tried four acts in one call
 * and their one row changed its words three times in 2.3 seconds;
 * another held a rerun, then the merge that waits on it, and their
 * list showed the merge while the rerun stood unseen. So the first
 * held stays the row, to the letter and under the start and count it
 * had, and says how many wait behind it; each of those comes up in
 * its turn, as its own ask, once the one before it is answered.
 */

import { rmSync } from "node:fs";
import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { heldBehind } from "../../../lib/guardian/held-behind.ts";
import { keptRowsDir, readKeptRows } from "../../../lib/guardian/kept-rows.ts";
import { forgetTypedYes, yesTyped } from "../../../lib/guardian/typed-yes.ts";
import {
	answerWanted,
	forgetWanted,
	noteWanted,
	raiseKeptRows,
	restRows,
	takeBackWanted,
	tellHeldThrough,
	yesTo,
} from "../../../lib/guardian/wanted.ts";
import { sayInJournal } from "../../../lib/internal/session/journal.ts";
import { TAKEN } from "../../../lib/internal/session/took.ts";
import type { createWants } from "../../../lib/internal/session/wants.ts";
import { rowsAt } from "../../support/heard-wants.ts";

vi.mock("../../../lib/internal/session/journal.ts", () => ({
	journalCommand: () => ({ program: "journal", args: [] }),
	sayInJournal: vi.fn(),
}));

const NOON = 1_800_000_000_000;
const MINUTE = 60_000;
const HOUR = 60 * MINUTE;
const RERUN = "rerun:a#1";
const MERGE = "merge:a#1";
const CLOSE = "close:b#2";

const SESSION = {
	ui: { notify: () => {} },
	sessionManager: { getSessionId: () => "s-1" },
} as unknown as ExtensionContext;

/** What the session was told of a pick. */
const heardOfPick: string[] = [];

const rows = (at = NOON) => rowsAt(at);

type Wants = ReturnType<typeof createWants>;

/** Hold `key` on a row of `wants`, a pick of it taken a minute on. */
const holds = (
	wants: Wants,
	key: string,
	what: string,
	yes: string,
	typed = false,
) =>
	noteWanted(SESSION, key, what, NOON, {
		yes,
		typed,
		wants,
		now: () => NOON + MINUTE,
	});

const holdsRerun = (wants: Wants, typed = false) =>
	holds(wants, RERUN, "running the checks again on a#1", "Rerun a#1", typed);
const holdsMerge = (wants: Wants, typed = false) =>
	holds(wants, MERGE, "merging a#1", "Merge a#1", typed);
const holdsClose = (wants: Wants, typed = false) =>
	holds(wants, CLOSE, "closing b#2", "Close b#2", typed);

/** What a row's whole says of those behind it, or nothing where it says none. */
const behindSaid = (whole: string | undefined) =>
	/(\d+) more acts? this session holds waits? behind this one/u.exec(
		whole ?? "",
	)?.[1];

/** The recount that follows a row's leaving has run. */
const settled = () => Promise.resolve();

beforeEach(() => {
	forgetWanted(SESSION);
	forgetTypedYes(SESSION);
	rmSync(keptRowsDir(), { recursive: true, force: true });
	heardOfPick.length = 0;
	vi.mocked(sayInJournal).mockClear();
	tellHeldThrough(SESSION, (text) => heardOfPick.push(text));
});

describe("an act held while another of its session waits on the person", () => {
	it("leaves the first their row: its line, its start, its count and its answers unmoved", () => {
		const { wants, standing } = rows();
		holdsRerun(wants);
		const first = standing();

		holdsMerge(wants);

		expect(standing()).toMatchObject({
			said: first?.said,
			since: first?.since,
			ask: first?.ask,
		});
		expect(standing()?.said).toBe(
			"Held for your word: running the checks again on a#1",
		);
	});

	it("comes up as its own ask once the first is answered, under the same start and its own count", () => {
		const { wants, standing, pick } = rows();
		holdsRerun(wants);
		const first = standing();
		holdsMerge(wants);

		expect(pick("Rerun a#1"), "the first row's pick was taken").toBe(true);

		expect(standing()).toMatchObject({
			said: "Held for your word: merging a#1",
			since: first?.since,
			ask: { choices: [{ label: "Merge a#1" }, { label: "Leave It" }] },
		});
		expect(standing()?.ask?.raised).toBe((first?.ask?.raised ?? 0) + 1);
		expect(yesTo(SESSION, RERUN, NOON + 2 * MINUTE)).toBeDefined();
		expect(yesTo(SESSION, MERGE, NOON + 2 * MINUTE)).toBeUndefined();
	});

	it("is answered by its own two answers alone, once it is the row", () => {
		const { wants, standing, pick } = rows();
		holdsRerun(wants);
		const first = standing();
		holdsMerge(wants);
		pick("Leave It");

		const values = (row: typeof first) =>
			row?.ask?.choices.map((one) => one.value) ?? [];
		expect(
			values(standing()).filter((value) => values(first).includes(value)),
			"it offered the first's answers",
		).toEqual([]);
		expect(pick("Merge a#1"), "the next row's pick was taken").toBe(true);
		expect(heardOfPick.at(-1)).toMatch(/merging a#1.*do it now/su);
		expect(standing(), "a row stood on").toBeUndefined();
	});

	it("comes up in the order held, three deep", () => {
		const { wants, standing, pick } = rows();
		holdsRerun(wants);
		holdsMerge(wants);
		holdsClose(wants);

		const said = [standing()?.said];
		pick("Rerun a#1");
		said.push(standing()?.said);
		pick("Merge a#1");
		said.push(standing()?.said);

		expect(said).toEqual([
			"Held for your word: running the checks again on a#1",
			"Held for your word: merging a#1",
			"Held for your word: closing b#2",
		]);
	});
});

describe("the row of the first act held", () => {
	it("says nothing of others while it stands alone", () => {
		const { wants, standing } = rows();

		holdsRerun(wants);

		expect(standing()?.asked).not.toMatch(/behind/u);
	});

	it("says how many wait behind it, and that each follows as a row of its own", () => {
		const { wants, standing } = rows();
		holdsRerun(wants);
		const alone = standing()?.asked ?? "";

		holdsMerge(wants);
		const one = standing()?.asked;
		holdsClose(wants);

		expect(one).toBe(
			`${alone} 1 more act this session holds waits behind this one, and follows as a row of its own once this one is answered.`,
		);
		expect(standing()?.asked).toBe(
			`${alone} 2 more acts this session holds wait behind this one, and each follows as a row of its own once this one is answered.`,
		);
	});

	it("is said once more for each act that joins, and for nothing else", () => {
		const { wants, heard } = rows();
		holdsRerun(wants);
		const said = heard.length;

		holdsMerge(wants);
		holdsClose(wants);

		expect(heard.length - said).toBe(2);
	});

	it("hands on the count less one as it is answered: the next says who waits behind it", () => {
		const { wants, standing, pick, heard } = rows();
		holdsRerun(wants);
		holdsMerge(wants);
		holdsClose(wants);
		const said = heard.length;

		pick("Rerun a#1");

		expect(behindSaid(standing()?.asked)).toBe("1");
		expect(heard.length - said, "the next was said more than once").toBe(1);
	});

	it("says one fewer once its session takes back an act behind it, and the journal says so", async () => {
		const { wants, standing } = rows();
		holdsRerun(wants);
		holdsMerge(wants);
		holdsClose(wants);
		const first = standing();

		takeBackWanted(SESSION, MERGE);
		await settled();

		expect(behindSaid(standing()?.asked)).toBe("1");
		expect(standing()).toMatchObject({
			said: first?.said,
			since: first?.since,
			ask: first?.ask,
		});
		expect(vi.mocked(sayInJournal).mock.calls.map(([line]) => line)).toEqual([
			"held rows: the count behind a row fell from 2 to 1 in session s-1, so a row the person put off returns for it, with no bell",
		]);
	});

	it("writes nothing in the journal as the count rises or the first is answered", async () => {
		const { wants, pick } = rows();
		holdsRerun(wants);
		holdsMerge(wants);
		pick("Rerun a#1");
		await settled();

		expect(vi.mocked(sayInJournal)).not.toHaveBeenCalled();
	});
});

describe("the session that holds an act behind others", () => {
	it("is told how many it waits behind, in the order held", () => {
		const { wants } = rows();
		holdsRerun(wants);
		holdsMerge(wants);
		holdsClose(wants);

		expect(
			[RERUN, MERGE, CLOSE].map((key) => heldBehind(SESSION, key)),
		).toEqual([0, 1, 2]);
	});

	it("waits behind one fewer once the first is answered", () => {
		const { wants, pick } = rows();
		holdsRerun(wants);
		holdsMerge(wants);
		holdsClose(wants);

		pick("Rerun a#1");

		expect([MERGE, CLOSE].map((key) => heldBehind(SESSION, key))).toEqual([
			0, 1,
		]);
	});

	it("waits behind none where the person left the one before it on its row", () => {
		const { wants, pick } = rows();
		holdsRerun(wants);
		holdsMerge(wants);

		pick("Leave It");

		expect(heldBehind(SESSION, MERGE)).toBe(0);
	});
});

describe("what stands over the acts held", () => {
	it("is a gate's own panel, raised after them and answerable now", () => {
		const { wants, standing } = rows();
		holdsRerun(wants);
		holdsMerge(wants);

		const panel = wants.raise("approval", "Send the draft?", new Date(NOON), {
			choices: [{ value: "allow", label: "Allow" }],
			take: () => TAKEN,
		});
		const over = standing()?.said;
		panel();

		expect(over).toBe("Send the draft?");
		expect(standing()?.said).toBe(
			"Held for your word: running the checks again on a#1",
		);
	});
});

describe("a yes they type where several acts are held", () => {
	it("takes the first alone, and the next comes up saying what waits behind it", async () => {
		const { wants, standing } = rows();
		holdsRerun(wants, true);
		holdsMerge(wants, true);
		holdsClose(wants, true);

		answerWanted(SESSION, true, { text: "yes", at: NOON + MINUTE }, true);
		await settled();

		expect(
			[RERUN, MERGE, CLOSE].map((key) => yesTo(SESSION, key, NOON + MINUTE)),
		).toEqual(["yes", undefined, undefined]);
		expect(standing()?.said).toBe("Held for your word: merging a#1");
		expect(standing()?.asked).toContain(
			"1 more act this session holds waits behind this one",
		);
	});

	it("is kept as having met the row they saw, with no count of rows it stood behind", () => {
		const { wants } = rows();
		holdsRerun(wants, true);
		holdsMerge(wants, true);

		const met = yesTyped(SESSION, { text: "yes", at: NOON + MINUTE });

		expect(met).toMatchObject({ did: "took", act: RERUN });
		expect(met).not.toHaveProperty("behind");
	});

	it("is kept with how many rows its act stood behind, where the row they saw was past its half day", () => {
		const { wants } = rows();
		holdsRerun(wants, true);
		noteWanted(SESSION, MERGE, "merging a#1", NOON + HOUR, {
			yes: "Merge a#1",
			typed: true,
			wants,
			now: () => NOON + HOUR,
		});

		const met = yesTyped(SESSION, {
			text: "yes",
			at: NOON + 12 * HOUR + MINUTE,
		});

		expect(met).toMatchObject({ did: "took", act: MERGE, behind: 1 });
	});
});

describe("every act held, ended or rested at once", () => {
	it("is ended by another line they type with none of those behind said in between", () => {
		const { wants, standing, heard } = rows();
		holdsRerun(wants, true);
		holdsMerge(wants, true);
		holdsClose(wants, true);
		const said = heard.length;

		answerWanted(SESSION, false, { text: "no", at: NOON + MINUTE }, true);

		expect(standing(), "a row stood on").toBeUndefined();
		expect(
			heard.slice(said).filter((want) => want.said !== null),
			"a row was said as the rest were ended",
		).toEqual([]);
	});

	it("rests for a park with none of those behind said in between, each named in the order held", async () => {
		const { wants, standing, heard } = rows();
		holdsRerun(wants);
		const first = standing();
		holdsMerge(wants);
		holdsClose(wants);
		const said = heard.length;
		let named: { raised: number }[] = [];

		restRows(SESSION, (held) => {
			named = [...held];
		});
		await settled();

		expect(named.map((one) => one.raised)).toEqual([
			first?.ask?.raised,
			(first?.ask?.raised ?? 0) + 1,
			(first?.ask?.raised ?? 0) + 2,
		]);
		expect(
			heard.slice(said).filter((want) => want.said !== null),
			"a row was said as they were lowered",
		).toEqual([]);
	});
});

describe("rows kept through a start of their session", () => {
	/** The process ends and another starts on the session, ten seconds on. */
	const startsAgain = () => {
		delete (globalThis as Record<symbol, unknown>)[
			Symbol.for("pi:held-for-the-persons-word")
		];
		const next = rows(NOON + 10_000);
		tellHeldThrough(SESSION, (text) => heardOfPick.push(text));
		raiseKeptRows(SESSION, { wants: next.wants, now: () => NOON + MINUTE });
		return next;
	};

	it("are kept in the order held", () => {
		const { wants } = rows();
		holdsRerun(wants);
		holdsMerge(wants);
		holdsClose(wants);

		expect(readKeptRows("s-1").map((row) => row.key)).toEqual([
			RERUN,
			MERGE,
			CLOSE,
		]);
	});

	it("come back in that order, the first said to the letter as it was, count and all, and said once", () => {
		const before = rows();
		holdsRerun(before.wants);
		holdsMerge(before.wants);
		holdsClose(before.wants);
		const was = before.standing();

		const { standing, pick, heard } = startsAgain();

		expect(standing()).toEqual(was);
		expect(heard.length, "the first was said more than once").toBe(1);
		pick("Rerun a#1");
		expect(standing()?.said).toBe("Held for your word: merging a#1");
		pick("Merge a#1");
		expect(standing()?.said).toBe("Held for your word: closing b#2");
	});

	it("keeps the order after one asked anew goes to the back", () => {
		const before = rows();
		holdsRerun(before.wants);
		holdsMerge(before.wants);
		// Half a day on, the rerun is tried again and asked anew.
		noteWanted(
			SESSION,
			RERUN,
			"running the checks again on a#1",
			NOON + 12 * 60 * MINUTE,
			{
				yes: "Rerun a#1",
				typed: false,
				wants: before.wants,
			},
		);
		expect(before.standing()?.said).toBe("Held for your word: merging a#1");

		const { standing } = startsAgain();

		expect(standing()?.said).toBe("Held for your word: merging a#1");
		expect(behindSaid(standing()?.asked)).toBe("1");
	});
});
