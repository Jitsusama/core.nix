/**
 * What the sweeper's pass over the trees a carry brought is asked by.
 * What the pass does is told in `tests/core/work/carried-swept.test.ts`.
 */

import { describe, expect, it } from "vitest";
import { carriedTreesAsked } from "../../scripts/pi-sweep-carried-trees.ts";

describe("the sweeper's pass over the trees a carry brought", () => {
	it("is asked for alone, to take or only to list, and not by a plain sweep", () => {
		expect(carriedTreesAsked(["--carried-trees"])).toEqual({
			listOnly: false,
		});
		expect(carriedTreesAsked(["--carried-trees=list"])).toEqual({
			listOnly: true,
		});
		expect(
			carriedTreesAsked(["--carried-trees=lst"]),
			"a mistyped ask to list lists, and takes nothing",
		).toEqual({ listOnly: true });
		expect(carriedTreesAsked([])).toBeUndefined();
		expect(carriedTreesAsked(["--hypha-trees"])).toBeUndefined();
	});
});
