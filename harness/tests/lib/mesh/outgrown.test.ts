/**
 * What a session is told when its own record shows its work has
 * outgrown one cell: which counts are signs, the fixed words they are
 * said in, the line each saying is kept as, and when it is said again.
 */

import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	keepOutgrown,
	MOST_LETTERS,
	MOST_LINE_BYTES,
	type OutgrownLine,
	type Outgrowth,
	outgrownLine,
	outgrownLineFrom,
	outgrownSaid,
	owedTelling,
	signsOf,
	splitLine,
} from "../../../lib/mesh/outgrown.ts";

const NOON = Date.parse("2026-12-16T12:00:00Z");
const HEADER =
	"[Automated message, no human input: signs, counted from this session's own record, that its work has outgrown one cell. It asks nothing and nobody wrote it.]";
const RULE =
	"A cell starts a cell itself for a piece of work with an outcome of its own, asking nobody, its maker recorded; the only bound is the node's own start limit. mesh_sprout starts one from its words.";

/** A session at ease: nothing of its record is a sign. */
const calm: Outgrowth = {
	quest: true,
	compactions: 0,
	landings: 0,
	unanswered: 0,
	planUnchecked: 0,
	liveUnder: 0,
	started: 0,
	sought: 0,
	soughtBy: 0,
};

const counted = (over: Partial<Outgrowth>): Outgrowth => ({ ...calm, ...over });

describe("the signs that a session's work has outgrown it", () => {
	it("holds none for a session at ease", () => {
		expect(signsOf(calm)).toEqual([]);
	});

	// The design: «its context keeps filling, and it summarises itself
	// more often than its work moves on».
	it.each([
		["three compactions in a day and no landing", 3, 0, ["summarizing"]],
		["five compactions and four landings", 5, 4, ["summarizing"]],
		["two compactions and no landing", 2, 0, []],
		["three compactions and three landings", 3, 3, []],
		["four compactions and nine landings", 4, 9, []],
		// Landings that could not be read are not none: a session that
		// landed four times is not told it stands still.
		["five compactions and landings it could not read", 5, undefined, []],
	])("reads %s", (_what, compactions, landings, signs) => {
		expect(signsOf(counted({ compactions, landings }))).toEqual(signs);
	});

	// «Needs wait behind it: more are put to it than it takes.» Counted
	// by the cells that wait, so no one cell reaches it alone.
	it.each([
		[3, ["waited-on"]],
		[9, ["waited-on"]],
		[2, []],
	])(
		"reads %i cells with a question put to it and unanswered",
		(unanswered, signs) => {
			expect(signsOf(counted({ unanswered }))).toEqual(signs);
		},
	);

	// «Past about seven pieces of delegated work under way at once, the
	// cell can't follow them all.»
	it.each([
		[8, ["delegating"]],
		[7, []],
		[undefined, []],
	])("reads %s live quests under its own", (liveUnder, signs) => {
		expect(signsOf(counted({ liveUnder }))).toEqual(signs);
	});

	// A desk that answers each ask as it comes has no question waiting
	// and is a funnel all the same: what it spends is its turns.
	it.each([
		["fifteen from five cells", 15, 5, ["sought"]],
		["forty from nine cells", 40, 9, ["sought"]],
		["fifteen from four cells", 15, 4, []],
		["fourteen from nine cells", 14, 9, []],
		["a count the mesh did not give", undefined, undefined, []],
	])(
		"reads questions and findings put to it in the hour, %s",
		(_what, sought, soughtBy, signs) => {
			expect(signsOf(counted({ sought, soughtBy }))).toEqual(signs);
		},
	);

	it("names each sign that holds, in one order", () => {
		expect(
			signsOf(
				counted({
					compactions: 6,
					unanswered: 4,
					liveUnder: 12,
					sought: 20,
					soughtBy: 6,
				}),
			),
		).toEqual(["summarizing", "waited-on", "delegating", "sought"]);
	});

	it("reads a count that is no whole number as none", () => {
		expect(
			signsOf(
				counted({ compactions: Number.NaN, unanswered: -4, liveUnder: 1e99 }),
			),
		).toEqual(["delegating"]);
	});
});

