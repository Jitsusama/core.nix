import { mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { COUNTS_IN_HOME, countsDir } from "../../lib/internal/counts-folder.ts";
import {
	type Counted,
	notHeld,
	shareCounts,
} from "../../scripts/counts-shared.ts";

const DAY = "2026-12-15";

/** The files `into` holds for the day, none where it holds no folder for it. */
const writtenFor = (into: string): string[] =>
	readdirSync(into).includes(DAY) ? readdirSync(join(into, DAY)) : [];
const MACHINES = new Set(["skiff", "tern"]);
const WORDS = ["kind", "pair", "from", "on", "began", "a made machine"];

/** A section of the name `name` whose rows are `rows`, for `day`. */
const section = (
	rows: Counted["rows"],
	name = "runs-by-pair",
	day = DAY,
): Counted => ({ name, day, rows });

const folders: string[] = [];
const folder = () => {
	const made = mkdtempSync(join(tmpdir(), "counts-shared-"));
	folders.push(made);
	return made;
};
afterEach(() => {
	for (const made of folders.splice(0)) {
		rmSync(made, { recursive: true, force: true });
	}
	vi.unstubAllEnvs();
});

describe("what a count may hold where a run from another machine reads it", () => {
	it("holds numbers, a day, a listed machine, a cell's address and its section's words", () => {
		const rows = [
			{ kind: "pair", from: "skiff", on: "a made machine", began: 4 },
			{ kind: "pair", from: "SKSS47", on: "tern", began: 0.5 },
			{ kind: "pair", from: DAY, on: "tern", began: -1 },
		];
		expect(notHeld(rows, WORDS, MACHINES)).toBeUndefined();
	});

	it.each([
		["a sentence", "the far fence refused the folder it began in"],
		["a path", "/home/someone/src/thing"],
		["a quest's id", "QEST-20261216-SKSS47"],
		["a machine its node doesn't list", "wren"],
		["a day with a clock time", "2026-12-15T12:00:00Z"],
		["an address of other than six", "SKSS4"],
		["a word of another case", "Pair"],
		["nothing", ""],
	])("refuses %s, naming the column and never the string", (_what, free) => {
		const why = notHeld([{ kind: "pair", from: free }], WORDS, MACHINES);
		expect(why).toContain('"from"');
		expect(why).toContain("row 1");
		if (free !== "") expect(why).not.toContain(free);
	});

	it.each([
		["a column that is no word of its section", [{ title: 1 }]],
		["a number that is none", [{ began: Number.NaN }]],
		["a number without end", [{ began: Number.POSITIVE_INFINITY }]],
		["a value of another kind", [{ began: true }]],
		["a row in a row", [{ began: { deeper: 1 } }]],
		["a row that is a list", [[1, 2]]],
	])("refuses %s", (_what, rows) => {
		expect(notHeld(rows as Counted["rows"], WORDS, MACHINES)).toBeTypeOf(
			"string",
		);
	});

	it("refuses more rows than a count holds", () => {
		const rows = Array.from({ length: 2001 }, () => ({ began: 1 }));
		expect(notHeld(rows, WORDS, MACHINES)).toContain("2001 rows");
	});
});

describe("the counts written for a run from another machine", () => {
	it("writes a section that holds its shape as a file of its own, by day", () => {
		const into = folder();
		const rows = [
			{ kind: "pair", from: "skiff", on: "a made machine", began: 4 },
		];
		const said = shareCounts(DAY, [section(rows)], MACHINES, into);
		const file = join(into, DAY, "runs-by-pair.json");
		expect(JSON.parse(readFileSync(file, "utf8"))).toEqual({
			schema: "pi.counts/1",
			section: "runs-by-pair",
			day: DAY,
			rows,
		});
		expect(said).toContain("- runs-by-pair: written, 1 rows");
	});

	it("leaves out a section holding one free string, and says which and why", () => {
		const into = folder();
		const rows = [
			{ kind: "pair", from: "skiff", on: "tern", began: 4 },
			{ kind: "pair", from: "skiff", on: "the folder it began in", began: 1 },
		];
		const said = shareCounts(DAY, [section(rows)], MACHINES, into);
		expect(writtenFor(into)).toEqual([]);
		expect(said).toContain("- runs-by-pair: left out:");
		expect(said).toContain('"on"');
		expect(said).toContain("row 2");
		expect(said).not.toContain("the folder it began in");
	});

	it("takes away the file an earlier pass of the day wrote for a section now left out", () => {
		const into = folder();
		const good = [{ kind: "pair", from: "skiff", on: "tern", began: 4 }];
		shareCounts(DAY, [section(good)], MACHINES, into);
		const bad = [{ kind: "pair", from: "skiff", on: "anything else" }];
		shareCounts(DAY, [section(bad)], MACHINES, into);
		expect(writtenFor(into)).toEqual([]);
	});

	it("leaves out a section no list in code names, whatever it holds", () => {
		const into = folder();
		const said = shareCounts(
			DAY,
			[section([{ began: 1 }], "spend-by-quest")],
			MACHINES,
			into,
		);
		expect(readdirSync(into)).toEqual([]);
		expect(said).toContain("- a section no list in code names: left out");
		expect(said).not.toContain("spend-by-quest");
	});

	it("leaves out a section its own code left out, saying why as given", () => {
		const into = folder();
		const said = shareCounts(
			DAY,
			[{ name: "runs-by-pair", leftOut: "its record is no work realm's" }],
			MACHINES,
			into,
		);
		expect(readdirSync(into)).toEqual([]);
		expect(said).toContain(
			"- runs-by-pair: left out: its record is no work realm's",
		);
	});

	it("leaves out every machine's name where the node listed no machines", () => {
		const into = folder();
		const rows = [{ kind: "pair", from: "skiff", began: 4 }];
		const said = shareCounts(DAY, [section(rows)], undefined, into);
		expect(readdirSync(into)).toEqual([]);
		expect(said).toContain("- runs-by-pair: left out:");
	});

	it("writes nothing for a day that is none", () => {
		const into = folder();
		const said = shareCounts(
			"2026-12-15T00:00:00Z",
			[section([{ began: 1 }])],
			MACHINES,
			into,
		);
		expect(readdirSync(into)).toEqual([]);
		expect(said).toContain("no day");
	});

	it("removes the days past thirty back, and nothing that is no day's folder", () => {
		const into = folder();
		for (const day of ["2026-11-14", "2026-11-16"]) {
			const counted = section([{ began: 1 }], "runs-by-pair", day);
			shareCounts(day, [counted], MACHINES, into);
		}
		const byHand = basename(mkdtempSync(join(into, "kept-by-hand-")));
		shareCounts(DAY, [section([{ began: 1 }])], MACHINES, into);
		expect(readdirSync(into).sort()).toEqual(["2026-11-16", DAY, byHand]);
	});

	it("says a folder it can't write in the section's place, and throws nothing", () => {
		const into = folder();
		shareCounts(DAY, [section([{ began: 1 }])], MACHINES, into);
		// A file where the folder should be: the count just written.
		const aFile = join(into, DAY, "runs-by-pair.json");
		const said = shareCounts(DAY, [section([{ began: 1 }])], MACHINES, aFile);
		expect(said).toContain("- runs-by-pair: left out: it couldn't be written");
	});
});

describe("the folder the counts are written in", () => {
	it("is the one the strict profile names under the home", () => {
		vi.stubEnv("XDG_STATE_HOME", "");
		vi.stubEnv("HOME", "/home/someone");
		expect(countsDir()).toBe(join("/home/someone", COUNTS_IN_HOME));
	});
});
