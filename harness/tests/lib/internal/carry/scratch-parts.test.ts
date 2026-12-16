/**
 * The parts a done file says a scratch went in
 * (lib/internal/carry/scratch-parts.ts): a done file is a fenced
 * command's to write too, so only a list a carry of its session
 * writes names any part.
 */

import { describe, expect, it } from "vitest";
import type { Handover } from "../../../../lib/internal/carry/handover.ts";
import {
	PARTS_MOST,
	partsFolderOf,
	partsNamedIn,
	scratchPartOf,
} from "../../../../lib/internal/carry/scratch-parts.ts";

const SESSION = "0199aaaa-0000-7000-8000-00000000000d";
const SUM = "ab".repeat(32);

/** A done file saying `scratch`, and nothing else a part is read by. */
const saying = (scratch: unknown): Handover =>
	({ session: SESSION, quest: "QEST-20261216-PARTSN", scratch }) as Handover;

/** Part `n` as a carry names it, holding `bytes`. */
const part = (n: number, bytes = 1024) => ({
	file: `${SESSION}.scratch.${n}.tar`,
	bytes,
	sha256: SUM,
});

describe("the parts a done file says a scratch went in", () => {
	it("are named for their session and counted from one", () => {
		expect(scratchPartOf(SESSION, 1)).toBe(`${SESSION}.scratch.1.tar`);
		expect(partsFolderOf("/s/QEST-1", "skiff")).toBe("/s/QEST-1/bulk/skiff");
	});

	it("are taken in their order, each with its bytes and its sum", () => {
		const parts = [part(1, 1_073_741_824), part(2, 7)];

		expect(partsNamedIn(saying({ files: 3, parts }))).toEqual(parts);
	});

	it("are none where a done file names none", () => {
		expect(partsNamedIn(saying(undefined))).toBeUndefined();
		expect(partsNamedIn(saying({ files: 0 }))).toBeUndefined();
		expect(partsNamedIn(saying({ parts: [] }))).toBeUndefined();
	});

	it("are none of a list no carry writes, which is said", () => {
		const out = [
			{ parts: "two" },
			{ parts: [part(2)] },
			{ parts: [part(1), part(3)] },
			{ parts: [{ ...part(1), file: `../${SESSION}.scratch.1.tar` }] },
			{ parts: [{ ...part(1), bytes: 0 }] },
			{ parts: [{ ...part(1), bytes: 1.5 }] },
			{ parts: [{ ...part(1), sha256: SUM.toUpperCase() }] },
			{ parts: [part(1), { ...part(2), sha256: "ab" }] },
			{ parts: [{ ...part(1), bytes: "1024" }] },
			{ parts: [null] },
			{ parts: [part(1), "a part"] },
			{
				parts: Array.from({ length: PARTS_MOST + 1 }, (_, at) => part(at + 1)),
			},
		];

		expect(out.map((scratch) => partsNamedIn(saying(scratch)))).toEqual([
			"its done file names parts in no list",
			"its done file names part 1 as no carry writes one",
			"its done file names part 2 as no carry writes one",
			"its done file names part 1 as no carry writes one",
			"its done file names part 1 as no carry writes one",
			"its done file names part 1 as no carry writes one",
			"its done file names part 1 as no carry writes one",
			"its done file names part 2 as no carry writes one",
			"its done file names part 1 as no carry writes one",
			"its done file names part 1 as no carry writes one",
			"its done file names part 2 as no carry writes one",
			`its done file names ${PARTS_MOST + 1} parts, and a carry writes ${PARTS_MOST} at most`,
		]);
	});

	it("are taken at the most a carry writes", () => {
		const most = Array.from({ length: PARTS_MOST }, (_, at) => part(at + 1));

		expect(partsNamedIn(saying({ parts: most }))).toHaveLength(PARTS_MOST);
	});
});
