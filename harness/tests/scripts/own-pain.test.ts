/**
 * `scripts/own-pain.ts` says one UTC day of a machine's own pains, as
 * lines a person reads or one line of JSON a program does.
 */

import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { keepPain, painsFolder } from "../../lib/internal/pain/kept.ts";
import { countPain, painPut } from "../../lib/internal/pain/sore.ts";
import { describeDay, main } from "../../scripts/own-pain.ts";
import { BODY_SIGN, pain } from "../lib/internal/pain/support/seeded.ts";
import { scratchFolder } from "../support/firings-scratch.ts";

const root = scratchFolder("own-pain-script-");
beforeEach(() => {
	vi.stubEnv("XDG_STATE_HOME", join(root(), "state"));
});
afterEach(() => {
	vi.unstubAllEnvs();
	vi.restoreAllMocks();
});

/** What `main` says when asked `argv` at noon on the 16th. */
async function said(...argv: string[]) {
	const lines: string[] = [];
	const code = await main(
		argv,
		(line) => lines.push(line),
		new Date("2026-12-16T12:00:00.000Z"),
	);
	return { code, lines };
}

/** The seeded pain gone sore at noon, and put three minutes on. */
async function soreAndPut() {
	for (const hoursAgo of [4, 3, 2, 1]) {
		await keepPain(painsFolder(), pain(hoursAgo, { session: "session-b" }));
	}
	await countPain(painsFolder(), pain(0), true);
	await painPut(painsFolder(), BODY_SIGN, {
		at: "2026-12-16T12:03:00.000Z",
		session: "session-a",
		to: ["PPXNM0"],
	});
}

describe("own-pain", () => {
	it("says today's count, what went sore and what became of it", async () => {
		await soreAndPut();

		expect(await said()).toEqual({
			code: 0,
			lines: [
				"2026-12-16: 5 calls in 2 sessions met a pain: 5 refused, 0 failed, in 1 way.",
				"1 went sore; 1 put to the network by the session that met it, a median 243 min after the first call; 0 not put.",
				`  sore 12:00Z  review_offer  «⊘ This pull request body is»  put 12:03Z to PPXNM0, 243 min after its first call  ${BODY_SIGN}`,
				"Most met:",
				"     5  in 2 sessions  refused  review_offer  «⊘ This pull request body is»",
			],
		});
	});

	it("says a pain nobody put as not put", async () => {
		for (const hoursAgo of [4, 3, 2, 1]) {
			await keepPain(painsFolder(), pain(hoursAgo));
		}
		await countPain(painsFolder(), pain(0), true);

		expect((await said()).lines.slice(1, 3)).toEqual([
			"1 went sore; 0 put to the network by the session that met them; 1 not put.",
			`  sore 12:00Z  review_offer  «⊘ This pull request body is»  not put, 1 session told  ${BODY_SIGN}`,
		]);
	});

	it("says a day with pains and none sore", async () => {
		await keepPain(painsFolder(), pain(1));

		expect((await said()).lines.slice(0, 2)).toEqual([
			"2026-12-16: 1 call in 1 session met a pain: 1 refused, 0 failed, in 1 way.",
			"None went sore.",
		]);
	});

	it("says a machine that met nothing in one line", async () => {
		expect(await said("2026-12-14")).toEqual({
			code: 0,
			lines: ["2026-12-14: no call refused or failed on this machine."],
		});
	});

	it("prints the day as one line of JSON where asked", async () => {
		await soreAndPut();

		const { code, lines } = await said("--json", "2026-12-16");

		expect(code).toBe(0);
		expect(lines).toHaveLength(1);
		expect(JSON.parse(lines[0] ?? "")).toMatchObject({
			day: "2026-12-16",
			met: 5,
			put: 1,
			medianMinutes: 243,
		});
	});

	it("refuses a day that names none", async () => {
		const error = vi.spyOn(console, "error").mockImplementation(() => {});

		expect(await said("yesterday")).toEqual({ code: 2, lines: [] });
		expect(error).toHaveBeenCalledWith(
			"own-pain: yesterday names no day. Say it as YYYY-MM-DD, in UTC.",
		);
	});

	it("says a put that names nobody as put to a cell", () => {
		const day = {
			day: "2026-12-16",
			met: 5,
			refused: 5,
			failed: 0,
			sessions: 1,
			signatures: 1,
			kinds: [],
			found: [
				{
					sign: BODY_SIGN,
					tool: "review_offer",
					words: "x",
					since: "2026-12-16T11:00:00.000Z",
					soreAt: "2026-12-16T12:00:00.000Z",
					told: 1,
					putAt: "2026-12-16T12:03:00.000Z",
					to: [],
					minutes: 63,
				},
			],
			put: 1,
			medianMinutes: 63,
		};

		expect(describeDay(day)[2]).toContain("put 12:03Z to a cell, 63 min");
	});
});
