/**
 * Every clock, pace and bound the package's code keeps has its row in
 * one table, `data/clocks.json`, and the row says the number the code
 * says.
 *
 * How long something waits, how often it looks and how many it lets
 * through decide what a session does when nobody is watching, and each
 * was a constant in the file that used it, said again in a note here
 * and a README there. No one place said them all, so nobody could read
 * what the harness is bound by, and a number changed in source left its
 * note saying the old one: on 16 December 2026 a need's starts went
 * from 8 an hour to 3, and what said so was a line of a note two folders
 * away.
 *
 * So a row names a constant, the file that declares it, its number, its
 * unit and why, and this fails where the two differ, where a row's
 * constant is gone, and where a constant named like a clock (`_MS`,
 * `_AN_HOUR`, `_A_DAY`) has no row. A constant named `_MS` is said in
 * its row in `ms`, `s`, `min`, `h` or `d`, so a reader meets 6 min and
 * not 360000; any other is said as its own number, its unit in words.
 * `SECOND_MS`, `MINUTE_MS`, `HOUR_MS`, `DAY_MS` and `WEEK_MS` bound
 * nothing and take no row: each is held to its unit. Nor does a name
 * ending `_PER_MS`, which converts a finer unit.
 *
 * The clock-named constants that stood before this rule are listed in
 * `clocks-waiting.txt`, a file and a name a line. The list only falls: a
 * line whose constant has its row, moved, took a new name or is gone
 * fails until it is taken off, and a new constant gets a row, never a
 * line. Only code outside `tests/` is read, since a test's own waits
 * bound no session. What it doesn't hold: a bound named some other way,
 * which has a row only where somebody wrote one, and a number said in an
 * object, by a call or by an imported name, which the rule can't read.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { beforeAll, describe, expect, it } from "vitest";
import { extensionOf, packageFiles } from "../code/package-files.ts";
import { clockFaults, constantsSaid, namedLikeAClock } from "./clocks.ts";

const ROOT = join(import.meta.dirname, "..", "..", "..");

/** The table of clocks, paces and bounds. */
const TABLE = join(ROOT, "data", "clocks.json");

/** The list of clock-named constants still without a row, which only falls. */
const LIST = join(import.meta.dirname, "clocks-waiting.txt");

/** The extensions of the files whose constants are read. */
const READ = new Set(["ts", "mts", "mjs", "cjs", "js", "tsx"]);

/**
 * How long reading every code file may take. It takes a few seconds
 * alone, but a whole-suite run starves it of CPU past vitest's 5 s.
 */
const WALK_MS = 300_000;

/** What every code file outside the tests says its constants are. */
function treeSaid(): Map<string, Map<string, (number | undefined)[]>> {
	const said = new Map<string, Map<string, (number | undefined)[]>>();
	for (const file of packageFiles(ROOT)) {
		if (file.startsWith("tests/") || /\.d\.m?ts$/.test(file)) continue;
		if (!READ.has(extensionOf(file))) continue;
		said.set(file, constantsSaid(readFileSync(join(ROOT, file), "utf8")));
	}
	return said;
}

/** The waiting list's lines that aren't comments or blank. */
function waitingLines(): string[] {
	return readFileSync(LIST, "utf8")
		.split("\n")
		.map((line) => line.trim())
		.filter((line) => line !== "" && !line.startsWith("#"));
}

/** What one planted file says, as the tree's would be. */
function planted(
	source: string,
): Map<string, Map<string, (number | undefined)[]>> {
	return new Map([["lib/a.ts", constantsSaid(source)]]);
}

/** A planted table of one row for `lib/a.ts`. */
function tableOf(name: string, number: number, unit: string): unknown {
	return {
		version: 1,
		rows: [{ name, where: "lib/a.ts", number, unit, why: "A planted row." }],
	};
}

