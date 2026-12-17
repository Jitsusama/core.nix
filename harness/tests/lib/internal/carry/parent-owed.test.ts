/**
 * An arrival's word home while its session's whole log has yet to be
 * laid: the log named first among what stayed and is needed, where a
 * program of any age reads it, and gone from there once it is laid.
 */

import { readFileSync } from "node:fs";
import { afterEach, describe, expect, it } from "vitest";
import {
	arrivalHomeOf,
	sayArrivalHome,
} from "../../../../lib/internal/carry/arrival-home.ts";
import { PARENT_OWED } from "../../../../lib/internal/carry/parent-owed.ts";
import { folder, removeAll } from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const AT = "2026-12-17T16:00:00.000Z";
const FILE = "2026-12-10_s-1.jsonl.parent.gz";

/** A whole log as an arrival's record names one. */
const PARENT = {
	file: FILE,
	bytes: 4096,
	sha256: "a".repeat(64),
	place: "/store/2026-12-10_s-1.jsonl.parent",
};

/** A scratch laid, one path of it left behind and needed. */
const SCRATCH = {
	laid: true,
	files: 3,
	bytes: 9,
	stayed: [{ path: "big.bin", why: "larger than 64 MiB", needed: true }],
	stayedNeeded: 1,
};

/** What goes home of an arrival that came whole and says `more`. */
function saidHome(more: object): Record<string, unknown> {
	const scratch = folder(made, "scratch");
	sayArrivalHome(
		scratch,
		"s-1",
		{ at: AT, whole: true, said: [], ...more },
		[],
	);
	return JSON.parse(readFileSync(arrivalHomeOf(scratch, "s-1"), "utf8"));
}

describe("an arrival's word home of a whole log", () => {
	it("names one not yet laid first among what stayed and is needed, and counts it", () => {
		const home = saidHome({ scratch: SCRATCH, parent: PARENT });

		expect(home.scratch).toEqual({
			...SCRATCH,
			stayed: [
				{ path: FILE, why: PARENT_OWED, needed: true, bytes: 4096 },
				...SCRATCH.stayed,
			],
			stayedNeeded: 2,
		});
		expect(home.parent).toEqual(PARENT);
		expect(Object.keys(home)).not.toContain("parentLaid");
	});

	it("says the scratch as it is once the log is laid, and where the session's file was its whole log", () => {
		const laid = saidHome({ scratch: SCRATCH, parent: PARENT, parentLaid: AT });

		expect(laid.scratch).toEqual(SCRATCH);
		expect(laid.parentLaid).toBe(AT);
		expect(saidHome({ scratch: SCRATCH }).scratch).toEqual(SCRATCH);
	});

	it("adds no word of a scratch where the arrival has none, which is read as not saying what stayed", () => {
		const home = saidHome({ parent: PARENT });

		expect(Object.keys(home)).not.toContain("scratch");
		expect(home.parent).toEqual(PARENT);
	});
});
