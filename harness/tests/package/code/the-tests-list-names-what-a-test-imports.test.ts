/**
 * `scripts/both-moved-by-tests.txt` names files a test loads by an
 * import, among the tests and in the source, and nothing else.
 *
 * A merged run passes a path main and a head both moved, where that
 * list names it, on the word of the unit and process tests that reach
 * it (hgate-run.sh). The run itself reads any line that stays inside
 * the package, so a line such as `**` would hand to those tests a
 * file none of them can load, and nothing in the run would say so.
 * This holds each line to its shape instead. It opens with a folder
 * written out, so that as git reads a glob it can name no path beside
 * that folder: `tests/`, or one of the source's two, `extensions/`
 * and `lib/`. Under `tests/` it names nothing under `tests/package`,
 * where a file is a rule and the rules' list gives up each one
 * singly, and it ends as a file a test can import ends, which leaves
 * out a page, a recording and a list, each read by its path alone and
 * so reached by no test vitest can find. Under the source it ends
 * `.ts` alone: the source's other modules are run by their paths, a
 * supervisor a process starts or a page a browser is handed, and no
 * import leads a test to those.
 *
 * The source stands in the list by a ruling the list's own header
 * tells, with what it gives up: a host's test or the browser's that
 * reaches a file without importing it, which a merged run runs
 * neither of. The package's scripts stay out, most being run by
 * their paths and some being the gate's own judges.
 *
 * A list with no line passes: the first red of main traced to a head
 * let by on a `by-tests ` line is answered by emptying it, or by
 * taking the source's lines out where the path was the source's.
 *
 * What this doesn't hold, each a reader's to weigh. A glob that
 * crosses folders (`tests/**`) covers `tests/package` by its words,
 * and the run leaves that folder out whatever a line names. A file
 * with such an ending that no test imports is passed by this and
 * judged by no test: in the source, another rule names each one that
 * holds code (a-test-reaches-every-source-file-with-code.test.ts).
 * And the list is main's copy while this rule is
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

/** The endings of a file among the tests that a test loads by an import. */
const IMPORTED = [".ts", ".mts", ".mjs"];

/** The folders of the source a line may open with, each written out. */
const SOURCE = ["extensions/", "lib/"];

/** The lines of `text` that name a path, read as the run reads them. */
const named = (text: string): string[] =>
	text
		.split("\n")
		.map((line) => line.trim())
		.filter((line) => line !== "" && !line.startsWith("#"));

/** Why `line`, which opens with `tests/`, may not stand, or nothing where it may. */
function testsFault(line: string): string | undefined {
	if (line === "tests/package" || line.startsWith("tests/package/")) {
		return "names a rule under tests/package, which the rules' list gives up singly";
	}
	if (!IMPORTED.some((ending) => line.endsWith(ending))) {
		return `ends as no file a test imports does (${IMPORTED.join(", ")})`;
	}
	return undefined;
}

/** Why `line` may not stand in the list, or nothing where it may. */
function fault(line: string): string | undefined {
	if (/^[/:!^]/.test(line) || `/${line}/`.includes("/../")) {
		return "could name a path outside the package, which leaves the whole list unread";
	}
	if (/\s/.test(line)) {
		return "holds a space, which no path a test imports does";
	}
	if (line.startsWith("tests/")) {
		return testsFault(line);
	}
	if (!SOURCE.some((folder) => line.startsWith(folder))) {
		return "opens with neither tests/ nor a folder of the source (extensions/, lib/), so it could name a file no test imports";
	}
	if (!line.endsWith(".ts")) {
		return "ends as no file of the source a test imports does (.ts)";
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
	it("names with every line a file that a test can import", () => {
		expect(faults(named(readFileSync(LIST, "utf8")))).toEqual([]);
	});

	it("names the source's two folders, which a ruling gave to the tests that import them", () => {
		const lines = named(readFileSync(LIST, "utf8"));

		expect(lines).toContain("extensions/**/*.ts");
		expect(lines).toContain("lib/**/*.ts");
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
		"lib/**/*.ts",
		"extensions/**/*.ts",
		"lib/internal/carry/twin.ts",
	])("lets %s stand", (line) => {
		expect(faults(named(`${line}\n`))).toEqual([]);
	});

	const elsewhere = "opens with neither tests/ nor a folder of the source";
	const unimported = "ends as no file of the source a test imports does";

	it.each([
		["**/*.ts", elsewhere],
		["tests*/**/*.ts", elsewhere],
		["tests-beside/a.ts", elsewhere],
		["lib*/**/*.ts", elsewhere],
		["library/a.ts", elsewhere],
		["scripts/host-reach.ts", elsewhere],
		["scripts/**/*.ts", elsewhere],
		["lib/**", unimported],
		["lib/**/*.mjs", unimported],
		["lib/**/*.page.js", unimported],
		["extensions/**/*.sql", unimported],
		["tests/package/code/a.test.ts", "names a rule under tests/package"],
		["tests/package/**/*.ts", "names a rule under tests/package"],
		["tests/package", "names a rule under tests/package"],
		["tests/**", "ends as no file a test imports does"],
		["tests/pages/*.html", "ends as no file a test imports does"],
		["tests/records/*.jsonl", "ends as no file a test imports does"],
		["tests/package/code/a.txt", "names a rule under tests/package"],
		["tests/a b.ts", "holds a space"],
		["lib/a b.ts", "holds a space"],
		["/tests/a.test.ts", "could name a path outside the package"],
		["tests/../lib/**/*.ts", "could name a path outside the package"],
		["lib/../scripts/*.ts", "could name a path outside the package"],
		[":(glob)tests/**/*.ts", "could name a path outside the package"],
		["!tests/support/*.ts", "could name a path outside the package"],
	])("faults %s", (line, why) => {
		const said = faults(named(`tests/**/*.ts\n${line}\n`));

		expect(said).toHaveLength(1);
		expect(said[0]).toContain(`${line}: `);
		expect(said[0]).toContain(why);
	});
});
