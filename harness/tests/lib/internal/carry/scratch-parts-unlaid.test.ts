/**
 * A done file that says its quest's scratch went in parts, read by
 * an arrival that lays none: a scratch past one archive's bounds
 * goes by a road of the node's own, in parts a later harness packs
 * and lays, and a machine whose harness is from before that must
 * say the scratch didn't come, never nothing.
 */

import { readFileSync, writeFileSync } from "node:fs";
import { afterEach, describe, expect, it } from "vitest";
import { doneFileOf } from "../../../../lib/internal/carry/handover.ts";
import type { ScratchLaid } from "../../../../lib/internal/carry/scratch-laid.ts";
import { arrivals, fakeClock, SESSION } from "./support/arriving.ts";
import { folder, removeAll } from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const { carried, arriveAt } = arrivals(made);

const SUM = "ab".repeat(32);

/** What a done file says of a scratch a later harness packed in parts. */
const IN_PARTS = {
	files: 3,
	bytes: 6_000_000_000,
	parts: [
		{ file: `${SESSION}.scratch.1.tar`, bytes: 1_073_741_824, sha256: SUM },
		{ file: `${SESSION}.scratch.2.tar`, bytes: 4_926_258_176, sha256: SUM },
	],
	stayed: [],
	stayedNeeded: 0,
};

/** Arrives by a done file saying `scratch`; what it was told of it. */
async function toldOf(scratch: Record<string, unknown>) {
	const { from } = await carried();
	const file = doneFileOf(from, SESSION);
	const done = JSON.parse(readFileSync(file, "utf8"));
	writeFileSync(file, JSON.stringify({ ...done, scratch }));
	const told: ScratchLaid[] = [];
	const { whole } = await arriveAt(
		folder(made, "arriving"),
		from,
		fakeClock(),
		[],
		{ scratchLaid: (laid) => told.push(laid) },
	);
	return { whole, told };
}

describe("a done file that says its scratch went in parts", () => {
	it("is told as a scratch that didn't come, and stops no arrival", async () => {
		const { whole, told } = await toldOf(IN_PARTS);

		expect(whole, "the arrival ended whole").toBe(true);
		expect(told).toEqual([
			{
				laid: false,
				files: 0,
				bytes: 0,
				stayed: [
					{
						path: "./",
						why: "it went in 2 parts, which this machine's harness lays none of",
						needed: true,
					},
				],
				stayedNeeded: 1,
				packed: { stayed: [] },
			},
		]);
	});

	it("is told so whatever else its done file says of the scratch", async () => {
		const shapes = [
			{ parts: IN_PARTS.parts },
			{ ...IN_PARTS, files: 0, parts: [{}] },
			{ ...IN_PARTS, parts: "two" },
		];
		const told: ScratchLaid[][] = [];
		for (const scratch of shapes) told.push((await toldOf(scratch)).told);

		expect(told.map((one) => one[0]?.stayed[0]?.why)).toEqual([
			"it went in 2 parts, which this machine's harness lays none of",
			"it went in 1 part, which this machine's harness lays none of",
			"it went in parts, which this machine's harness lays none of",
		]);
	});

	it("is told nothing of where it names no parts", async () => {
		const { parts: _, ...none } = IN_PARTS;

		expect((await toldOf({ ...none, parts: [] })).told).toEqual([]);
		expect((await toldOf(none)).told).toEqual([]);
	});
});
