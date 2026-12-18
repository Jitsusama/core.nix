/**
 * The hand that answers `pi-carry begins`
 * (lib/internal/carry/begins-hand.ts) loads seven of the package's
 * files, and pi-carry asks it before its program loads.
 *
 * A room's launcher asks `begins` before every start of a session by
 * its id, a wake of a parked session among them, and waits for the
 * answer before pi starts. Through the program that answer took 0.53
 * to 0.69 s on a room of 48 cores at a load of 59, a fifth of a wake
 * (18 December 2026). The files the hand reaches are named here one by
 * one, since an import added to any of them puts that time back with
 * every test still passing. This file is read by its path, which
 * `vitest --changed` chooses for no edit, so it lies with the rules
 * that run on every check.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { expect, it } from "vitest";
import { ROOT, reachedFirst } from "./loaded-first.ts";

it("the hand that answers begins loads its reading, where pi keeps a record and two exit codes", () => {
	const hand = join(ROOT, "lib", "internal", "carry", "begins-hand.ts");

	expect(reachedFirst(hand)).toEqual([
		"lib/internal/carry/begins.ts",
		"lib/internal/carry/help.ts",
		"lib/internal/machine/realm.ts",
		"lib/internal/paths.ts",
		"lib/internal/quest/reopening/session-folder.ts",
		"lib/internal/record.ts",
	]);
});

it("pi-carry asks the hand of a begins before it loads its program", () => {
	const shim = readFileSync(join(ROOT, "scripts", "pi-carry.ts"), "utf8");
	const begins = shim.indexOf(
		[
			'if (process.argv[2] === "begins") {',
			'\tconst hand = await import("../lib/internal/carry/begins-hand.ts");',
			"\thand.beginsAskedAlone(process.argv.slice(3));",
			"}",
		].join("\n"),
	);

	expect(begins, "the hand is asked, of the words after the form").not.toBe(-1);
	expect(shim.indexOf('await import("./pi-carry-run.ts")')).toBeGreaterThan(
		begins,
	);
});
