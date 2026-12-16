/**
 * Every clock, pace and bound the package's code keeps has its row in
 * one table, a file a row under `data/clocks/`, and the row says the
 * number the code says.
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
 * ending `_PER_MS`, which converts a finer unit. A number said once
 * and borrowed by name, from the file's top or by import from another
 * file of the package, is read where it is borrowed, so one bound held
 * to another says so in code and both rows follow. A script's
 * constant is read too, where it is `NAME=digits` at the left margin of
 * a `.sh` or `.bash` file, so a row for one is held as any other is.
 *
 * A row is a file of its own, named for its code file and its constant
 * (`lib/mesh/a.ts` and `WAITS_MS` make `data/clocks/lib+mesh+a.ts+WAITS_MS.json`),
 * so two changes that each add a clock share no path and git joins
 * them by itself. The table began as one sorted array in
 * `data/clocks.json`, and on 16 December 2026 one row landing there
 * sent nine changes waiting at the gate back to their writers, each
 * for a row of its own added at the same line. The rows that file still
 * holds are read with the files, by where and then name, and a clock
 * said in both fails.
 *
 * The clock-named constants that stood before this rule are listed in
 * `clocks-waiting.txt`, a file and a name a line. The list is meant
 * only to fall, and this holds half of that: a line whose constant has
 * its row, moved, took a new name or is gone fails until it is taken
 * off. A line added beside a new constant passes here, and is a
 * reviewer's to refuse until a gate sets the list against main's. Only
 * code outside `tests/` is read, since a test's own waits bound no
 * session.
 *
 * What it doesn't hold: a bound named some other way, which has a row
 * only where somebody wrote one, and whose row can leave with nothing
 * said; a number said in an object, by a call or as a bigint, which
 * the rule can't read; a constant made any way but `const`, or in a
 * script anywhere but its left margin; a script's time named in
 * seconds, minutes, hours or days, which wants no row; and a
 * row's why, which is prose nothing checks. `pnpm check` reaches this
 * rule only through its own files, so after changing a clock run it by
 * name; every gate runs it with the rest of `tests/package`.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { beforeAll, describe, expect, it } from "vitest";
import { extensionOf, packageFiles } from "../code/package-files.ts";
import { clockFaults, codeSaid, namedLikeAClock } from "./clocks.ts";

const ROOT = join(import.meta.dirname, "..", "..", "..");

/** The rows of the table not yet in files of their own. */
const TABLE = join(ROOT, "data", "clocks.json");

/** The folder of the table's rows, a file each, from the package's top. */
const ROWS = "data/clocks/";

/** The list of clock-named constants still without a row. */
const LIST = join(import.meta.dirname, "clocks-waiting.txt");

/** The extensions of the files whose constants are read. */
const READ = new Set(["ts", "mts", "mjs", "cjs", "js", "sh", "bash"]);

/**
 * How long reading every code file may take. It takes a few seconds
 * alone, but a whole-suite run starves it of CPU past vitest's 5 s.
 */
const WALK_MS = 300_000;

/**
 * Whether a file of the package is code whose constants are read: not a
 * test, not a declaration, and nothing installed, which the list of
 * files holds wherever git keeps none of the package.
 */
function isRead(file: string): boolean {
	return (
		READ.has(extensionOf(file)) &&
		!file.startsWith("tests/") &&
		!file.split("/").includes("node_modules") &&
		!/\.d\.m?ts$/.test(file)
	);
}

/** What every code file outside the tests says its constants are. */
function treeSaid(): ReturnType<typeof codeSaid> {
	const sources = new Map<string, string>();
	for (const file of packageFiles(ROOT).filter(isRead)) {
		sources.set(file, readFileSync(join(ROOT, file), "utf8"));
	}
	return codeSaid(sources);
}

/**
 * What each file of the table's rows holds, by its path: what it parses
 * to, or its text where it is no JSON, which is then no row.
 */