describe("what a session is told of work that has outgrown it", () => {
	it("says each count on a line of its own under the harness's header, then the start rule", () => {
		const said = outgrownSaid(
			counted({
				compactions: 5,
				landings: 1,
				unanswered: 4,
				planUnchecked: 12,
				liveUnder: 2,
				sought: 18,
				soughtBy: 7,
			}),
		);

		expect(said.split("\n")).toEqual([
			HEADER,
			"Compactions this session's log holds in the last day: 5. Landings this hypha's record holds in that day: 1.",
			"Cells with a question put here in two hours and unanswered: 4.",
			"This hypha's unchecked plan items: 12. Live hyphae under it: 2.",
			"Cells this session started in the last day: 0.",
			"Questions and findings put here by address in the last hour: 18, by 7 cells.",
			RULE,
		]);
	});

	it("says what it could not read as not known, never as none", () => {
		const said = outgrownSaid(
			counted({
				compactions: 3,
				unanswered: 3,
				landings: undefined,
				planUnchecked: undefined,
				liveUnder: undefined,
				sought: undefined,
				soughtBy: undefined,
			}),
		);

		expect(said.split("\n").filter((_line, at) => at % 2 === 1)).toEqual([
			"Compactions this session's log holds in the last day: 3. Landings this hypha's record holds in that day: not known.",
			"This hypha's unchecked plan items: not known. Live hyphae under it: not known.",
			"Questions and findings put here by address in the last hour: not known, by not known cells.",
		]);
	});

	it("claims no quest's record for a session on no quest", () => {
		const said = outgrownSaid(
			counted({
				quest: false,
				compactions: 4,
				planUnchecked: undefined,
				liveUnder: undefined,
			}),
		);

		expect(said.split("\n").slice(1)).toEqual([
			"Compactions this session's log holds in the last day: 4. This session extends no hypha, so no landing is counted.",
			"Cells with a question put here in two hours and unanswered: 0.",
			"Cells this session started in the last day: 0.",
			"Questions and findings put here by address in the last hour: 0, by 0 cells.",
			RULE,
		]);
	});

	// A block the harness marks as its own holds no word a session
	// could take for an order, and none it read.
	it("states, and addresses nobody", () => {
		const said = outgrownSaid(counted({ compactions: 9, unanswered: 9 }));

		expect(said).not.toMatch(/\b(you|your|should|must|split now)\b/iu);
	});

	it("stays within its letters however large its counts", () => {
		const most = Number.MAX_SAFE_INTEGER;
		const said = outgrownSaid(
			counted({
				compactions: most,
				landings: most,
				unanswered: most,
				planUnchecked: most,
				liveUnder: most,
				started: most,
				sought: most,
				soughtBy: most,
			}),
		);

		expect(said.length).toBeLessThanOrEqual(MOST_LETTERS);
	});

	// The block's length is fixed and every sentence must fit it, so a
	// count no day reaches is said as the most one is said as. The line
	// kept holds it whole.
	it("says a count past six figures as six nines, and keeps it whole", () => {
		const over = counted({ compactions: 1_000_000, sought: 2_000_000 });

		expect(outgrownSaid(over)).toContain("in the last day: 999999. ");
		expect(outgrownSaid(over)).toContain("the last hour: 999999, by 0");
		expect(outgrownLine(over, SAID)).toMatchObject({
			compactions: 1_000_000,
			sought: 2_000_000,
		});
	});
});

const SAID = { session: "the-session", cell: "YDS9X3", at: NOON } as const;

/** The line a saying of `over` is kept as. */
const line = (over: Partial<Outgrowth>, at = NOON): OutgrownLine => {
	const kept = outgrownLine(counted(over), { ...SAID, at });
	if (kept === undefined) throw new Error("no line");
	return kept;
};

