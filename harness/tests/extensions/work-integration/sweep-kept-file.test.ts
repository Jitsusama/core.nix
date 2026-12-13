/**
 * A sweep that ran writes, beside its line in the log, one file naming
 * every tree it kept: its folder, why in the run's own words, each
 * memory of the sweep's that holds a reading of it and when that was
 * made, the sessions its record names and the live quests that list
 * it. A run that found another running leaves the last file as it was.
 */
import {
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { sweepAndLog } from "../../../extensions/work-integration/sweep.ts";
import { createTreeMemory } from "../../../lib/core/work/memory.ts";
import { treeRecordDir } from "../../../lib/internal/work-records.ts";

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
	root = mkdtempSync(join(tmpdir(), "sweep-kept-file-"));
	vi.stubEnv("XDG_STATE_HOME", join(root, "state"));
	vi.stubEnv("XDG_DATA_HOME", join(root, "data"));
});
afterEach(() => {
	vi.unstubAllEnvs();
	rmSync(root, { recursive: true, force: true });
});

/** The sweep's own folder, where its log and its memories lie. */
const work = () => join(root, "state", "pi", "agentic-harness.pi", "work");

/** A tree's folder on disk, by name. */
function tree(name: string): string {
	const path = join(root, "trees", name);
	mkdirSync(path, { recursive: true });
	return path;
}

/** One sweep that kept `kept`, with `claimedBy` as the quests answer. */
async function sweepKeeping(
	kept: { path: string; why: string }[],
	claimedBy = new Map<string, string[]>(),
	skipped?: string,
): Promise<void> {
	stand.outcome = {
		taken: [],
		refused: [],
		kept,
		dropped: [],
		branches: [],
		...(skipped === undefined ? {} : { skipped }),
	};
	await sweepAndLog({
		claimed: () => ({ held: [], untilSpent: [], claimedBy }),
		swept() {},
	});
}

/** What the file beside the log holds now. */
const keptFile = () =>
	JSON.parse(readFileSync(join(work(), "sweep-kept.json"), "utf8"));

it("names every kept tree with why, its remembered readings, its record's sessions and its live quests", async () => {
	const [remembered, claimed, plain] = ["remembered", "claimed", "plain"].map(
		(name) => tree(name),
	) as [string, string, string];
	mkdirSync(work(), { recursive: true });
	const read = (day: string) => ({
		[remembered]: { stamp: "s", at: Date.parse(`2026-12-${day}T09:00:00Z`) },
	});
	writeFileSync(join(work(), "idle-kept.json"), JSON.stringify(read("11")));
	writeFileSync(join(work(), "ended-kept.json"), JSON.stringify(read("12")));
	createTreeMemory(treeRecordDir()).remember({
		identity: { key: "remembered", shareable: false },
		path: remembered,
		providerId: "git-worktree",
		sessions: ["session-one", "session-two"],
	});
	const kept = [
		{ path: remembered, why: "it has uncommitted changes or new files" },
		{ path: claimed, why: "a quest claims it and no remote holds its branch" },
		{ path: plain, why: "something still holds it" },
	];

	await sweepKeeping(kept, new Map([[claimed, ["QEST-20261212-ABC123"]]]));

	const line = JSON.parse(
		readFileSync(join(work(), "sweep.log"), "utf8").trim().split("\n").at(-1) ??
			"",
	);
	expect(keptFile()).toEqual({
		at: line.at,
		kept: [
			{
				...kept[0],
				remembered: [
					{ in: "idle-kept", at: "2026-12-11T09:00:00.000Z" },
					{ in: "ended-kept", at: "2026-12-12T09:00:00.000Z" },
				],
				sessions: ["session-one", "session-two"],
			},
			{ ...kept[1], liveQuests: ["QEST-20261212-ABC123"] },
			kept[2],
		],
	});
});

it("leaves the last run's file as it was where a run found another running", async () => {
	const path = tree("kept");
	await sweepKeeping([{ path, why: "something still holds it" }]);
	const before = keptFile();

	await sweepKeeping([], new Map(), "another sweep is running");

	expect(keptFile()).toEqual(before);
});
