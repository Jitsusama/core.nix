/**
 * The list a sweep's pass keeps of what it would take: read back as it
 * was kept, none where it won't read, and a tree due only a day or
 * more after it was first listed.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	keepListed,
	LISTED_FIRST_MS,
	listedADay,
	listedBefore,
} from "../../../lib/core/work/listed-first.ts";

let root = "";

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "listed-first-"));
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

describe("the list of what a pass would take", () => {
	it("reads back as it was kept", () => {
		const file = join(root, "listed.json");

		expect(keepListed(file, new Map([["/trees/one", 5]]))).toBeUndefined();

		expect([...listedBefore(file)]).toEqual([["/trees/one", 5]]);
	});

	it.each([
		["isn't there", undefined],
		["won't parse", '{"/trees/one":'],
		["is no list", "7"],
	])(
		"lists nothing where it %s, so each tree waits its day again",
		(_what, text) => {
			const file = join(root, "listed.json");
			if (text !== undefined) writeFileSync(file, text);

			expect([...listedBefore(file)]).toEqual([]);
		},
	);

	it("passes over an entry whose time is no number", () => {
		const file = join(root, "listed.json");
		writeFileSync(file, '{"/trees/one":"yesterday","/trees/two":9}');

		expect([...listedBefore(file)]).toEqual([["/trees/two", 9]]);
	});

	it("says why where it can't be written", () => {
		const file = join(root, "a-folder");
		mkdirSync(file);

		expect(keepListed(file, new Map())).toEqual(expect.any(String));
	});

	it("has a tree due a day after its first listing, and not before, nor one never listed, nor by a clock set back", () => {
		const listed = new Map([["/trees/one", 1000]]);
		const due = (path: string, now: number, of = listed): string =>
			listedADay(of, path, now) ? "due" : "not due";

		expect(due("/trees/one", 1000 + LISTED_FIRST_MS)).toBe("due");
		expect(due("/trees/one", 999 + LISTED_FIRST_MS)).toBe("not due");
		expect(due("/trees/two", 1000 + LISTED_FIRST_MS)).toBe("not due");
		expect(due("/trees/one", 0)).toBe("not due");
		expect(due("/trees/one", 0, new Map([["/trees/one", Number.NaN]]))).toBe(
			"not due",
		);
	});
});