describe("the line a saying is kept as", () => {
	it("holds counts and kinds, and no word", () => {
		expect(
			outgrownLine(
				counted({ compactions: 5, landings: 1, unanswered: 4, liveUnder: 2 }),
				SAID,
			),
		).toEqual({
			kind: "outgrown",
			session: "the-session",
			cell: "YDS9X3",
			at: "2026-12-16T12:00:00.000Z",
			compactions: 5,
			landings: 1,
			unanswered: 4,
			plan_unchecked: 0,
			live_under: 2,
			started: 0,
			sought: 0,
			sought_by: 0,
			signs: ["summarizing", "waited-on"],
		});
	});

	it("keeps what was not known as null", () => {
		const kept = line({
			landings: undefined,
			planUnchecked: undefined,
			liveUnder: undefined,
			sought: undefined,
			soughtBy: undefined,
		});

		expect([
			kept.landings,
			kept.plan_unchecked,
			kept.live_under,
			kept.sought,
			kept.sought_by,
		]).toEqual([null, null, null, null, null]);
	});

	// A telling kept before the hour's asks were counted names neither,
	// and a session told then is not told again for that alone.
	it("is read back from a line kept before the hour's asks were counted, as not known", () => {
		const {
			sought: _sought,
			sought_by: _by,
			...before
		} = line({ compactions: 5 });

		expect(outgrownLineFrom(JSON.parse(JSON.stringify(before)))).toEqual({
			...before,
			sought: null,
			sought_by: null,
		});
	});

	it("is read back whole where it holds landings that were not known", () => {
		const kept = line({ unanswered: 3, landings: undefined });

		expect(outgrownLineFrom(JSON.parse(JSON.stringify(kept)))).toEqual(kept);
	});

	it("is no line at a time no date holds", () => {
		expect(outgrownLine(calm, { ...SAID, at: Number.NaN })).toBeUndefined();
	});

	it("is read back whole from what a log or a day's file gave", () => {
		const kept = line({ compactions: 5, unanswered: 3 });

		expect(outgrownLineFrom(JSON.parse(JSON.stringify(kept)))).toEqual(kept);
	});

	it.each([
		["another kind", { kind: "reading" }],
		["no session", { session: "" }],
		["a time with no zone", { at: "2026-12-16T12:00:00" }],
		["a count below nought", { compactions: -1 }],
		["a count that is words", { unanswered: "many" }],
		["asks counted below nought", { sought: -1 }],
		["askers that are words", { sought_by: "five" }],
		["a sign no list holds", { signs: ["bored"] }],
		["signs that are no list", { signs: "summarizing" }],
		["an unknown said as words", { live_under: "unknown" }],
	])("is read as no line where it holds %s", (_what, over) => {
		expect(
			outgrownLineFrom({ ...line({ compactions: 5 }), ...over }),
		).toBeUndefined();
	});

	it.each([
		["words", "outgrown"],
		["a list", []],
		["nothing", null],
	])("is read as no line from %s", (_what, kept) => {
		expect(outgrownLineFrom(kept)).toBeUndefined();
	});
});

