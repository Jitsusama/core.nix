/**
 * The records a pass is about to move are kept whole first: each
 * folder copied under its old id with every file read back, a copy
 * that differs said, and a copy already there never written over.
 */

import {
	cpSync,
	mkdirSync,
	mkdtempSync,
	readFileSync,
	readlinkSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it } from "vitest";
import { keepWhole } from "../../../../../lib/internal/quest/re-id/kept.ts";
import type { Move } from "../../../../../lib/internal/quest/re-id/plan.ts";

const ONE = "QEST-20260604-AAA111";
const TWO = "QEST-20260605-BBB222";

let base: string;
let into: string;

beforeEach(() => {
	base = mkdtempSync(join(tmpdir(), "re-id-kept-"));
	into = join(base, "kept", "first");
});

afterEach(() => {
	rmSync(base, { recursive: true, force: true });
});

/** Lay a record under the base with a document, a hidden file and a link. */
function lay(id: string): Move {
	const dir = join(base, "quests", id);
	mkdirSync(join(dir, "plans"), { recursive: true });
	writeFileSync(join(dir, "README.md"), `# ${id}\n`);
	writeFileSync(join(dir, "plans", "plan.md"), "The plan.\n");
	writeFileSync(join(dir, ".quest.lock"), "");
	symlinkSync("README.md", join(dir, "latest"));
	return { from: id, to: id.replace("QEST", "HYPH"), dir };
}

it("keeps each record whole under its old id and says how much it kept", () => {
	const moves = [lay(ONE), lay(TWO)];

	expect(keepWhole(moves, into)).toEqual({ at: into, records: 2, files: 8 });
	expect(readFileSync(join(into, ONE, "plans", "plan.md"), "utf8")).toBe(
		"The plan.\n",
	);
	expect(readFileSync(join(into, TWO, "README.md"), "utf8")).toBe(`# ${TWO}\n`);
	expect(readlinkSync(join(into, ONE, "latest"))).toBe("README.md");
});

it("says the record whose copy lacks a file", () => {
	const moves = [lay(ONE), lay(TWO)];

	const kept = keepWhole(moves, into, (from, to) => {
		cpSync(from, to, { recursive: true, verbatimSymlinks: true });
		if (from.endsWith(TWO)) rmSync(join(to, "plans", "plan.md"));
	});

	expect(kept).toEqual({ differs: TWO });
});

it("says the file whose copy reads other than the record's", () => {
	const moves = [lay(ONE)];

	const kept = keepWhole(moves, into, (from, to) => {
		cpSync(from, to, { recursive: true, verbatimSymlinks: true });
		writeFileSync(join(to, "plans", "plan.md"), "Another plan.\n");
	});

	expect(kept).toEqual({ differs: join(ONE, "plans", "plan.md") });
});

it("never writes over a copy another pass kept there", () => {
	const moves = [lay(ONE)];
	mkdirSync(join(into, ONE), { recursive: true });
	writeFileSync(join(into, ONE, "README.md"), "An earlier copy.\n");

	expect(() => keepWhole(moves, into)).toThrow();
	expect(readFileSync(join(into, ONE, "README.md"), "utf8")).toBe(
		"An earlier copy.\n",
	);
});
