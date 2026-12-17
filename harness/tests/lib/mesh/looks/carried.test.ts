/**
 * The mark beside a change that came into a machine's record by a
 * carry: written once, read back as when it arrived and, where the
 * machine left said, when it merged.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	cameBy,
	carriedOf,
	keepCarried,
	NEVER_ARRIVED,
} from "../../../../lib/mesh/looks/carried.ts";

const made: string[] = [];
afterEach(() => {
	for (const dir of made.splice(0)) {
		rmSync(dir, { recursive: true, force: true });
	}
});

/** A change's file in a record's folder of its own. */
function changeFile(): string {
	const dir = mkdtempSync(join(tmpdir(), "carried-"));
	made.push(dir);
	return join(dir, "0123456789abcdef.json");
}

/** When a carry arrived. */
const ARRIVED_AT = Date.parse("2026-12-16T09:00:00.000Z");

describe("the mark of a change a carry brought", () => {
	it("says when it arrived, and when it merged where that is no later", () => {
		const file = changeFile();

		expect(
			keepCarried(file, ARRIVED_AT, ARRIVED_AT - 5),
			"this call wrote it",
		).toBe(true);

		expect(carriedOf(file)).toEqual({ at: ARRIVED_AT, merged: ARRIVED_AT - 5 });
	});

	it("is none beside a change no carry brought", () => {
		expect(carriedOf(changeFile())).toBeUndefined();
	});

	it("is written once, and never over one that stands", () => {
		const file = changeFile();
		keepCarried(file, ARRIVED_AT);

		expect(
			keepCarried(file, ARRIVED_AT + 1, 7),
			"a second call wrote none",
		).toBe(false);

		expect(carriedOf(file)).toEqual({ at: ARRIVED_AT });
	});

	it.each([
		["later than it arrived", ARRIVED_AT + 1],
		["before any time", -1],
		["no whole number", 0.5],
		["no number", "then"],
	])("leaves out a merge time that is %s", (_, merged) => {
		const file = changeFile();

		keepCarried(file, ARRIVED_AT, merged);

		expect(carriedOf(file)).toEqual({ at: ARRIVED_AT });
	});

	it.each([
		["torn", "{"],
		["no record", "[]"],
		["without when it arrived", '{"v":1}'],
		["arrived at no time", '{"v":1,"at":-3}'],
	])(
		"reads as carried and never arrived where it is %s, so nothing of its change is said",
		(_, bytes) => {
			const file = changeFile();
			writeFileSync(file.replace(/\.json$/, ".carried"), bytes);

			expect(carriedOf(file)).toEqual({ at: NEVER_ARRIVED });
			expect(cameBy(file)).toEqual({ carriedAt: NEVER_ARRIVED });
		},
	);

	it("reads as carried and never arrived where something that is no file stands in its place", () => {
		const file = changeFile();
		mkdirSync(file.replace(/\.json$/, ".carried"));

		expect(carriedOf(file)).toEqual({ at: NEVER_ARRIVED });
	});

	it("is written where its record has no folder yet, before any change is", () => {
		const file = join(changeFile(), "..", "a-quest", "0123456789abcdef.json");

		expect(keepCarried(file, ARRIVED_AT), "this call wrote it").toBe(true);

		expect(carriedOf(file)).toEqual({ at: ARRIVED_AT });
	});

	it("reads a merge time written later than its arrival as none given", () => {
		const file = changeFile();
		writeFileSync(
			file.replace(/\.json$/, ".carried"),
			JSON.stringify({ v: 1, at: ARRIVED_AT, merged: ARRIVED_AT + 9 }),
		);

		expect(carriedOf(file)).toEqual({ at: ARRIVED_AT });
	});
});
