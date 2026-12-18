/**
 * A hand, the process a carry leaving a cloud room starts for each
 * of its trees (lib/internal/carry/tree-hand.ts), loads the packing
 * of one tree and not the program.
 *
 * A carry starts twenty at once from a session's own node, which
 * compiles every file a hand loads at every start: through the
 * program a hand loaded 625 of the package's files and took 1.13 s
 * to start, and twenty took 1.6 s, most of what a twenty-tree
 * session took to leave (18 December 2026, node 22). Loading its
 * packing alone it takes 0.31 s, and twenty 0.49 s. An import added to a file a hand
 * reaches puts that back with every test still passing, so what it
 * reaches is held here: by name for the three that brought the
 * most, and by count for the rest. This file is read by its path,
 * which `vitest --changed` chooses for no edit, so it lies with the
 * rules that run on every check.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { expect, it } from "vitest";
import { ROOT, reachedFirst } from "./loaded-first.ts";

const SHIM = join(ROOT, "scripts", "pi-carry.ts");
const HAND = join(ROOT, "lib", "internal", "carry", "tree-hand.ts");

/**
 * The most files of the package a hand loads. It loaded 150 when
 * this was written, 46 of them the fence's own, which the git a hand
 * runs reads one word of (lib/internal/sandbox/tree-git.ts). Raise it
 * only against what a start costs: about 2 ms a file, twenty times a
 * carry.
 */
const FILES_MOST = 160;

it("pi-carry loads a hand's packing alone, and never the program behind it", () => {
	const shim = readFileSync(SHIM, "utf8");
	const asked = shim.indexOf('\nif (process.argv[2] === "packs-tree") {\n');
	const ends = shim.indexOf("\n}\n", asked);
	const hand = shim.slice(asked, ends);
	const program = shim.indexOf('await import("./pi-carry-run.ts")');

	expect(asked, "the form is asked for by its word").toBeGreaterThan(-1);
	expect(hand).toContain('await import("../lib/internal/carry/tree-hand.ts")');
	expect(hand).toContain("packsTreeAsked(process.argv.slice(2))");
	// Whatever the packing answers, the program is not loaded after it.
	expect(hand.trimEnd()).toMatch(/process\.exit\(1\);$/);
	expect(program, "the program loads only past a hand's end").toBeGreaterThan(
		ends,
	);
});

it("a hand loads neither the carry that starts it, the sandbox nor the work tool's records", () => {
	const reached = reachedFirst(HAND);

	expect(reached).not.toContain("lib/internal/carry/carry-away.ts");
	expect(reached).not.toContain("lib/internal/sandbox/sandbox.ts");
	expect(reached).not.toContain("lib/internal/work-records.ts");
	expect(reached).toContain("lib/internal/carry/tree-away.ts");
});

it("a hand loads no more of the package than it did", () => {
	expect(reachedFirst(HAND).length).toBeLessThanOrEqual(FILES_MOST);
});