function rowFiles(): Map<string, unknown> {
	const files = new Map<string, unknown>();
	for (const file of packageFiles(ROOT)) {
		if (!file.startsWith(ROWS) || extensionOf(file) !== "json") continue;
		const text = readFileSync(join(ROOT, file), "utf8");
		try {
			const held: unknown = JSON.parse(text);
			files.set(file, held);
		} catch {
			// No JSON is no row, and the rule says so of the file by its text.
			files.set(file, text);
		}
	}
	return files;
}

/** The waiting list's lines that aren't comments or blank. */
function waitingLines(): string[] {
	return readFileSync(LIST, "utf8")
		.split("\n")
		.map((line) => line.trim())
		.filter((line) => line !== "" && !line.startsWith("#"));
}

/** What planted files say, as the tree's would: `lib/a.ts` unless named. */
function planted(source: string | Record<string, string>) {
	const files = typeof source === "string" ? { "lib/a.ts": source } : source;
	return codeSaid(new Map(Object.entries(files))).said;
}

/** The numbers one planted file's constants say, by name. */
function read(source: string): Record<string, (number | undefined)[]> {
	return Object.fromEntries(planted(source).get("lib/a.ts") ?? []);
}

/** A planted table of one row for `lib/a.ts`. */
function tableOf(name: string, number: number, unit: string): unknown {
	return {
		version: 1,
		rows: [{ name, where: "lib/a.ts", number, unit, why: "A planted row." }],
	};
}

/** A planted table of no rows. */
const EMPTY = { version: 1, rows: [] };

