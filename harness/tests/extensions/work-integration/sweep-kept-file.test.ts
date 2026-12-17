/**
 * A sweep that ran writes, beside its line in the log, one file naming
 * every tree it kept: its folder, why in the run's own words, each
 * memory of the sweep's that holds a reading of it and when that was
 * made, the sessions its record names and the live quests that list
 * it. A run that found another running, or stood down, leaves the last
 * file as it was, and a file that can't be written is said.
 */
import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	// For the tree a linked home names by another road than the disk's.
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { sweepAndLog } from "../../../extensions/work-integration/sweep.ts";
import { resolvedPath } from "../../../lib/core/work/in-use.ts";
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

/**
 * One sweep that kept `kept`, with `claimedBy` as the quests answer and
 * `also` in its outcome; what it told its journal.
 */
async function sweepKeeping(
	kept: { path: string; why: string }[],
	claimedBy = new Map<string, string[]>(),
	also: { skipped?: string; stoodDownFor?: string } = {},
): Promise<string[]> {
	stand.outcome = {
		taken: [],
		refused: [],
		kept,
		dropped: [],
		branches: [],
		...also,
	};
	const told: string[] = [];
	await sweepAndLog({
		claimed: () => ({ held: [], untilSpent: [], claimedBy }),
		swept() {},
		told: (line) => told.push(line),
	});
	return told;
}

/** What the file beside the log holds now. */
const keptFile = () =>
	JSON.parse(readFileSync(join(work(), "sweep-kept.json"), "utf8"));

it("names every kept tree with why, its remembered readings, its record's sessions and its live quests", async () => {
	const [real, claimed, plain] = ["remembered", "claimed", "plain"].map(
		(name) => tree(name),
	) as [string, string, string];
	// Named through a link, as a tree under a linked home is: the sweep's
	// memories key it as the disk resolves it, and so may a record.
	symlinkSync(join(root, "trees"), join(root, "linked"));
	const remembered = join(root, "linked", "remembered");
	mkdirSync(work(), { recursive: true });
	const read = (path: string, day: string) => ({
		[path]: { stamp: "s", at: Date.parse(`2026-12-${day}T09:00:00Z`) },
	});
	writeFileSync(
		join(work(), "idle-kept.json"),
		JSON.stringify(read(resolvedPath(real), "11")),
	);
	writeFileSync(
		join(work(), "ended-kept.json"),
		JSON.stringify(read(remembered, "12")),
	);
	// A date no clock wrote costs that reading and nothing else.
	writeFileSync(
		join(work(), "others-kept.json"),
		`{${JSON.stringify(remembered)}:{"stamp":"s","at":1e999}}`,
	);
	// Two records at the one folder, each naming a session.
	const memory = createTreeMemory(treeRecordDir());
	memory.remember({
		identity: { key: "remembered", shareable: false },
		path: real,
		providerId: "git-worktree",
		sessions: ["session-one"],
	});
	memory.remember({
		identity: { key: "remembered-twin", shareable: false },
		path: remembered,
		providerId: "git-worktree",
		sessions: ["session-two"],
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
		end: "ran",
		read: { records: 2, claims: 1 },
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

it("leaves the last run's file as it was where a run found another running or stood down", async () => {
	const path = tree("kept");
	await sweepKeeping([{ path, why: "something still holds it" }]);
	const before = keptFile();

	await sweepKeeping([], new Map(), { skipped: "another sweep is running" });
	await sweepKeeping([], new Map(), { stoodDownFor: "a call" });

	expect(keptFile()).toEqual(before);
});

it("says so where the file can't be written, the run's line told all the same", async () => {
	mkdirSync(join(work(), "sweep-kept.json"), { recursive: true });

	const told = await sweepKeeping([
		{ path: tree("kept"), why: "something still holds it" },
	]);

	expect(told.map((line) => line.replace(/: .*$/s, ""))).toEqual([
		expect.stringMatching(/^ran in/),
		// The folder standing where its file goes is none the harness writes.
		"found 1 folder in the work state folder that the harness never wrote, and takes nothing of it",
		"its file of the trees it kept was not written",
	]);
	expect(existsSync(join(work(), "sweep.log")), "its line is on file").toBe(
		true,
	);
});
