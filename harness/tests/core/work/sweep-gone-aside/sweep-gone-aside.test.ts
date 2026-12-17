/**
 * Setting aside whole the ended trees whose repository is gone.
 *
 * Such a tree was kept for good unless its clone lay in a finished
 * quest's scratch folder: on 16 December one cloud machine's sweep
 * kept 141 of them, run after run. Git can't say what one holds, so
 * the sweep moves it whole beside the trees set aside by hand, where
 * every file stays for the days such a tree stands.
 *
 * An ended tree pi won't run git in goes the same road. A worktree of
 * a repository the fence doesn't keep read-only, as a snapshot cut
 * from a clone in a quest's scratch folder, is one pi's git refuses,
 * and once its sessions ended the sweep kept it for good: on 16
 * December two cloud machines' sweeps kept 33 trees for that reason,
 * 31 of them snapshots of sessions still open, each of which would
 * stay once its session ended. The two kinds are said apart.
 */

import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	readdirSync,
	readFileSync,
	realpathSync,
	renameSync,
	rmSync,
	symlinkSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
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
import {
	GIT_WONT_RUN,
	keptForGit,
} from "../../../../lib/core/work/sweep-refused.ts";
import {
	WONT_RUN_SET_ASIDE,
	wontRunBoundKept,
} from "../../../../lib/core/work/sweep-refused-aside.ts";
import { guardedExec } from "../../../../lib/internal/sandbox/tree-git.ts";
import { disposeRepo, freshRepo, git } from "../../../support/git-fixture.ts";
import { disposeAll, ENDED, exec, setUp } from "../support/sweep-live.ts";

/** The homes a test's guarded git was held to. */
const homes: string[] = [];

afterEach(() => {
	disposeAll();
	for (const home of homes.splice(0)) {
		rmSync(home, { recursive: true, force: true });
	}
});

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

/** The kind of refusal a tree of a repository the fence doesn't guard meets. */
const UNGUARDED =
	"it is a worktree of a repository the sandbox doesn't keep read-only, so a sandboxed command could have set what git runs there, and pi runs git outside the sandbox";

/**
 * Snapshots of ended sessions cut in `dir`, where trees go, from a
 * repository that stands: `count` of them, each cut an hour back by
 * its `.git`.
 */
async function unguarded(
	{ main, memory }: Awaited<ReturnType<typeof setUp>>,
	dir: string,
	count = 1,
): Promise<string[]> {
	mkdirSync(dir, { recursive: true });
	const trees: string[] = [];
	for (let each = 0; each < count; each++) {
		const key = `unguarded-${String(each).padStart(2, "0")}`;
		const tree = join(dir, key);
		await git(main, "worktree", "add", "-q", "--detach", tree, "main");
		memory.remember({
			identity: { key, shareable: true },
			path: tree,
			providerId: "git-worktree",
			owners: [ENDED],
		});
		const then = (Date.now() - HOUR) / 1000;
		utimesSync(join(tree, ".git"), then, then);
		trees.push(tree);
	}
	return trees;
}

/**
 * What a sweep is told where its git is held to a home holding none of
 * the test's repositories, so the fence guards none of them and pi's
 * git refuses every tree cut in `dir`.
 */
function refusing(dir: string) {
	const home = realpathSync(mkdtempSync(join(tmpdir(), "sweep-home-")));
	homes.push(home);
	return {
		exec: guardedExec(exec, () => ({ home, fenced: false, trees: dir })),
		treesDir: dir,
		busyAmong: nobodyWorks,
	};
}

