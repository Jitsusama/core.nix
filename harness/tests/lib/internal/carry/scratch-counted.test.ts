/**
 * What a scratch holds in all, as one sum
 * (lib/internal/carry/scratch-counted.ts): the sum a carry's done
 * file says and its arrival counts a folder against, and what an
 * arrival's record keeps of the count.
 */

import { describe, expect, it } from "vitest";
import {
	countedIn,
	wholeIn,
	wholeOf,
} from "../../../../lib/internal/carry/scratch-counted.ts";

describe("the sum a scratch is counted by", () => {
	it("is the same in whatever order its files come", () => {
		const one = wholeOf([
			["a.md", 3],
			["labs/b.bin", 9],
		]);
		const other = wholeOf([
			["labs/b.bin", 9],
			["a.md", 3],
		]);

		expect(one).toEqual(other);
		expect(one).toMatchObject({ files: 2, bytes: 12 });
		expect(one.sha256).toMatch(/^[0-9a-f]{64}$/);
	});

	it("is another where a file is another size, or lies elsewhere", () => {
		const sum = (path: string, size: number) => wholeOf([[path, size]]).sha256;

		expect(sum("a.md", 3)).not.toBe(sum("a.md", 4));
		expect(sum("a.md", 3)).not.toBe(sum("b.md", 3));
	});

	it("tells a path that ends in digits from a longer size", () => {
		expect(wholeOf([["a1", 2]]).sha256).not.toBe(wholeOf([["a", 12]]).sha256);
	});
});

describe("what a record says an arrival counted", () => {
	const whole = wholeOf([["a.md", 3]]);

	it("is read back as it was kept, beside whatever else is said", () => {
		expect(wholeIn({ ...whole, more: true })).toEqual(whole);
		expect(countedIn({ laid: true, counted: whole })).toEqual({
			counted: whole,
		});
	});

	it("is none where no count is said, or one that is none", () => {
		const others = [
			undefined,
			"counted",
			{ laid: true },
			{ counted: { ...whole, files: -1 } },
			{ counted: { ...whole, bytes: 1.5 } },
			{ counted: { ...whole, sha256: whole.sha256.toUpperCase() } },
			{ counted: { files: 1, bytes: 3 } },
		];

		expect(others.map(countedIn)).toEqual(others.map(() => ({})));
	});
});
