/**
 * What a reading of a reloaded host's folder mirrors is said as:
 * reload-frees, which makes the readings, runs only in test:host, so
 * which of them found a mirror kept and which judged nothing is held
 * here.
 */

import { describe, expect, it } from "vitest";
import { mirrorReadOf } from "./mirror-read.ts";

describe("a reading of a reloaded host's mirror clocks", () => {
	it.each([
		{ afterMs: 4_200, after: "4.2 s" },
		{ afterMs: 90_000, after: "90.0 s" },
	])(
		"finds a mirror kept where a second clock runs, read $after on",
		({ afterMs, after }) => {
			expect(mirrorReadOf({ clocks: 2, afterMs })).toBe(
				`2 mirror clock(s) ${after} after its reload landed, a replaced copy's among them`,
			);
		},
	);

	it.each([0, 1])(
		"says only when it read %i clock(s), inside a kept one's minute",
		(clocks) => {
			expect(mirrorReadOf({ clocks, afterMs: 59_900 })).toBe(
				`${clocks} mirror clock(s) 59.9 s after its reload landed`,
			);
		},
	);

	it("says it judged nothing of mirrors once a kept one's minute has passed", () => {
		expect(mirrorReadOf({ clocks: 1, afterMs: 60_000 })).toBe(
			"1 mirror clock(s) 60.0 s after its reload landed, past the minute a kept one shows for, so of mirrors it judged nothing",
		);
	});
});
