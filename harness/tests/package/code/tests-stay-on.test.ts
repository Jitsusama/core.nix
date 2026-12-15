/**
 * The tests stay on: the skips in the package's tests only fall.
 *
 * A skipped test passes without running, so what it would have caught
 * goes uncaught for as long as the skip stands, and a run that counts
 * its passes says nothing of it. On 15 December a change that turned a
 * case from `it(` to `it.skip(` passed the merge gate whole, as did
 * five other ways of making the checks test less: nothing held the
 * count. So the skips found before this check are listed per file in
 * `skips-waiting.txt`, and the list only shrinks: a file may not gain
 * one, and a file that loses one has its count lowered. merge-gate.sh
 * runs main's copy of this over every change it merges, and refuses a
 * change whose list holds a line or a count main's doesn't.
 *
 * A skip is a case, a group or a bench turned off where it is written:
 * `.skip` and `.todo`; `.only`, which turns off every case beside it;
 * `.fails`, which passes a case because it fails; the `x` names some
 * runners give the same (`xit`, `xdescribe`, `xtest`); and a `skipIf`
 * or `runIf` whose condition is written `true` or `false`, a skip by
 * another name. A `skipIf` or `runIf` that asks the machine something
 * (its platform, a tool, root) is none, since it runs wherever it can,
 * and nor is a case that skips itself as it runs (`context.skip()`),
 * which no line's shape tells from one that had to: those are a
 * reader's to weigh. A name inside a string or a comment on its line
 * is no skip; one inside a template that spans lines is read as code,
 * since no line of it says where it stands.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { extensionOf, packageFiles } from "./package-files.ts";

const ROOT = join(import.meta.dirname, "..", "..", "..");

/** The shrink-only list of test files and how many skips each still has. */
const LIST = join(import.meta.dirname, "skips-waiting.txt");

/**
 * How long a walk of the whole tree may take on a busy machine: as long
 * as merge-gate.sh gives it, since this limit wins over the gate's.
 */
const WALK = { timeout: 300_000 };

/** The extensions a test, or what a test imports, is written in. */
const SCRIPT = new Set(["ts", "mts", "cts", "tsx", "js", "mjs", "cjs", "jsx"]);

