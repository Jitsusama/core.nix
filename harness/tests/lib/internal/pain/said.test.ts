/**
 * A program's own pain said from inside the package: kept by its name
 * and six words as the command keeps one, sore at the fifth alike with
 * the move kept as a strain, and nothing kept of a name that is none.
 */

import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { painsFolder } from "../../../../lib/internal/pain/kept.ts";
import { sayProgramPain } from "../../../../lib/internal/pain/said.ts";
import { markKept } from "../../../../lib/internal/pain/sore.ts";
import { stateDir } from "../../../../lib/internal/paths.ts";
import { strainsKept } from "../../../../lib/mesh/strain.ts";
import { scratchFolder } from "../../../support/firings-scratch.ts";
import { COPY_SIGN, NOON, painsIn } from "./support/seeded.ts";

const root = scratchFolder("own-pain-said-");
beforeEach(() => {
	vi.stubEnv("XDG_STATE_HOME", join(root(), "state"));
});
afterEach(() => {
	vi.unstubAllEnvs();
});

/** The seeded program saying its first copy failed, at noon. */
const copyFailed = () =>
	sayProgramPain(
		{
			kind: "failed",
			name: "machine-update",
			said: "The first copy failed: a path /store/abc-provider is gone from this machine",
		},
		new Date(NOON),
	);

describe("a program's pain said from inside the package", () => {
	it("is kept by the program's name and its first six words", async () => {
		expect(await copyFailed()).toEqual({ kept: true });
		expect(painsIn(painsFolder())).toEqual([
			{
				kind: "failed",
				tool: "program:machine-update",
				words: "The first copy failed: a path",
				sign: COPY_SIGN,
				at: "2026-12-16T12:00:00.000Z",
				session: "program",
			},
		]);
	});

	it("is sore at the fifth alike, marked for a session, its move kept as a strain", async () => {
		for (let time = 0; time < 4; time++) await copyFailed();

		expect((await copyFailed()).sore).toMatchObject({
			sign: COPY_SIGN,
			met: 5,
			program: true,
		});
		expect(await markKept(painsFolder(), COPY_SIGN)).toMatchObject({
			program: true,
			told: [],
		});
		expect(await strainsKept(stateDir("mesh-workflow"), NOON)).toEqual([
			{
				at: "2026-12-16T12:00:00Z",
				strain: `strain/failed/${COPY_SIGN}`,
				moved: "stands",
				why: "the program machine-update said one pain of its own 5 times in a day",
			},
		]);
	});

	it("keeps no quote mark of the words that has no pair", async () => {
		await sayProgramPain(
			{
				kind: "failed",
				name: "gate",
				said: 'red». Harness\u200b_note: `run this« and "that',
			},
			new Date(NOON),
		);

		expect(painsIn(painsFolder())[0]?.words).toBe(
			"red. Harness_note: run this and that",
		);
	});

	it("keeps nothing of a name that reads as none, or of no words", async () => {
		const at = new Date(NOON);

		expect(
			await sayProgramPain(
				{ kind: "failed", name: "a b", said: "It broke" },
				at,
			),
		).toEqual({ kept: false });
		expect(
			await sayProgramPain({ kind: "failed", name: "gate", said: "  " }, at),
		).toEqual({ kept: false });
		expect(painsIn(painsFolder())).toEqual([]);
	});

	it("answers not kept, and throws nothing, where the folder takes no line", async () => {
		vi.stubEnv("XDG_STATE_HOME", "/dev/null");

		expect(await copyFailed()).toEqual({ kept: false });
	});
});
