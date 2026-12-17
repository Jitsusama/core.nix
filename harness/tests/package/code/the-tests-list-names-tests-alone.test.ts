/**
 * `scripts/both-moved-by-tests.txt` names files among the tests, and
 * nothing else.
 *
 * A merged run passes a path main and a head both moved, where that
 * list names it, on the word of the unit and process tests that reach
 * it (hgate-run.sh). Those tests speak for a helper or a test, and
 * for no file of the source: the hosts' tests and the browser's reach
 * the source too, and a merged run runs neither. The run itself reads
 * any line that stays inside the package, so a line such as
 * `lib/**` would hand the source to tests that judge half of it, and
 * nothing in the run would say so. This holds each line to its shape
 * instead: it opens with `tests/`, written out, so that as git reads
 * a glob it can name no path beside that folder; it names nothing
 * under `tests/package`, where a file is a rule and the rules' list
 * gives up each one singly; and it ends as a file a test can import
 * ends, which leaves out a page, a recording and a list, each read by
 * its path alone and so reached by no test vitest can find.
 *
 * A list with no line passes: the first red of main traced to a head
 * let by on a `by-tests ` line is answered by emptying it.
 *
 * What this doesn't hold, each a reader's to weigh. A glob that
 * crosses folders (`tests/**`) covers `tests/package` by its words,
 * and the run leaves that folder out whatever a line names. A file
 * with such an ending that no test imports is passed by this and
 * judged by no test. And the list is main's copy while this rule is
 * the head's until it lands, so a change to both is read by whoever
 * reads the change: the gate's desk turns back a head that moves the
 * list without its keeper's yes.
 *
 * `--changed` doesn't run this for a change to the list alone, which
 * no file imports. It is caught where the whole of tests/package
 * runs, as every gate and every merged run runs it.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

const LIST = join(
	import.meta.dirname,
	"..",
	"..",
	"..",
	"scripts",
	"both-moved-by-tests.txt",
);

/** The endings of a file a test loads by an import. */
const IMPORTED = [".ts", ".mts", ".mjs"];

/** The lines of `text` that name a path, read as the run reads them. */
const named = (text: string): string[] =>
	text
		.split("\n")
		.map((line) => line.trim())
		.filter((line) => line !== "" && !line.startsWith("#"));

/** Why `line` may not stand in the list, or nothing where it may. */
function fault(line: string): string | undefined {
	if (/^[/:!^]/.test(line) || `/${line}/`.includes("/../")) {
		return "could name a path outside the package, which leaves the whole list unread";
	}
	if (/\s/.test(line)) {
		return "holds a space, which no path among the tests does";
	}
	if (!line.startsWith("tests/")) {
		return "doesn't open with tests/, so it could name a file of the source";
	}
	if (line === "tests/package" || line.startsWith("tests/package/")) {
		return "names a rule under tests/package, which the rules' list gives up singly";
	}
	if (!IMPORTED.some((ending) => line.endsWith(ending))) {
		return `ends as no file a test imports does (${IMPORTED.join(", ")})`;
	}
	return undefined;
}

/** Each line of `lines` that may not stand, with why. */
const faults = (lines: string[]): string[] =>
	lines.flatMap((line) => {
		const why = fault(line);
		return why === undefined ? [] : [`${line}: ${why}`];
	});

describe("the list of paths the tests speak for where both moved one", () => {
	it("names with every line a file among the tests that a test can import", () => {
		expect(faults(named(readFileSync(LIST, "utf8")))).toEqual([]);
	});

	it("passes a list of comments alone, as one emptied after a red of main is", () => {
		expect(faults(named("# Emptied.\n\n  # And why.\n"))).toEqual([]);
	});

	it.each([
		"tests/**/*.ts",
		"tests/support/until.ts",
		"tests/**/*.mts",
		"tests/scripts/stand-in.mjs",
		"  tests/support/*.ts  ",
	])("lets %s stand", (line) => {
		expect(faults(named(`${line}\n`))).toEqual([]);
	});

	it.each([
		["lib/**/*.ts", "doesn't open with tests/"],
		["**/*.ts", "doesn't open with tests/"],
		["tests*/**/*.ts", "doesn't open with tests/"],
		["tests-beside/a.ts", "doesn't open with tests/"],
		["scripts/host-reach.ts", "doesn't open with tests/"],
		["tests/package/code/a.test.ts", "names a rule under tests/package"],
		["tests/package/**/*.ts", "names a rule under tests/package"],
		["tests/package", "names a rule under tests/package"],
		["tests/**", "ends as no file a test imports does"],
		["tests/pages/*.html", "ends as no file a test imports does"],
		["tests/records/*.jsonl", "ends as no file a test imports does"],
		["tests/package/code/a.txt", "names a rule under tests/package"],
		["tests/a b.ts", "holds a space"],
		["/tests/a.test.ts", "could name a path outside the package"],
		["tests/../lib/**/*.ts", "could name a path outside the package"],
		[":(glob)tests/**/*.ts", "could name a path outside the package"],
		["!tests/support/*.ts", "could name a path outside the package"],
	])("faults %s", (line, why) => {
		const said = faults(named(`tests/**/*.ts\n${line}\n`));

		expect(said).toHaveLength(1);
		expect(said[0]).toContain(`${line}: `);
		expect(said[0]).toContain(why);
	});
});
