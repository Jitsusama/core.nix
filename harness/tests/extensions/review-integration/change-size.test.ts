/**
 * Saying how big a change is.
 *
 * `additions`, `deletions` and `changedFiles` sat on the contract with no
 * reader at all. Elsewhere reads the API rather than the CLI largely to get
 * them, so they were fetched for every change and dropped on the floor, and
 * the first thing anybody wants to know about a change they have not read was
 * the one thing the line would not say.
 */

import { describe, expect, it } from "vitest";
import { proposalLine } from "../../../extensions/review-integration/render.ts";
import {
	outweighs,
	parseUnifiedDiff,
	type Size,
	sizeOf,
	sizeSaid,
} from "../../../lib/core/review/diff.ts";
import type { Change } from "../../../lib/core/review/index.ts";

function change(size: Partial<Change>): Change {
	return {
		ref: {
			label: "owner/repo#1",
			id: "1",
			provider: "github",
			repo: { key: "github:owner/repo" },
		},
		title: "Something",
		state: "open",
		author: { id: "someone" },
		head: "topic",
		base: "main",
		draft: false,
		...size,
	} as Change;
}

describe("stating the size of a change", () => {
	it("says files and lines when the provider reported them", async () => {
		const line = proposalLine(
			change({ changedFiles: 12, additions: 340, deletions: 21 }),
		);

		expect(line).toContain("12 files");
		expect(line).toContain("+340 -21");
	});

	it("says nothing at all when the provider reported nothing", async () => {
		// Absent means unreported, which is not the same as zero, and a
		// confident `0 files` about an unread change is worse than silence.
		const line = proposalLine(change({}));

		expect(line).not.toMatch(/files/);
		expect(line).not.toMatch(/\+0/);
	});

	it("reports the half it was given", async () => {
		const onlyFiles = proposalLine(change({ changedFiles: 3 }));
		expect(onlyFiles).toContain("3 files");
		expect(onlyFiles).not.toMatch(/\+/);

		const onlyLines = proposalLine(change({ additions: 5, deletions: 6 }));
		expect(onlyLines).toContain("+5 -6");
		expect(onlyLines).not.toMatch(/files/);
	});

	it("counts one file as a file", async () => {
		expect(proposalLine(change({ changedFiles: 1 }))).toContain("1 file");
		expect(proposalLine(change({ changedFiles: 1 }))).not.toContain("1 files");
	});

	it("keeps saying everything it said before", async () => {
		// The size rides alongside the rest of the line rather than replacing
		// any of it.
		const line = proposalLine(change({ changedFiles: 2 }));

		expect(line).toContain("owner/repo#1");
		expect(line).toContain("Something");
		expect(line).toContain("open");
		expect(line).toContain("topic");
		expect(line).toContain("main");
	});
});

/** A unified diff that adds `lines` to the file at `path`. */
function adding(path: string, lines: readonly string[]): string {
	return [
		`diff --git a/${path} b/${path}`,
		`--- a/${path}`,
		`+++ b/${path}`,
		`@@ -0,0 +1,${lines.length} @@`,
		...lines.map((line) => `+${line}`),
	].join("\n");
}

/** A change of nothing, for a row to say what it counts. */
const NOTHING: Size = {
	program: 0,
	tests: 0,
	comments: 0,
	documents: 0,
	removed: 0,
	files: 1,
	zones: [],
};

