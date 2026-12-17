/**
 * What a landing is held against by the files it moved: the harness's
 * code, the system, or both where the files could not be read whole.
 */

import { describe, expect, it } from "vitest";
import {
	codeGround,
	groundsOf,
	isCodeGround,
	movesKept,
	movesOf,
	movesSaid,
} from "../../../../lib/mesh/looks/grounds.ts";

const WIDGETS = "github.com/acme/widgets";

describe("what a change moved", () => {
	it("is the harness's code alone, none of it, or both, by where its files lie", () => {
		expect(
			[
				movesOf(["harness/lib/a.ts", "harness/tests/a.test.ts"], 2),
				movesOf(["modules/a.nix", "harnessed/b.ts"], 2),
				movesOf(["harness/lib/a.ts", "modules/a.nix"], 2),
			],
			"each of the three kinds, by its files' folders",
		).toEqual(["code", "system", "both"]);
	});

	it("is both where the files listed are not the whole of what changed", () => {
		expect(
			[
				movesOf(["harness/lib/a.ts"], 101),
				movesOf(["harness/lib/a.ts"], undefined),
				movesOf([], 0),
			],
			"a list cut short, one with no count, and one of no files",
		).toEqual(["both", "both", "both"]);
	});

	it("is read from a host's answer of one pull request, and both where it lists no files", () => {
		const listed = (paths: readonly string[]) => ({
			changedFiles: paths.length,
			files: { nodes: paths.map((path) => ({ path })) },
		});

		expect(
			[
				movesSaid(listed(["harness/lib/a.ts"])),
				movesSaid(listed(["flake.nix"])),
				movesSaid({ changedFiles: 1, files: { nodes: [{ path: 7 }] } }),
				movesSaid({ state: "MERGED" }),
			],
			"an answer's files, and answers that list none whole",
		).toEqual(["code", "system", "both", "both"]);
	});

	it("is kept as one of the three, and as nothing where a file keeps anything else", () => {
		expect(
			["code", "system", "both", "harness", true, undefined].map(movesKept),
			"what a kept standing's word of it is read as",
		).toEqual(["code", "system", "both", undefined, undefined, undefined]);
	});
});

describe("the grounds a landing is held against", () => {
	it("is the code's ground for the harness alone, the repository's for none of it, and both for both", () => {
		expect(
			[
				groundsOf(WIDGETS, "code"),
				groundsOf(WIDGETS, "system"),
				groundsOf(WIDGETS, "both"),
			],
			"the grounds of each kind of landing",
		).toEqual([
			[codeGround(WIDGETS)],
			[WIDGETS],
			[WIDGETS, codeGround(WIDGETS)],
		]);
	});

	it("is the repository's own for a standing kept before files were asked of", () => {
		expect(
			groundsOf(WIDGETS, undefined),
			"the grounds of a landing that says nothing of what it moved",
		).toEqual([WIDGETS]);
	});

	it("names a code's ground apart from every repository's", () => {
		expect(
			[isCodeGround(codeGround(WIDGETS)), isCodeGround(WIDGETS)],
			"whether each is a code's ground",
		).toEqual([true, false]);
	});
});
