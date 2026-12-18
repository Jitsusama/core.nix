/**
 * A sweep that is refused a tree again, for the reason it was refused
 * it before, tells its journal so in one line and names the tree in
 * its log with how many runs.
 */

import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { sweepAndLog } from "../../../extensions/work-integration/sweep.ts";

const stand = vi.hoisted(() => ({
	/** What the library's sweep answers, a run at a time. */
	outcome: {} as object,
}));

// As the library's sweep does: it asks who claims what, once, as it runs.
vi.mock("../../../lib/core/work/sweep.ts", () => ({
	sweepEndedTrees: async (deps: { claims: () => Promise<unknown> }) => {
		await deps.claims();
		return stand.outcome;
	},
}));

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "sweep-refused-again-"));
	vi.stubEnv("XDG_STATE_HOME", join(root, "state"));
	vi.stubEnv("XDG_DATA_HOME", join(root, "data"));
});
afterEach(() => {
	vi.unstubAllEnvs();
	rmSync(root, { recursive: true, force: true });
});

/** The sweep's own folder, where its log and its memories lie. */
const work = () => join(root, "state", "pi", "agentic-harness.pi", "work");

const REFUSED = {
	path: "/trees/w-kept/src",
	why: "/trees/w-kept holds 6 commits no remote has, so it isn't removed. Push them, then release it again.",
};

/** One sweep that was refused `refused`; what it told its journal. */
async function sweepRefused(refused: (typeof REFUSED)[]): Promise<string[]> {
	stand.outcome = { taken: [], refused, kept: [], dropped: [], branches: [] };
	const told: string[] = [];
	await sweepAndLog({
		claimed: () => ({ held: [], untilSpent: [], claimedBy: new Map() }),
		swept() {},
		told: (line) => told.push(line),
	});
	return told;
}

/** The newest line of the sweep's log. */
const lastLogged = (): Record<string, unknown> =>
	JSON.parse(
		readFileSync(join(work(), "sweep.log"), "utf8").trim().split("\n").at(-1) ??
			"{}",
	);

it("tells its journal in one line of a tree refused again, and names it in its log with its runs", async () => {
	const first = await sweepRefused([REFUSED]);
	const firstLogged = lastLogged();

	const second = await sweepRefused([REFUSED]);

	expect(
		first.filter((line) => line.includes("before")),
		"what the first run said of it",
	).toEqual([]);
	expect(firstLogged.refusedAgain, "the first run's log").toBeUndefined();
	expect(
		second.filter((line) => line.includes("before")),
		"what the second run said of it",
	).toEqual([
		expect.stringMatching(
			/^was refused 1 tree for the reason it was refused it before: \/trees\/w-kept\/src for 2 runs since \d{4}-\d\d-\d\dT\d\d:\d\dZ; it is asked again every run, and sweep\.log's refusedAgain says its reason and what frees the tree$/,
		),
	]);
	expect(lastLogged().refusedAgain, "the second run's log").toEqual([
		{ ...REFUSED, runs: 2, since: expect.any(String) },
	]);
	// The refusal itself is logged as it was, by its tree.
	expect(lastLogged().refused, "what the log names refused").toEqual([REFUSED]);
});
