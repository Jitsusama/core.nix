/**
 * A run that took the tree an aged park stood in says so in its line:
 * the park the mesh still showed, and the folder made again for it.
 *
 * The library's sweep is stood in for, answering the take, so what is
 * asked is the joining a run does around it: the parks its own signs
 * heard of, the trees it took and who stands where, handed on as the
 * run ends, and the line written of them.
 */

import {
	mkdirSync,
	mkdtempSync,
	readdirSync,
	readFileSync,
	rmSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { sweepAndLog } from "../../../extensions/work-integration/sweep.ts";
import { SWEEP_NUMBERS } from "../../../lib/core/work/sweep-numbers.ts";
import {
	readTakenNote,
	TREE_TAKEN,
} from "../../../lib/core/work/tree-taken-file.ts";
import { cutTreeDir } from "../../../lib/internal/work-records.ts";
import { PARKED, parkShown } from "./park-shown.ts";

const stand = vi.hoisted(() => ({
	/** What the library's sweep answers. */
	outcome: {} as object,
}));

// As the library's sweep does: it asks the folders sessions stand in,
// which is where a run hears of a park past its days.
vi.mock("../../../lib/core/work/sweep.ts", () => ({
	sweepEndedTrees: async (deps: {
		sessionFolders?: () => Promise<unknown>;
	}) => {
		await deps.sessionFolders?.();
		return stand.outcome;
	},
}));

let home: string;

beforeEach(() => {
	home = mkdtempSync(join(tmpdir(), "tree-taken-line-"));
	vi.stubEnv("XDG_STATE_HOME", join(home, "state"));
	vi.stubEnv("XDG_DATA_HOME", join(home, "data"));
	vi.stubEnv("PI_WORK_ROOT", join(home, "work"));
	// The folder the work tool's trees are cut in, as a machine has it.
	mkdirSync(cutTreeDir(), { recursive: true });
});

afterEach(() => {
	vi.unstubAllEnvs();
	rmSync(home, { recursive: true, force: true });
});

/** The last line the sweep's log holds. */
const lastLine = () =>
	JSON.parse(
		readFileSync(
			join(home, "state", "pi", "agentic-harness.pi", "work", "sweep.log"),
			"utf8",
		)
			.trim()
			.split("\n")
			.at(-1) ?? "",
	);

/** One run that took `taken`, or that `skipped`, and its line. */
async function runTaking(taken: object[], skipped?: string) {
	stand.outcome = {
		taken,
		refused: [],
		kept: [],
		dropped: [],
		branches: [],
		...(skipped === undefined ? {} : { skipped }),
	};
	await sweepAndLog({
		claimed: () => ({ held: [], untilSpent: [], claimedBy: new Map() }),
		swept() {},
		told() {},
	});
	return lastLine();
}

it("says in a run's line the park the mesh showed and the folder made again for it", async () => {
	const tree = join(cutTreeDir(), "worktree-repo-topic");
	parkShown(home, tree, SWEEP_NUMBERS.parkedFolderDays + 1);

	const line = await runTaking([
		{ path: tree, branch: "topic", why: "its session ended" },
	]);

	expect(line.parkedFolders, "the park its signs heard of").toEqual({
		heldDays: SWEEP_NUMBERS.parkedFolderDays,
		aged: 1,
		sealed: 0,
		sessions: [PARKED],
		shownParked: 1,
		shownSessions: [PARKED],
	});
	expect(line.treeTaken, "the folder made again").toEqual({
		made: 1,
		folders: [tree],
		stand: 1,
		went: [],
	});
	expect(readdirSync(tree), "what the folder holds").toEqual([TREE_TAKEN]);
	expect(
		readTakenNote(tree)?.words.join(" "),
		"its words, from the run's own entry of the take",
	).toContain("It stood on the branch topic");
});

it("makes no folder in a run that had no turn", async () => {
	const tree = join(cutTreeDir(), "worktree-repo-topic");
	parkShown(home, tree, SWEEP_NUMBERS.parkedFolderDays + 1);

	const line = await runTaking([], "another sweep is running");

	expect(line.treeTaken, "said of folders by a run that did not sweep").toBe(
		undefined,
	);
});
