/**
 * What a merge says is known wrong with what it lands: one bounded
 * line, or the one word that says nothing is.
 */

import { describe, expect, it } from "vitest";
import {
	NONE_WRONG,
	saysNoneWrong,
	WRONG_CHARS,
	wrongSaid,
} from "../../../../lib/internal/session/landing-wrong.ts";

describe("what a merge says is known wrong", () => {
	it("is kept as one line", () => {
		expect(
			wrongSaid("No machine ran it;\n  a killed daemon loses its count."),
		).toBe("No machine ran it; a killed daemon loses its count");
	});

	it.each([["none"], ["None."], ["  NONE  "]])(
		"reads %j as the one word that says nothing is",
		(said) => {
			expect({ said, none: saysNoneWrong(said) }).toEqual({ said, none: true });
			expect(wrongSaid(said)).toBe(NONE_WRONG);
		},
	);

	it.each([
		["none of the cases ran on a real node"],
		["nothing"],
		[""],
		[undefined],
	])("reads %j as no such word", (said) => {
		expect({ said, none: saysNoneWrong(said) }).toEqual({ said, none: false });
	});

	it.each([[undefined], [""], ["  \n"], [7]])(
		"is nothing where %j is given",
		(said) => {
			expect(wrongSaid(said)).toBeUndefined();
		},
	);

	it("is cut at its bound, on the mark of a cut", () => {
		const long = "no node ran it and ".repeat(60);

		const kept = wrongSaid(long) ?? "";

		// A cut that falls on a space gives the space up.
		expect([WRONG_CHARS - 1, WRONG_CHARS]).toContain(kept.length);
		expect(kept).toMatch(/\u2026$/u);
		expect(long.replace(/\s+/g, " ")).toContain(kept.slice(0, -1));
	});

	// The line goes to a repository's whole network, as anything a
	// session says to its peers does.
	it("holds no credential", () => {
		const github = `ghp_${"a1B2".repeat(9)}`;

		const kept = wrongSaid(`the probe ran with ${github} alone`);

		expect(kept).toContain("the probe ran with");
		expect(kept).not.toContain(github);
	});
});