/** The shapes a skip is written in, each found wherever it is on a line. */
const SKIPS = [
	/\b(?:it|test|describe|suite|bench)(?:\.\w+)*\.(?:skip|todo|only|fails)\b/g,
	/\bx(?:it|describe|test)\s*\(/g,
	/\.(?:skipIf|runIf)\(\s*(?:true|false)\s*\)/g,
];

/** The marks a string opens and closes with. */
const QUOTES = ['"', "'", "`"];

/** Whether what stands at the end of `before` is inside a string it opened. */
function quoted(before: string): boolean {
	return QUOTES.some((quote) => before.split(quote).length % 2 === 0);
}

/**
 * Whether what follows `before` on its line is a comment's: past a `//`
 * no string holds, or on a line of a block comment, which opens with
 * its `/*` or its `*`.
 */
function commented(before: string): boolean {
	const opening = before.trimStart();
	if (opening.startsWith("/*") || opening.startsWith("*")) return true;
	for (
		let at = before.indexOf("//");
		at !== -1;
		at = before.indexOf("//", at + 2)
	) {
		if (!quoted(before.slice(0, at))) return true;
	}
	return false;
}

/** How many skips a line of a test's code holds. */
function skipsIn(line: string): number {
	let found = 0;
	for (const shape of SKIPS) {
		for (const match of line.matchAll(shape)) {
			const before = line.slice(0, match.index);
			if (!quoted(before) && !commented(before)) found += 1;
		}
	}
	return found;
}

/** The scripts under tests/, where a test or what it imports can skip. */
function testFiles(): string[] {
	return packageFiles(ROOT).filter(
		(file) => file.startsWith("tests/") && SCRIPT.has(extensionOf(file)),
	);
}

/** Each file's skips, for the files that have any. */
function counted(): Map<string, number> {
	const counts = new Map<string, number>();
	for (const file of testFiles()) {
		const lines = readFileSync(join(ROOT, file), "utf8").split("\n");
		const count = lines.reduce((sum, line) => sum + skipsIn(line), 0);
		if (count > 0) counts.set(file, count);
	}
	return counts;
}

/** The list's lines that aren't comments or blank. */
function listLines(): string[] {
	const lines = readFileSync(LIST, "utf8").split("\n");
	return lines
		.map((line) => line.trim())
		.filter((line) => !/^(#|$)/.test(line));
}

/** The list as it stands: each file and the count it may still have. */
function listed(): Map<string, number> {
	const pairs = listLines().map((line) => line.split(/\s+/));
	return new Map(pairs.map(([file, count]) => [file ?? "", Number(count)]));
}

/** A file, its count, and the lower count it was held to. */
type Above = [file: string, count: number, limit: number];

/** The files `counts` gives more than `limits` does, a file `limits` lacks at 0. */
function above(
	counts: Map<string, number>,
	limits: Map<string, number>,
): Above[] {
	return [...counts]
		.map(([file, count]): Above => [file, count, limits.get(file) ?? 0])
		.filter(([, count, limit]) => count > limit);
}

describe("the package's tests", () => {
	it("tell a skip from a line that only names one", () => {
		// A matcher that finds nothing passes everything. This is the check
		// that it finds each way of skipping and lets the rest by.
		expect(skipsIn('\tit.skip("holds", () => {'), "a skipped case").toBe(1);
		expect(skipsIn('describe.todo("to come");'), "a group to come").toBe(1);
		expect(skipsIn('\tit.only("holds", () => {'), "a lone case").toBe(1);
		expect(skipsIn('\tit.fails("holds", () => {'), "a case that fails").toBe(1);
		expect(
			skipsIn('\tit.concurrent.skip("holds", () => {'),
			"a skip past another word",
		).toBe(1);
		expect(skipsIn("const run = exempt ? it.skip : it;"), "a skip named").toBe(
			1,
		);
		expect(skipsIn('xit("holds", () => {'), "a runner's x name").toBe(1);
		expect(
			skipsIn('\tit.skipIf(true)("holds", () => {'),
			"a condition written true",
		).toBe(1);
		expect(
			skipsIn('\tit.runIf(false)("holds", () => {'),
			"a condition written false",
		).toBe(1);
		expect(
			skipsIn('\tit.skipIf(process.platform !== "linux")("holds", () => {'),
			"a condition that asks the machine is none",
		).toBe(0);
		expect(
			skipsIn('\tit("skips a test it.skip names", () => {'),
			"a string",
		).toBe(0);
		expect(skipsIn("\t// it.skip is what this was."), "a line comment").toBe(0);
		expect(skipsIn(" * `it.skip(` passed the gate."), "a block comment").toBe(
			0,
		);
		expect(
			skipsIn('\t/* soon */ it.skip("holds", () => {'),
			"a skip past a comment that closed",
		).toBe(1);
		expect(
			skipsIn(' */ it.skip("holds", () => {'),
			"a skip past the end of a comment begun above",
		).toBe(1);
		expect(
			skipsIn('\tconst said = "don\'t"; it.skip("holds", () => {'),
			"a skip past a string that holds a quote",
		).toBe(1);
		expect(
			skipsIn('\tit("holds", { skip: true }, () => {'),
			"a skip among a case's options",
		).toBe(1);
		expect(
			skipsIn('\tit("holds", { todo: true }, () => {'),
			"a case to come, among its options",
		).toBe(1);
		expect(
			skipsIn('\tconst options = "{ skip: true }";'),
			"an option in a string",
		).toBe(0);
		expect(skipsIn("\t\tskip: false,"), "an option turned off").toBe(0);
		expect(skipsIn("\tcontext.skip();"), "a case that skips itself").toBe(0);
		expect(skipsIn("\tedit.skip();"), "another thing's skip").toBe(0);
	});

	it("read every line of the list as a file and a count above 0", () => {
		// A count that won't parse, or a 0, would exempt its file for good or
		// never be flagged as stale.
		const unreadable = listLines().filter(
			(line) => !/^\S+\s+[1-9]\d*$/.test(line),
		);
		expect(
			unreadable,
			`these lines of tests/package/code/skips-waiting.txt aren't a file and a count above 0; write each as "path count", or take it off at 0:\n${unreadable.join("\n")}`,
		).toEqual([]);
	});

	it("skip a test nowhere one wasn't skipped before", WALK, () => {
		const grown = above(counted(), listed()).map(
			([file, count, limit]) => `${file}: ${count}, listed ${limit}`,
		);
		expect(
			grown,
			`these files skip a test more often than tests/package/code/skips-waiting.txt allows: make the test pass, or take it out with the code it tested, rather than skipping it:\n${grown.join("\n")}`,
		).toEqual([]);
	});

	it("keep the list of skips no longer than what's left", WALK, () => {
		const stale = above(listed(), counted()).map(
			([file, count, left]) => `${file} ${left} (listed ${count})`,
		);
		expect(
			stale,
			`these files skip a test less often than tests/package/code/skips-waiting.txt allows; lower each to the count given, or remove it at 0, since the list only shrinks:\n${stale.join("\n")}`,
		).toEqual([]);
	});
});