describe("counting a change by what its lines are", () => {
	it.each([
		["a program's lines", "lib/a.ts", ["const a = 1;"], { program: 1 }],
		["a test's, by its folder", "tests/lib/a.ts", ["it();"], { tests: 1 }],
		["a test's, by its name", "src/a_test.rs", ["fn t() {}"], { tests: 1 }],
		["a test's, by its last name", "src/a.spec.js", ["it();"], { tests: 1 }],
		["a test's, by pytest's name", "src/test_a.py", ["pass"], { tests: 1 }],
		["a program named for a spec", "lib/a-spec.ts", ["a();"], { program: 1 }],
		[
			"a document's",
			"docs/design.md",
			["# Title", "* a point"],
			{ documents: 2 },
		],
		[
			"a document's among tests",
			"tests/README.md",
			["Words."],
			{ documents: 1 },
		],
		[
			"a path git wrote a tab after",
			"docs/a b.md\t",
			["Words."],
			{ documents: 1 },
		],
		[
			"a comment in a program",
			"lib/a.ts",
			["// why", "/** what */", " * more", " */", "const a = 1;"],
			{ comments: 4, program: 1 },
		],
		["a comment in a test", "tests/a.test.ts", ["\t// why"], { comments: 1 }],
		[
			"a hash comment where the language has one, its first line apart",
			"scripts/run.sh",
			["#!/bin/sh", "# why", "echo"],
			{ comments: 1, program: 2 },
		],
		["a hash line where it has none", "lib/a.ts", ["#n = 1;"], { program: 1 }],
		["no blank line", "lib/a.ts", ["", "  "], {}],
	])("counts %s", (_what, path, lines, counted) => {
		const zone = path.split("/").slice(0, -1).slice(0, 2).join("/");

		expect(sizeOf(parseUnifiedDiff(adding(path, lines)))).toEqual({
			...NOTHING,
			zones: [zone],
			...counted,
		});
	});

	it("counts what is removed, each file once, and the folders two deep", () => {
		const diff = parseUnifiedDiff(
			[
				adding("harness/lib/mesh/a.ts", ["const a = 1;"]),
				adding("harness/lib/b.ts", ["const b = 1;"]),
				// As a push's commits show a file they each touch.
				adding("harness/lib/b.ts", ["const c = 1;"]),
				adding("README.md", ["Words."]),
				"diff --git a/modules/x.nix b/modules/x.nix",
				"--- a/modules/x.nix",
				"+++ b/modules/x.nix",
				"@@ -1,3 +1 @@",
				"-old",
				"-",
				"-older",
				"+new",
			].join("\n"),
		);

		expect(sizeOf(diff)).toEqual({
			program: 4,
			tests: 0,
			comments: 0,
			documents: 1,
			removed: 2,
			files: 4,
			zones: ["(top)", "harness/lib", "modules"],
		});
	});

	it.each([
		[
			"each kind, and how the rest stands to the program",
			{ program: 85, tests: 589, comments: 31, documents: 12, removed: 47 },
			["harness/lib", "harness/tests", "modules/portal"],
			"85 program, 589 test, 31 comment and 12 document lines added, 47 removed, in 9 files of 3 zones (harness/lib, harness/tests, modules/portal); 7.4 lines of test, comment and document to each of program",
		],
		[
			"a change of no program as that",
			{ documents: 4 },
			["docs"],
			"0 program, 0 test, 0 comment and 4 document lines added, 0 removed, in 9 files of 1 zone (docs); no line of program",
		],
		[
			"a change of program alone with nothing after it",
			{ program: 7 },
			["a", "b", "c", "d", "e"],
			"7 program, 0 test, 0 comment and 0 document lines added, 0 removed, in 9 files of 5 zones (a, b, c and 2 more)",
		],
		["a change of no file as that", { files: 0 }, [], "no file changed"],
	])("says %s", (_what, counted, zones, said) => {
		expect(sizeSaid({ ...NOTHING, files: 9, ...counted, zones })).toBe(said);
	});

	it.each([
		["five times its program, a hundred lines or more", 20, 100, true],
		["a change Joel named: 85 of program under 632", 85, 632, true],
		["just under five times", 72, 357, false],
		["five times a fix too small to matter", 3, 40, false],
		["nine times its program, a line under a hundred", 11, 99, false],
		["past its budget, whatever its program", 400, 801, true],
		["at its budget, under five times", 400, 800, false],
		["no program and past its budget", 0, 801, true],
		["no program and within it", 0, 800, false],
	])("reads %s as outweighing or not", (_what, program, tests, heavy) => {
		expect(
			outweighs({ ...NOTHING, program, tests }),
			`${tests} lines of test to ${program} of program`,
		).toBe(heavy);
	});

	it("weighs comments and documents with the tests", () => {
		expect(
			outweighs({ ...NOTHING, program: 20, comments: 60, documents: 40 }),
			"60 of comment and 40 of document to 20 of program",
		).toBe(true);
	});

	it("says one file as a file", () => {
		expect(sizeSaid({ ...NOTHING, program: 1, zones: ["lib"] })).toContain(
			"in 1 file of 1 zone (lib)",
		);
	});
});
