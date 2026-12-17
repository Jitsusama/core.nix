/**
 * Setting aside whole the ended trees whose repository is gone.
 *
 * Such a tree was kept for good unless its clone lay in a finished
 * quest's scratch folder: on 16 December one cloud machine's sweep
 * kept 141 of them, run after run. Git can't say what one holds, so
 * the sweep moves it whole beside the trees set aside by hand, where
 * every file stays for the days such a tree stands.
 */

import {
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { basename, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	CANT_SAY,
	strandedDir,
	WORKED_IN,
} from "../../../../lib/core/work/stranded.ts";
import {
	GONE,
	GONE_ASIDE_PER_SWEEP,
	GONE_SET_ASIDE,
	goneBoundKept,
} from "../../../../lib/core/work/sweep-gone-aside.ts";
import { sweepLine } from "../../../../lib/core/work/sweep-line.ts";
import { disposeRepo, freshRepo, git } from "../../../support/git-fixture.ts";
import { disposeAll, ENDED, setUp } from "../support/sweep-live.ts";

afterEach(disposeAll);

const HOUR = 60 * 60 * 1000;

/** A machine that says nothing works in any tree. */
const nobodyWorks = async () => new Set<string>();

/**
 * Snapshots of ended sessions cut where trees go, in a folder of their
 * own so what is set aside lands beside it, from a clone that is then
 * deleted: `count` of them, each cut `cutAgo` back by its `.git`.
 */
async function lost(
	{ state, memory }: Awaited<ReturnType<typeof setUp>>,
	count = 1,
	cutAgo = HOUR,
): Promise<{ dir: string; trees: string[] }> {
	const dir = join(state, "trees");
	mkdirSync(dir);
	const clone = await freshRepo("sweep-clone");
	const trees: string[] = [];
	for (let each = 0; each < count; each++) {
		const key = `lost-${String(each).padStart(2, "0")}`;
		const tree = join(dir, key);
		await git(clone, "worktree", "add", "-q", "--detach", tree, "main");
		memory.remember({
			identity: { key, shareable: true },
			path: tree,
			providerId: "git-worktree",
			owners: [ENDED],
		});
		const then = (Date.now() - cutAgo) / 1000;
		utimesSync(join(tree, ".git"), then, then);
		trees.push(tree);
	}
	disposeRepo(clone);
	return { dir, trees };
}

/** Where the tree set aside from under `dir` stands now. */
function asideOf(dir: string, tree: string): string {
	const into = strandedDir(dir);
	const [name] = readdirSync(into).filter((one) =>
		one.startsWith(`${basename(tree)}-`),
	);
	return join(into, name ?? "");
}

describe("ended trees whose repository is gone", () => {
	it("sets one aside whole, with every file it held", async () => {
		const setup = await setUp();
		const { dir, trees } = await lost(setup);
		const [tree = ""] = trees;
		writeFileSync(join(tree, "notes.txt"), "work nobody saved\n");

		const outcome = await setup.sweep([], () => false, {
			treesDir: dir,
			busyAmong: nobodyWorks,
		});

		const aside = asideOf(dir, tree);
		expect(outcome.goneAside).toEqual([
			{ path: tree, aside, why: GONE_SET_ASIDE },
		]);
		expect(outcome.kept, "kept").toEqual([]);
		expect(outcome.taken, "nothing is removed").toEqual([]);
		expect(existsSync(tree), `${tree} stands`).toBe(false);
		expect(readFileSync(join(aside, "notes.txt"), "utf8")).toBe(
			"work nobody saved\n",
		);
		expect(
			existsSync(join(aside, ".git-was")),
			"its .git is kept as .git-was",
		).toBe(true);
		expect(
			setup.memory.recall().map((one) => one.path),
			"its record",
		).toEqual([]);
		expect(sweepLine(outcome, { end: "ran", ms: 1000 })).toBe(
			"ran in 1 s: took 0 trees, set 1 aside whole whose repository is gone, which frees no room yet, kept 0",
		);
	});

	it("keeps one a process works in", async () => {
		const setup = await setUp();
		const { dir, trees } = await lost(setup);

		const outcome = await setup.sweep([], () => false, {
			treesDir: dir,
			busyAmong: async (paths) => new Set(paths),
		});

		expect(outcome.kept).toEqual([{ path: trees[0], why: WORKED_IN }]);
		expect(outcome.goneAside, "set aside").toBeUndefined();
		expect(existsSync(trees[0] ?? ""), "it stands").toBe(true);
	});

	it("keeps one where the machine can't say who works in it", async () => {
		const setup = await setUp();
		const { dir, trees } = await lost(setup);

		const outcome = await setup.sweep([], () => false, {
			treesDir: dir,
			busyAmong: async () => undefined,
		});

		expect(outcome.kept).toEqual([{ path: trees[0], why: CANT_SAY }]);
		expect(existsSync(trees[0] ?? ""), "it stands").toBe(true);
	});

	it("keeps one cut in the last ten minutes", async () => {
		const setup = await setUp();
		const { dir, trees } = await lost(setup, 1, 0);

		const outcome = await setup.sweep([], () => false, {
			treesDir: dir,
			busyAmong: nobodyWorks,
		});

		expect(outcome.kept.map((one) => one.path)).toEqual(trees);
		expect(outcome.kept[0]?.why).toContain("cut in the last ten minutes");
		expect(existsSync(trees[0] ?? ""), "it stands").toBe(true);
	});

	it("keeps one a quest claims", async () => {
		const setup = await setUp();
		const { dir, trees } = await lost(setup);

		const outcome = await setup.sweep(trees, () => false, {
			treesDir: dir,
			busyAmong: nobodyWorks,
		});

		expect(outcome.goneAside, "set aside").toBeUndefined();
		expect(existsSync(trees[0] ?? ""), "it stands").toBe(true);
	});

	it("keeps one as before where it isn't told where trees are cut", async () => {
		const setup = await setUp();
		const { trees } = await lost(setup);

		const outcome = await setup.sweep([], () => false, {
			busyAmong: nobodyWorks,
		});

		expect(outcome.kept).toEqual([{ path: trees[0], why: GONE }]);
		expect(existsSync(trees[0] ?? ""), "it stands").toBe(true);
	});

	it("keeps one standing outside the folder trees are cut in", async () => {
		const setup = await setUp();
		const { trees } = await lost(setup);
		const elsewhere = join(setup.state, "elsewhere");
		mkdirSync(elsewhere);

		const outcome = await setup.sweep([], () => false, {
			treesDir: elsewhere,
			busyAmong: nobodyWorks,
		});

		expect(outcome.kept).toEqual([{ path: trees[0], why: GONE }]);
		expect(existsSync(trees[0] ?? ""), "it stands").toBe(true);
	});

	it("still removes one whose clone went with finished work", async () => {
		const setup = await setUp();
		const { dir, trees } = await lost(setup);

		const outcome = await setup.sweep([], () => true, {
			treesDir: dir,
			busyAmong: nobodyWorks,
		});

		expect(outcome.taken.map((one) => one.path)).toEqual(trees);
		expect(outcome.goneAside, "set aside").toBeUndefined();
		expect(existsSync(strandedDir(dir)), "anything set aside").toBe(false);
	});

	it("sets aside no more than its number a run, and says so of the rest", async () => {
		const setup = await setUp();
		const { dir, trees } = await lost(setup, GONE_ASIDE_PER_SWEEP + 1);

		const outcome = await setup.sweep([], () => false, {
			treesDir: dir,
			busyAmong: nobodyWorks,
		});

		expect(outcome.goneAside?.length, "set aside").toBe(GONE_ASIDE_PER_SWEEP);
		expect(outcome.kept.map((one) => one.why)).toEqual([
			goneBoundKept(GONE_ASIDE_PER_SWEEP),
		]);
		expect(
			trees.filter((tree) => existsSync(tree)).length,
			"trees left standing",
		).toBe(1);
	});

	it("leaves for the next run those a run past its moment reaches", async () => {
		const setup = await setUp();
		const { dir, trees } = await lost(setup);

		const outcome = await setup.sweep([], () => false, {
			treesDir: dir,
			busyAmong: nobodyWorks,
			awake: () => 10,
			stopsJudgingAt: 5,
		});

		expect(outcome.goneAside, "set aside").toBeUndefined();
		expect(outcome.endedLeft, "left for the next run").toBe(1);
		expect(existsSync(trees[0] ?? ""), "it stands").toBe(true);
	});
});