describe("the package's clocks, paces and bounds", () => {
	// Read once for the cases that judge the tree.
	let said = new Map<string, Map<string, (number | undefined)[]>>();
	beforeAll(() => {
		said = treeSaid();
	}, WALK_MS);

	it("reads a constant's number from arithmetic, and none from anything else", () => {
		const read = constantsSaid(`
			// const COMMENTED_MS = 1;
			const text = "const QUOTED_MS = 2;";
			export const PLAIN_MS = 30_000;
			const HOUR_MS = 60 * 60 * 1000;
			const DAY_MS = 24 * HOUR_MS;
			const SPREAD_MS: number = (DAY_MS - 2 * HOUR_MS) / 2;
			const SHARE = 0.9 as const;
			const BELOW = -1e3;
			const CALLED_MS = Number(process.env.WAIT);
			const BIG_MS = 5n;
			const BORROWED_MS = 2 * ELSEWHERE_MS;
			const ROUND_MS = AROUND_MS;
			const AROUND_MS = ROUND_MS;
			const KINDS_MS = { long: 5, short: 1 };
			const lower = 4;
			function inner() { const NESTED_MS = 7; const NESTED_MS_TOO = text; }
		`);
		expect(
			Object.fromEntries(read),
			"literals, separators, signs, brackets and the file's own names are read; a comment, a string, a call, a bigint, an unknown name, a loop, an object and a lower-case name are not",
		).toEqual({
			PLAIN_MS: [30_000],
			HOUR_MS: [3_600_000],
			DAY_MS: [86_400_000],
			SPREAD_MS: [39_600_000],
			SHARE: [0.9],
			BELOW: [-1000],
			CALLED_MS: [undefined],
			BIG_MS: [undefined],
			BORROWED_MS: [undefined],
			ROUND_MS: [undefined],
			AROUND_MS: [undefined],
			KINDS_MS: [undefined],
			NESTED_MS: [7],
			NESTED_MS_TOO: [undefined],
		});
		expect(
			[
				"WAITS_MS",
				"NEEDS_AN_HOUR",
				"STARTS_A_DAY",
				"MOST_WORDS",
				"MS",
				"NS_PER_MS",
			].filter(namedLikeAClock),
			"a name is a clock's by its ending, and a conversion's is none",
		).toEqual(["WAITS_MS", "NEEDS_AN_HOUR", "STARTS_A_DAY"]);
	});

	it("passes a row that says its constant's number, in the row's unit", () => {
		const code = planted(
			"const WAITS_MS = 6 * 60 * 1000; export const MOST_WORDS = 12;",
		);
		expect(
			[
				...clockFaults(tableOf("WAITS_MS", 6, "min"), [], code),
				...clockFaults(tableOf("WAITS_MS", 360, "s"), [], code),
				...clockFaults(tableOf("WAITS_MS", 360_000, "ms"), [], code),
				...clockFaults(
					tableOf("MOST_WORDS", 12, "words"),
					["lib/a.ts WAITS_MS"],
					code,
				),
			],
			"a time in any of its units, a count as itself, and a clock that waits",
		).toEqual([]);
	});

	it("refuses a row whose number is not its constant's", () => {
		const code = planted("const WAITS_MS = 10_000; const MOST_WORDS = 12;");
		expect(
			clockFaults(tableOf("WAITS_MS", 3, "s"), [], code),
			"a time that differs",
		).toEqual([
			"lib/a.ts WAITS_MS says 10000 and its row in data/clocks.json says 3 s: change the row's number in the change that changes the constant, and its why with it",
		]);
		expect(
			clockFaults(
				tableOf("MOST_WORDS", 8, "words"),
				["lib/a.ts WAITS_MS"],
				code,
			),
			"a count that differs",
		).toEqual([
			"lib/a.ts MOST_WORDS says 12 and its row in data/clocks.json says 8 words: change the row's number in the change that changes the constant, and its why with it",
		]);
		expect(
			clockFaults(tableOf("WAITS_MS", 10, "seconds"), [], code),
			"a time said in words is read as no unit, never as the bare number",
		).toEqual([
			'data/clocks.json says lib/a.ts WAITS_MS in "seconds", and a constant named _MS is said in one of ms, s, min, h, d',
		]);
	});

	it("refuses a row whose constant is gone, unread, twice or out of order", () => {
		expect(
			clockFaults(tableOf("WAITS_MS", 3, "s"), [], planted("const a = 1;")),
			"a constant the file no longer declares",
		).toEqual([
			"data/clocks.json has a row for lib/a.ts WAITS_MS, and lib/a.ts declares no constant WAITS_MS: name it as it is now, or take the row out with the constant",
		]);
		expect(
			clockFaults(tableOf("WAITS_MS", 3, "s"), [], new Map()),
			"a file that is gone",
		).toEqual([
			"data/clocks.json has a row for lib/a.ts WAITS_MS, and the package has no code file lib/a.ts: say where the constant lives now, or take the row out with the constant",
		]);
		expect(
			clockFaults(
				tableOf("WAITS_MS", 3, "s"),
				[],
				planted("const WAITS_MS = wait();"),
			),
			"a number the rule can't read",
		).toEqual([
			"lib/a.ts WAITS_MS is set to something the rule can't read as a number: say it as arithmetic over numbers and the file's own constants",
		]);
		const row = { where: "lib/a.ts", unit: "s", why: "A planted row." };
		const code = planted("const A_MS = 1000; const B_MS = 2000;");
		expect(
			clockFaults(
				{
					rows: [
						{ ...row, name: "B_MS", number: 2 },
						{ ...row, name: "A_MS", number: 1 },
						{ ...row, name: "A_MS", number: 1 },
					],
				},
				[],
				code,
			),
			"rows unsorted, and one said twice",
		).toEqual([
			"data/clocks.json has the row for lib/a.ts A_MS out of order or twice: rows go by where, then name, once each",
			"data/clocks.json has the row for lib/a.ts A_MS out of order or twice: rows go by where, then name, once each",
		]);
		expect(
			clockFaults({ rows: [{ ...row, name: "A_MS" }, "B_MS"] }, [], code).slice(
				0,
				2,
			),
			"an entry missing a field, and one that is no object",
		).toEqual([
			'data/clocks.json holds {"where":"lib/a.ts","unit":"s","why":"A planted row.","name":"A_MS"}, which is no row: say its name, where, number, unit and why',
			'data/clocks.json holds "B_MS", which is no row: say its name, where, number, unit and why',
		]);
		expect(
			clockFaults([], [], new Map()),
			"a table that holds no rows at all",
		).toEqual([
			'data/clocks.json holds no list of rows: write it as { "version": 1, "rows": [...] }',
		]);
	});

	it("refuses a clock-named constant with neither a row nor a line", () => {
		const code = planted(
			"const WAITS_MS = 5; const NEEDS_AN_HOUR = 8; const STARTS_A_DAY = f();",
		);
		expect(
			clockFaults({ rows: [] }, ["lib/a.ts NEEDS_AN_HOUR"], code),
			"each one not listed, readable or not",
		).toEqual([
			"lib/a.ts WAITS_MS is named like a clock and has no row: add one to data/clocks.json saying its number, unit and why",
			"lib/a.ts STARTS_A_DAY is named like a clock and has no row: add one to data/clocks.json saying its number, unit and why",
		]);
	});

	it("refuses a waiting line that no longer waits, so the list only falls", () => {
		const code = planted("const WAITS_MS = 5000;");
		expect(
			clockFaults(tableOf("WAITS_MS", 5, "s"), ["lib/a.ts WAITS_MS"], code),
			"a line whose constant has its row",
		).toEqual([
			'tests/package/runtime/clocks-waiting.txt still lists "lib/a.ts WAITS_MS", which has its row now: take the line off',
		]);
		expect(
			clockFaults(
				{ rows: [] },
				["lib/a.ts GONE_MS", "lib/a.ts WAITS_MS", "lib/b.ts WAITS_MS"],
				code,
			),
			"a line whose constant or file is gone",
		).toEqual([
			'tests/package/runtime/clocks-waiting.txt lists "lib/a.ts GONE_MS", and no such constant waits there now: take the line off, and where the constant only moved or took a new name, give it its row',
			'tests/package/runtime/clocks-waiting.txt lists "lib/b.ts WAITS_MS", and no such constant waits there now: take the line off, and where the constant only moved or took a new name, give it its row',
		]);
		expect(
			clockFaults(
				{ rows: [] },
				["lib/a.ts WAITS_MS", "lib/a.ts WAITS_MS"],
				code,
			),
			"a line said twice",
		).toEqual([
			'tests/package/runtime/clocks-waiting.txt has the line "lib/a.ts WAITS_MS" out of order or twice: lines are sorted, once each',
		]);
	});

	it("holds a constant named as a unit to its unit, with no row", () => {
		expect(
			clockFaults(
				{ rows: [] },
				[],
				planted("const HOUR_MS = 60 * 60 * 1000; const DAY_MS = 24 * HOUR_MS;"),
			),
			"a unit that says its own number takes no row and no line",
		).toEqual([]);
		expect(
			clockFaults(
				{ rows: [] },
				[],
				planted("const MINUTE_MS = 6000; const WEEK_MS = week();"),
			),
			"one that says another number, or none the rule reads",
		).toEqual([
			"lib/a.ts MINUTE_MS is named as a unit and doesn't say 60000: say the unit's own number, or give the constant a name of its own and a row",
			"lib/a.ts WEEK_MS is named as a unit and doesn't say 604800000: say the unit's own number, or give the constant a name of its own and a row",
		]);
	});

	it("reads the package's code, so the case after this one judges something", () => {
		const clocks = [...said.values()].flatMap((constants) =>
			[...constants.keys()].filter(namedLikeAClock),
		);
		expect(
			clocks.length,
			"the clock-named constants found in the code outside tests/",
		).toBeGreaterThan(100);
	});

	it("says each of its clocks in the table, or lists it as waiting", () => {
		const table: unknown = JSON.parse(readFileSync(TABLE, "utf8"));
		expect(
			clockFaults(table, waitingLines(), said),
			"each line says what to do; a row is { name, where, number, unit, why } in data/clocks.json",
		).toEqual([]);
	});
});