describe("ended trees pi won't run git in", () => {
	it("sets one aside whole, with every file it held", async () => {
		const setup = await setUp();
		const dir = join(setup.state, "trees");
		const [tree = ""] = await unguarded(setup, dir);
		writeFileSync(join(tree, "notes.txt"), "work nobody saved\n");

		const outcome = await setup.sweep([], () => false, refusing(dir));

		const aside = asideOf(dir, tree);
		expect(outcome.gitWouldntRunAside).toEqual([
			{ path: tree, aside, why: WONT_RUN_SET_ASIDE },
		]);
		expect(outcome.kept, "kept").toEqual([]);
		expect(outcome.taken, "nothing is removed").toEqual([]);
		expect(outcome.gitWouldntRun, "kept for a refusal").toBeUndefined();
		expect(outcome.goneAside, "said as gone").toBeUndefined();
		expect(existsSync(tree), `${tree} stands`).toBe(false);
		expect(readFileSync(join(aside, "notes.txt"), "utf8")).toBe(
			"work nobody saved\n",
		);
		expect(
			existsSync(join(aside, ".git-was")),
			"its .git is kept as .git-was",
		).toBe(true);
		expect(
			existsSync(join(setup.main, ".git")),
			"its repository stands as it was",
		).toBe(true);
		expect(
			setup.memory.recall().map((one) => one.path),
			"its record",
		).toEqual([]);
		expect(sweepLine(outcome, { end: "ran", ms: 1000 })).toBe(
			"ran in 1 s: took 0 trees, set 1 aside whole that pi won't run git in, which frees no room yet, kept 0",
		);
	});

	it("keeps one a process works in, and still says the refusal", async () => {
		const setup = await setUp();
		const dir = join(setup.state, "trees");
		const [tree = ""] = await unguarded(setup, dir);

		const outcome = await setup.sweep([], () => false, {
			...refusing(dir),
			busyAmong: async (paths) => new Set(paths),
		});

		expect(outcome.kept).toEqual([{ path: tree, why: WORKED_IN }]);
		expect(outcome.gitWouldntRunAside, "set aside").toBeUndefined();
		expect(keptForGit(outcome.gitWouldntRun), "the kind of refusal").toEqual({
			keptForGit: { [UNGUARDED]: { count: 1, first: tree } },
		});
		expect(existsSync(tree), "it stands").toBe(true);
	});

	it("keeps one a quest claims", async () => {
		const setup = await setUp();
		const dir = join(setup.state, "trees");
		const [tree = ""] = await unguarded(setup, dir);

		const outcome = await setup.sweep([tree], () => false, refusing(dir));

		expect(outcome.gitWouldntRunAside, "set aside").toBeUndefined();
		expect(outcome.gitWouldntRun?.map((one) => one.path)).toEqual([tree]);
		expect(existsSync(tree), "it stands").toBe(true);
	});

	it("keeps one standing outside the folder trees are cut in", async () => {
		const setup = await setUp();
		const dir = join(setup.state, "trees");
		const [tree = ""] = await unguarded(setup, dir);
		const elsewhere = join(setup.state, "elsewhere");
		mkdirSync(elsewhere);

		const outcome = await setup.sweep([], () => false, {
			...refusing(dir),
			treesDir: elsewhere,
		});

		expect(outcome.kept).toEqual([{ path: tree, why: GIT_WONT_RUN }]);
		expect(outcome.gitWouldntRun?.map((one) => one.path)).toEqual([tree]);
		expect(existsSync(tree), "it stands").toBe(true);
	});

	it("keeps one whose .git is no file of its own", async () => {
		const setup = await setUp();
		const dir = join(setup.state, "trees");
		const [tree = ""] = await unguarded(setup, dir);
		const kept = join(setup.state, "git-file");
		renameSync(join(tree, ".git"), kept);
		symlinkSync(kept, join(tree, ".git"));

		const outcome = await setup.sweep([], () => false, refusing(dir));

		expect(outcome.kept).toEqual([{ path: tree, why: GIT_WONT_RUN }]);
		expect(outcome.gitWouldntRunAside, "set aside").toBeUndefined();
		expect(outcome.gitWouldntRun?.map((one) => one.path)).toEqual([tree]);
		expect(existsSync(tree), "it stands").toBe(true);
	});

	it("sets aside no more than a run's number of both kinds together", async () => {
		const setup = await setUp();
		const { dir, trees: gone } = await lost(setup, GONE_ASIDE_PER_SWEEP - 1);
		const refused = await unguarded(setup, dir, 2);

		const outcome = await setup.sweep([], () => false, refusing(dir));

		expect(
			outcome.goneAside?.map((one) => one.path),
			"gone",
		).toEqual(gone);
		expect(
			outcome.gitWouldntRunAside?.map((one) => one.path),
			"refused",
		).toEqual(refused.slice(0, 1));
		expect(outcome.kept).toEqual([
			{ path: refused[1], why: wontRunBoundKept(GONE_ASIDE_PER_SWEEP) },
		]);
		expect(
			outcome.gitWouldntRun?.map((one) => one.path),
			"still kept for a refusal",
		).toEqual(refused.slice(1));
		expect(existsSync(refused[1] ?? ""), "the one past the number").toBe(true);
		expect(sweepLine(outcome, { end: "ran", ms: 1000 })).toBe(
			`ran in 1 s: took 0 trees, set ${GONE_ASIDE_PER_SWEEP - 1} aside whole whose repository is gone and 1 that pi won't run git in, which frees no room yet, kept 1`,
		);
	});
});