describe("when a session is told again", () => {
	const summarizing = line({ compactions: 5 });

	/** Whether a telling is owed, as a word a failure can say. */
	const owed = (...given: Parameters<typeof owedTelling>) =>
		owedTelling(...given) ? "told" : "not told";

	it("is told the first time a sign holds", () => {
		expect(owed(undefined, summarizing, 0)).toBe("told");
	});

	it("is told nothing while no sign holds, whatever went before", () => {
		expect([
			owed(undefined, line({}), 0),
			owed(summarizing, line({}), 3),
		]).toEqual(["not told", "not told"]);
	});

	it("is not told again while the same signs hold and it has not compacted since", () => {
		const later = line({ compactions: 6, unanswered: 2 }, NOON + 60_000);

		expect(owed(summarizing, later, 0)).toBe("not told");
	});

	// On 16 December 2026 a session that compacted twice in 132
	// seconds was told twice, and one three times in its first two
	// hours: a block read that often is one a session passes over.
	it.each([
		["once", "not told", 1],
		["twice", "not told", 2],
		["three times, which is the sign anew", "told", 3],
		["five times", "told", 5],
	])(
		"having compacted %s since the last telling, is %s",
		(_what, said, since) => {
			const later = line({ compactions: 5 + since }, NOON + 60_000);

			expect(owed(summarizing, later, since)).toBe(said);
		},
	);

	it("is told again where a sign holds that did not at the last telling", () => {
		const later = line({ compactions: 5, unanswered: 3 }, NOON + 60_000);

		expect(owed(summarizing, later, 0)).toBe("told");
	});

	it("is not told again where a sign that held has gone and none is new", () => {
		const both = line({ compactions: 5, unanswered: 3 });
		const later = line({ compactions: 5 }, NOON + 60_000);

		expect(owed(both, later, 0)).toBe("not told");
	});
});

describe("the record of what sessions were told, and what they started", () => {
	let dir: string;
	beforeEach(() => {
		dir = mkdtempSync(join(tmpdir(), "outgrown-"));
	});
	afterEach(() => rmSync(dir, { recursive: true, force: true }));

	const day = () =>
		readFileSync(join(dir, "record", "2026-12-16.jsonl"), "utf8")
			.split("\n")
			.filter((text) => text !== "")
			.map((text) => JSON.parse(text));

	it("keeps a telling as one line of its UTC day's file", () => {
		const told = line({ compactions: 5 });

		expect([keepOutgrown(join(dir, "record"), told), day()]).toEqual([
			true,
			[told],
		]);
	});

	it("keeps a start beside it, naming the telling it came after", () => {
		const told = line({ compactions: 5 });
		const start = splitLine({ ...SAID, at: NOON + 90_000 }, told);
		keepOutgrown(join(dir, "record"), told);
		if (start !== undefined) keepOutgrown(join(dir, "record"), start);

		expect(day()[1]).toEqual({
			kind: "split",
			session: "the-session",
			cell: "YDS9X3",
			at: "2026-12-16T12:01:30.000Z",
			told_at: "2026-12-16T12:00:00.000Z",
		});
	});

	it("keeps a start no telling went before as told at no time", () => {
		expect(splitLine(SAID, undefined)?.told_at).toBeNull();
	});

	// A line that says no tool is a `mesh_sprout` start, as every line
	// kept before a spawn was counted is.
	it("says the tool of a start a spawn made, and none of a sprout's", () => {
		expect([
			splitLine(SAID, undefined, { held: "a-session", by: "spawn" }),
			splitLine(SAID, undefined, { held: "ab12cd34" }),
		]).toEqual([
			expect.objectContaining({ held: "a-session", by: "spawn" }),
			expect.not.objectContaining({ by: expect.anything() }),
		]);
	});

	it("says a line was not kept where its folder can't be written", () => {
		const told = line({ compactions: 5 });
		keepOutgrown(join(dir, "record"), told);

		expect(
			keepOutgrown(join(dir, "record", "2026-12-16.jsonl"), told),
			"a line was kept in a folder that is a file",
		).toBe(false);
	});

	// A start's line holds what its answer named, which is the one
	// place a string from outside reaches the record.
	it("keeps no line that would run past its bytes, and makes no file for it", () => {
		const start = splitLine(SAID, undefined, {
			held: "h".repeat(MOST_LINE_BYTES),
		});
		if (start === undefined) throw new Error("no line");

		expect([
			keepOutgrown(join(dir, "record"), start),
			existsSync(join(dir, "record", "2026-12-16.jsonl")),
		]).toEqual([false, false]);
	});
});
