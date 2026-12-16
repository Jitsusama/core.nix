/**
 * A sore pain's moves are kept as lines of the mesh's record of
 * strains, in the record's own shape, so the day's count of strains
 * reads a pain beside a cell overloaded and a cell at rest.
 */

import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import type { Sore } from "../../../../lib/internal/pain/sore.ts";
import {
	keepPainMove,
	painStrain,
	soreWhy,
} from "../../../../lib/internal/pain/strained.ts";
import { strainsKept } from "../../../../lib/mesh/strain.ts";
import { scratchFolder } from "../../../support/firings-scratch.ts";
import {
	BODY_SIGN,
	BODY_WORDS,
	COPY_PROGRAM,
	copyFailed,
	NOON,
	pain,
} from "./support/seeded.ts";

const folder = scratchFolder("pain-strained-");

/** The seeded pain as its fifth meeting finds it sore. */
const sore: Sore = {
	sign: BODY_SIGN,
	kind: "refused",
	tool: "review_offer",
	words: BODY_WORDS,
	met: 5,
	sessions: 3,
	since: "2026-12-16T07:00:00.000Z",
	lines: [pain(0)],
};

describe("a sore pain as a strain", () => {
	it("names it by its kind and its own signature", () => {
		expect(painStrain(sore)).toBe(`strain/refused/${BODY_SIGN}`);
		expect(painStrain({ kind: "failed", sign: "pain-0123456789" })).toBe(
			"strain/failed/pain-0123456789",
		);
	});

	it("says why it stands in the tool or the program and how often, and none of its words", () => {
		expect(soreWhy(sore)).toBe(
			"review_offer refused the same way 5 times in a day, in 3 sessions",
		);
		expect(
			soreWhy({
				...sore,
				kind: "failed",
				tool: COPY_PROGRAM,
				words: "The first copy failed: a path",
				sessions: 0,
				lines: [copyFailed(0)],
				program: true,
			}),
		).toBe(
			"the program machine-update said one pain of its own 5 times in a day",
		);
	});

	it("keeps each move as a line of the day's record, in the record's shape", async () => {
		await keepPainMove(
			sore,
			{ moved: "stands", why: soreWhy(sore) },
			NOON,
			folder(),
		);
		await keepPainMove(
			sore,
			{ moved: "unneeded", why: "a run  ended\nwith nothing put" },
			NOON + 1000,
			folder(),
		);
		await keepPainMove(
			sore,
			{ moved: "needed", took: "PPXNM0" },
			NOON + 180_000,
			folder(),
		);

		expect(await strainsKept(folder(), NOON + 180_000)).toEqual([
			{
				at: "2026-12-16T12:00:00Z",
				strain: `strain/refused/${BODY_SIGN}`,
				moved: "stands",
				why: "review_offer refused the same way 5 times in a day, in 3 sessions",
			},
			{
				at: "2026-12-16T12:00:01Z",
				strain: `strain/refused/${BODY_SIGN}`,
				moved: "unneeded",
				why: "a run ended with nothing put",
			},
			{
				at: "2026-12-16T12:03:00Z",
				strain: `strain/refused/${BODY_SIGN}`,
				moved: "needed",
				took: "PPXNM0",
			},
		]);
	});

	it("loses a line it can't keep, and says nothing of it", async () => {
		const file = join(folder(), "a-file");
		writeFileSync(file, "");

		await expect(
			keepPainMove(sore, { moved: "stands" }, NOON, file),
		).resolves.toBeUndefined();
	});
});