describe("the package's clocks, paces and bounds", () => {
	// Read once for the cases that judge the tree.
	let tree: ReturnType<typeof codeSaid> = { said: new Map(), faults: [] };
	beforeAll(() => {
		tree = treeSaid();
	}, WALK_MS);

	it("reads a constant's number from arithmetic, and none from anything else", () => {
		expect(
			read(`
				// const COMMENTED_MS = 1;
				const text = "const QUOTED_MS = 2;";
				export const PLAIN_MS = 30_000;
				const HOUR_MS = 60 * 60 * 1000;
				const DAY_MS = 24 * HOUR_MS;
				const SPREAD_MS: number = (DAY_MS - 2 * HOUR_MS) / 2;
				const SHARE = 0.9 as const;
				const BELOW = -1e3;
				const SUMMED_MS = +5 + 2 ** 3;
				const KEPT_MS = 250 satisfies number;
				const CALLED_MS = Number(process.env.WAIT);
				const BIG_MS = 5n;
				const ENDLESS_MS = 1 / 0;
				const BORROWED_MS = 2 * ELSEWHERE_MS;
				const ROUND_MS = AROUND_MS;
				const AROUND_MS = ROUND_MS;
				const KINDS_MS = { long: 5, short: 1 };
				const lower = 4;
				let LOOSE_MS = 9;
			`),
			"literals, separators, signs, brackets and the file's own names are read; a comment, a string, a call, a bigint, no finite number, an unknown name, a loop, an object, a lower-case name and a let are not",
		).toEqual({
			PLAIN_MS: [30_000],
			HOUR_MS: [3_600_000],
			DAY_MS: [86_400_000],
			SPREAD_MS: [39_600_000],
			SHARE: [0.9],
			BELOW: [-1000],
			SUMMED_MS: [13],
			KEPT_MS: [250],
			CALLED_MS: [undefined],
			BIG_MS: [undefined],
			ENDLESS_MS: [undefined],
			BORROWED_MS: [undefined],
			ROUND_MS: [undefined],
			AROUND_MS: [undefined],
			KINDS_MS: [undefined],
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

	it("follows a name to the file's top or an import, and never into a scope", () => {
		expect(
			read(`
				import { STEP } from "./elsewhere.ts";
				function first() { const STEP = 2; const EVERY_MS = 5; }
				const EVERY_MS = 1000;
				function second() {
					const EVERY_MS = 10;
					const MOST_MS = 3 * EVERY_MS;
					const PLAIN_MS = 3 * 7;
				}
				const WAITS_MS = STEP * 1000;
				export const TWICE_MS = 2 * EVERY_MS;
			`),
			"a name at the top means the top's constant, not a function's of that name declared before it; inside a function a name is not followed, though plain arithmetic is read; each place a name is declared is said",
		).toEqual({
			STEP: [2],
			EVERY_MS: [5, 1000, 10],
			MOST_MS: [undefined],
			PLAIN_MS: [21],
			WAITS_MS: [undefined],
			TWICE_MS: [2000],
		});
		const said = planted({
			"lib/mesh/start.ts": "export const STARTS_AN_HOUR = 3;",
			"lib/units.mjs": "export const MINUTE_MS = 60_000; const HIDDEN = 1;",
			"extensions/needs/carry.ts": `
				import { STARTS_AN_HOUR as MOST } from "../../lib/mesh/start.ts";
				import { MINUTE_MS, GONE_MS } from "../../lib/units.mjs";
				import { OUTSIDE_MS } from "some-package";
				import { AWAY_MS } from "./missing.ts";
				export const NEEDS_AN_HOUR = MOST;
				const WAITS_MS = 6 * MINUTE_MS;
				const LOST_MS = GONE_MS + OUTSIDE_MS + AWAY_MS;
			`,
			"lib/round.ts": `
				import { ROUND_MS } from "./round.ts";
				export const ROUND_MS = ROUND_MS;
			`,
		});
		expect(
			Object.fromEntries(said.get("extensions/needs/carry.ts") ?? []),
			"a name imported from a file of the package, under another name too, says that file's number; one from a package, a missing file or a name the file doesn't declare says none",
		).toEqual({
			NEEDS_AN_HOUR: [3],
			WAITS_MS: [360_000],
			LOST_MS: [undefined],
		});
		expect(
			said.get("lib/round.ts")?.get("ROUND_MS"),
			"a name borrowed from itself says no number",
		).toEqual([undefined]);
	});

	it("names a file it can't read, and reads the rest", () => {
		const code = codeSaid(
			new Map([
				["lib/a.ts", "const WAITS_MS = 5;"],
				["lib/broken.ts", "const = ;"],
			]),
		);
		expect([...code.said.keys()], "the file that parses is read").toEqual([
			"lib/a.ts",
		]);
		expect(code.faults, "one fault, for the file that doesn't").toHaveLength(1);
		expect(code.faults[0], "it names the file and what to do").toMatch(
			/^lib\/broken\.ts can't be read as code \(.+\), so no constant of it is weighed: mend it, or teach the rule its syntax$/,
		);
	});

	it("passes a row that says its constant's number, in the row's unit", () => {
		const code = planted(
			"const WAITS_MS = 6 * 60 * 1000; export const MOST_WORDS = 12;",
		);
		const long = planted("const KEPT_MS = 36 * 60 * 60 * 1000;");
		expect(
			[
				...clockFaults(tableOf("WAITS_MS", 6, "min"), [], code),
				...clockFaults(tableOf("WAITS_MS", 360, "s"), [], code),
				...clockFaults(tableOf("WAITS_MS", 360_000, "ms"), [], code),
				...clockFaults(tableOf("WAITS_MS", 0.1, "h"), [], code),
				...clockFaults(tableOf("KEPT_MS", 1.5, "d"), [], long),
				// 2.01 * 1000 is 2009.9999999999998 in floats.
				...clockFaults(
					tableOf("WAITS_MS", 2.01, "s"),
					[],
					planted("const WAITS_MS = 2010;"),
				),
				...clockFaults(
					tableOf("MOST_WORDS", 12, "words"),
					["lib/a.ts WAITS_MS"],
					code,
				),
			],
			"a time in each of its units, a part of one that floats lose a little of, a count as itself, and a clock that waits",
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
			clockFaults(tableOf("WAITS_MS", 10, "h"), [], code),
			"the right number in the wrong unit",
		).toEqual([
			"lib/a.ts WAITS_MS says 10000 and its row in data/clocks.json says 10 h: change the row's number in the change that changes the constant, and its why with it",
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
		const row = { where: "lib/a.ts", why: "A planted row." };
		expect(
			clockFaults(
				{
					version: 1,
					rows: [
						{ ...row, name: "MOST_WORDS", number: 12, unit: "words" },
						{ ...row, name: "WAITS_MS", number: 9, unit: "s" },
					],
				},
				[],
				code,
			),
			"a row after one that holds is judged too",
		).toEqual([
			"lib/a.ts WAITS_MS says 10000 and its row in data/clocks.json says 9 s: change the row's number in the change that changes the constant, and its why with it",
		]);
		for (const unit of ["seconds", "constructor"]) {
			expect(
				clockFaults(tableOf("WAITS_MS", 10, unit), [], code),
				"a time said in words is read as no unit, never as the bare number",
			).toEqual([
				`data/clocks.json says lib/a.ts WAITS_MS in "${unit}", and a constant named _MS is said in one of ms, s, min, h, d`,
			]);
		}
		expect(
			clockFaults(
				tableOf("EVERY_MS", 5, "ms"),
				[],
				planted("const EVERY_MS = 5; function f() { const EVERY_MS = 10; }"),
			),
			"a name declared twice is held to its row in both places",
		).toEqual([
			"lib/a.ts EVERY_MS says 10 and its row in data/clocks.json says 5 ms: change the row's number in the change that changes the constant, and its why with it",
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
			"data/clocks.json has a row for lib/a.ts WAITS_MS, and the rule read no code file lib/a.ts: say where the constant lives now, or take the row out with the constant",
		]);
		expect(
			clockFaults(
				tableOf("WAITS_MS", 3, "s"),
				[],
				planted("const WAITS_MS = wait();"),
			),
			"a number the rule can't read",
		).toEqual([
			"lib/a.ts WAITS_MS is set to something the rule can't read as a number: say it as arithmetic over numbers and constants named at a file's top, its own or one it imports by name",
		]);
		const row = { where: "lib/a.ts", unit: "s", why: "A planted row." };
		const code = planted("const A_MS = 1000; const B_MS = 2000;");
		expect(
			clockFaults(
				{
					version: 1,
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
			"data/clocks.json has the row for lib/a.ts A_MS out of order or twice: rows go by where, then name, each as LC_ALL=C sort orders it, once each",
			"data/clocks.json has the row for lib/a.ts A_MS out of order or twice: rows go by where, then name, each as LC_ALL=C sort orders it, once each",
		]);
		expect(
			clockFaults(
				{
					version: 1,
					rows: [
						{ ...row, name: "A_MS" },
						"B_MS",
						{ ...row, name: "A_MS", number: 1, why: " " },
					],
				},
				[],
				code,
			).slice(0, 3),
			"an entry missing a field, one that is no object, and one whose why is blank",
		).toEqual([
			'data/clocks.json holds {"where":"lib/a.ts","unit":"s","why":"A planted row.","name":"A_MS"}, which is no row: say its name, where, number, unit and why',
			'data/clocks.json holds "B_MS", which is no row: say its name, where, number, unit and why',
			'data/clocks.json holds {"where":"lib/a.ts","unit":"s","why":" ","name":"A_MS","number":1}, which is no row: say its name, where, number, unit and why',
		]);
		for (const table of [[], { rows: [] }, { version: 2, rows: [] }]) {
			expect(
				clockFaults(table, [], new Map()),
				"a table with no rows, no version or another version",
			).toEqual([
				'data/clocks.json is not a table this rule reads: write it as { "version": 1, "rows": [...] }',
			]);
		}
	});

	it("refuses a clock-named constant with neither a row nor a line", () => {
		const code = planted(
			"const WAITS_MS = 5; const NEEDS_AN_HOUR = 8; const STARTS_A_DAY = f();",
		);
		expect(
			clockFaults(EMPTY, ["lib/a.ts NEEDS_AN_HOUR"], code),
			"each one not listed, readable or not",
		).toEqual([
			"lib/a.ts WAITS_MS is named like a clock and has no row: add the file data/clocks/lib+a.ts+WAITS_MS.json saying its name, where, number, unit and why",
			"lib/a.ts STARTS_A_DAY is named like a clock and has no row: add the file data/clocks/lib+a.ts+STARTS_A_DAY.json saying its name, where, number, unit and why",
		]);
	});

	it("reads a row from a file of its own, named for its code file and its constant", () => {
		const code = planted({
			"lib/mesh/a.ts": "export const WAITS_MS = 10_000;",
		});
		const row = (number: number) => ({
			name: "WAITS_MS",
			where: "lib/mesh/a.ts",
			number,
			unit: "s",
			why: "A planted row.",
		});
		const at = "data/clocks/lib+mesh+a.ts+WAITS_MS.json";
		expect(
			clockFaults(EMPTY, [], code, new Map([[at, row(10)]])),
			"a file that says the constant's number is its row",
		).toEqual([]);
		expect(
			clockFaults(
				EMPTY,
				["lib/mesh/a.ts WAITS_MS"],
				code,
				new Map([[at, row(10)]]),
			),
			"and its line no longer waits",
		).toEqual([
			'tests/package/runtime/clocks-waiting.txt still lists "lib/mesh/a.ts WAITS_MS", which has its row now: take the line off',
		]);
		expect(
			clockFaults(EMPTY, [], code, new Map([[at, row(9)]])),
			"a file that says another number is named in the fault",
		).toEqual([
			`lib/mesh/a.ts WAITS_MS says 10000 and its row in ${at} says 9 s: change the row's number in the change that changes the constant, and its why with it`,
		]);
		expect(
			clockFaults(
				EMPTY,
				[],
				code,
				new Map([["data/clocks/waits.json", row(10)]]),
			),
			"a file named another way is told its name, and still stands as the row",
		).toEqual([
			`data/clocks/waits.json holds the row for lib/mesh/a.ts WAITS_MS, and a row's file is named for its code file and its constant: name it ${at}`,
		]);
		expect(
			clockFaults(
				EMPTY,
				[],
				code,
				new Map<string, unknown>([
					[at, { ...row(10), why: "" }],
					["data/clocks/torn.json", '{ "name": '],
				]),
			),
			"a file that is no row, or no JSON, is said, and its clock still wants a row",
		).toEqual([
			`${at} holds {"name":"WAITS_MS","where":"lib/mesh/a.ts","number":10,"unit":"s","why":""}, which is no row: say its name, where, number, unit and why`,
			'data/clocks/torn.json holds "{ \\"name\\": ", which is no row: say its name, where, number, unit and why',
			`lib/mesh/a.ts WAITS_MS is named like a clock and has no row: add the file ${at} saying its name, where, number, unit and why`,
		]);
		expect(
			clockFaults(
				{ version: 1, rows: [row(10)] },
				[],
				code,
				new Map([[at, row(10)]]),
			),
			"a clock said in the old table and in a file is said once too often",
		).toEqual([
			`lib/mesh/a.ts WAITS_MS has a row in data/clocks.json and another in ${at}: a clock has one row, so take one of the two out`,
		]);
		expect(
			clockFaults({ version: 1, rows: [row(10)] }, [], code),
			"a row the old table still holds stands as it did",
		).toEqual([]);
	});

	it("takes a line that names one constant by its folder, and no more than one", () => {
		const code = planted({
			"lib/a/one.ts": "const WAITS_MS = 5;",
			"lib/a/two.ts": "const WAITS_MS = 7;",
			"lib/b/one.ts": "const WAITS_MS = 9;",
		});
		expect(
			clockFaults(
				EMPTY,
				["lib/a/ WAITS_MS", "lib/a/two.ts WAITS_MS", "lib/b/one.ts WAITS_MS"],
				code,
			),
			"the folder's line stands for the one file of it with no line of its own",
		).toEqual([]);
		expect(
			clockFaults(EMPTY, ["lib/a/ WAITS_MS", "lib/b/one.ts WAITS_MS"], code),
			"two constants behind one folder's line",
		).toEqual([
			'tests/package/runtime/clocks-waiting.txt lists "lib/a/ WAITS_MS" by its folder, and 2 constants of that name wait there with no line of their own: a folder\'s line stands for one, so list the others by their files',
		]);
		expect(
			clockFaults(
				EMPTY,
				[
					"lib/ WAITS_MS",
					"lib/a/ WAITS_MS",
					"lib/a/one.ts WAITS_MS",
					"lib/a/two.ts WAITS_MS",
					"lib/b/one.ts WAITS_MS",
				],
				code,
			),
			"a folder's line nothing waits behind, and one for a folder above the file's own",
		).toEqual([
			'tests/package/runtime/clocks-waiting.txt lists "lib/ WAITS_MS", and no such constant waits there now: take the line off, and where the constant only moved or took a new name, give it its row',
			'tests/package/runtime/clocks-waiting.txt lists "lib/a/ WAITS_MS", and no such constant waits there now: take the line off, and where the constant only moved or took a new name, give it its row',
		]);
	});

	it("refuses a waiting line that no longer waits", () => {
		const code = planted("const WAITS_MS = 5000;");
		expect(
			clockFaults(tableOf("WAITS_MS", 5, "s"), ["lib/a.ts WAITS_MS"], code),
			"a line whose constant has its row",
		).toEqual([
			'tests/package/runtime/clocks-waiting.txt still lists "lib/a.ts WAITS_MS", which has its row now: take the line off',
		]);
		expect(
			clockFaults(
				EMPTY,
				["lib/a.ts GONE_MS", "lib/a.ts WAITS_MS", "lib/b.ts WAITS_MS"],
				code,
			),
			"a line whose constant or file is gone",
		).toEqual([
			'tests/package/runtime/clocks-waiting.txt lists "lib/a.ts GONE_MS", and no such constant waits there now: take the line off, and where the constant only moved or took a new name, give it its row',
			'tests/package/runtime/clocks-waiting.txt lists "lib/b.ts WAITS_MS", and no such constant waits there now: take the line off, and where the constant only moved or took a new name, give it its row',
		]);
		expect(
			clockFaults(EMPTY, ["lib/a.ts WAITS_MS", "lib/a.ts WAITS_MS"], code),
			"a line said twice",
		).toEqual([
			'tests/package/runtime/clocks-waiting.txt has the line "lib/a.ts WAITS_MS" out of order or twice: lines go as LC_ALL=C sort orders them, once each',
		]);
	});

	it("reads a script's constants at its left margin, and holds a row to one", () => {
		const script = [
			"#!/usr/bin/env bash",
			"WAIT_SECONDS=30",
			"readonly KEPT_DAYS=7 # a week",
			"export MOST=12",
			"declare -r FEW=3",
			"CORES=$(nproc)",
			"ONCE=1 exec true",
			"lower=4",
			"give_up() {",
			"  INSIDE=9",
			"}",
			"",
		].join("\n");
		const said = planted({ "scripts/a.sh": script });
		expect(
			Object.fromEntries(said.get("scripts/a.sh") ?? []),
			"a name in capitals set at the margin is read: its digits, or none where it is set to anything else",
		).toEqual({
			WAIT_SECONDS: [30],
			KEPT_DAYS: [7],
			MOST: [12],
			FEW: [3],
			CORES: [undefined],
			ONCE: [undefined],
		});
		const rowOf = (name: string, number: number, unit: string) => ({
			version: 1,
			rows: [
				{ name, where: "scripts/a.sh", number, unit, why: "A planted row." },
			],
		});
		expect(
			clockFaults(rowOf("WAIT_SECONDS", 30, "s"), [], said),
			"a row that says the script's number",
		).toEqual([]);
		expect(
			[
				...clockFaults(rowOf("WAIT_SECONDS", 20, "s"), [], said),
				...clockFaults(rowOf("CORES", 16, "cores"), [], said),
				...clockFaults(rowOf("INSIDE", 9, "tries"), [], said),
			],
			"a row that says another number, one whose constant isn't digits, and one for a name set inside a function",
		).toEqual([
			"scripts/a.sh WAIT_SECONDS says 30 and its row in data/clocks.json says 20 s: change the row's number in the change that changes the constant, and its why with it",
			"scripts/a.sh CORES is set to something the rule can't read as a number: in a script, say it as NAME=digits at the left margin, alone on its line but for a comment",
			"data/clocks.json has a row for scripts/a.sh INSIDE, and scripts/a.sh declares no constant INSIDE: name it as it is now, or take the row out with the constant",
		]);
		expect(
			clockFaults(EMPTY, [], planted({ "scripts/a.bash": "WAIT_MS=500\n" })),
			"a script's constant named like a clock wants its row as any other does",
		).toEqual([
			"scripts/a.bash WAIT_MS is named like a clock and has no row: add the file data/clocks/scripts+a.bash+WAIT_MS.json saying its name, where, number, unit and why",
		]);
	});

	it("holds a constant named as a unit to its unit, with no row", () => {
		expect(
			clockFaults(
				EMPTY,
				[],
				planted("const HOUR_MS = 60 * 60 * 1000; const DAY_MS = 24 * HOUR_MS;"),
			),
			"a unit that says its own number takes no row and no line",
		).toEqual([]);
		expect(
			clockFaults(
				EMPTY,
				[],
				planted("const MINUTE_MS = 6000; const WEEK_MS = week();"),
			),
			"one that says another number, or none the rule reads",
		).toEqual([
			"lib/a.ts MINUTE_MS is named as a unit and doesn't say 60000: say the unit's own number, or give the constant a name of its own and a row",
			"lib/a.ts WEEK_MS is named as a unit and doesn't say 604800000: say the unit's own number, or give the constant a name of its own and a row",
		]);
	});

	it("reads the package's code and nothing else", () => {
		const files = [...tree.said.keys()];
		expect(
			["extensions/", "host/", "lib/", "scripts/"].filter((folder) =>
				files.some((file) => file.startsWith(folder)),
			),
			"each folder of code is read",
		).toEqual(["extensions/", "host/", "lib/", "scripts/"]);
		expect(
			files.some((file) => file.endsWith(".mjs")),
			"a module written as .mjs is read with the .ts ones",
		).toBe(true);
		expect(
			[
				"lib/a.ts",
				"scripts/pi-host.mjs",
				"scripts/a.sh",
				"tests/scripts/a.sh",
				"tests/lib/a.test.ts",
				"lib/a.d.ts",
				"lib/a.d.mts",
				"node_modules/installed/index.ts",
				"lib/node_modules/installed/index.mjs",
				"lib/a.tsx",
				"docs/a.md",
			].filter(isRead),
			"a test, a declaration, an installed package and what isn't read as code are passed by",
		).toEqual(["lib/a.ts", "scripts/pi-host.mjs", "scripts/a.sh"]);
	});

	it("says each of its clocks in the table, or lists it as waiting", () => {
		const table: unknown = JSON.parse(readFileSync(TABLE, "utf8"));
		expect(
			[
				...tree.faults,
				...clockFaults(table, waitingLines(), tree.said, rowFiles()),
			],
			"each line says what to do; a row is { name, where, number, unit, why } in a file of its own under data/clocks/",
		).toEqual([]);
	});
});
