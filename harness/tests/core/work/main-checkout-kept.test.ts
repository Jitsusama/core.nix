/**
 * A repository's main checkout, asked about from a tree beside it,
 * against real git.
 *
 * A survey is asked from wherever the asker stands, and a session
 * stands in a linked worktree as often as in the checkout the others
 * hang off. Only git says which of the trees it lists that one is, so
 * the listing and the removal are both performed here: on 16 December
 * a tidy asked from a worktree of a person's own clone listed the
 * clone itself as a tree nothing holds.
 */

import { execFile } from "node:child_process";
import { existsSync, rmSync } from "node:fs";
import { writeFile } from "node:fs/promises";
import { afterEach, describe, expect, it } from "vitest";
import type { Exec } from "../../../lib/core/exec/index.ts";
import { createGitHistory } from "../../../lib/core/work/history.ts";
import { reclaimTrees } from "../../../lib/core/work/reclaim.ts";
import { orphanedTrees } from "../../../lib/core/work/tidy.ts";
import { disposeRepo, freshRepo, git } from "../../support/git-fixture.ts";
import { idleMachine } from "./support/idle-machine.ts";

const exec: Exec = (command, args) =>
	new Promise((done) =>
		execFile(command, [...args], (error, stdout, stderr) =>
			done({
				code:
					error === null ? 0 : typeof error.code === "number" ? error.code : 1,
				stdout: stdout ?? "",
				stderr: stderr ?? "",
			}),
		),
	);

/** `exec`, with every git command asked through it kept in `asked`. */
function watching(): { asked: string[][]; watched: Exec } {
	const asked: string[][] = [];
	return {
		asked,
		watched: (command, args) => {
			if (command === "git") asked.push([...args]);
			return exec(command, args);
		},
	};
}

/** Why the main checkout stays, as a person reads it. */
const HANGS_OFF = "it is the checkout the others hang off";

let dirs: string[] = [];
afterEach(() => {
	for (const dir of dirs) disposeRepo(dir);
	dirs = [];
});

/**
 * A clone on `main`, clean, with two worktrees beside it at branches
 * `main` already holds: where a session stands, and one nothing holds.
 * Beside it and not inside, where they would be untracked files of its.
 */
async function cloneWithTrees(): Promise<{
	main: string;
	stood: string;
	spare: string;
}> {
	const main = await freshRepo("main-checkout");
	dirs.push(main);
	const stood = `${main}-stood`;
	const spare = `${main}-spare`;
	dirs.push(stood, spare);
	await git(main, "worktree", "add", "-q", "-b", "stood", stood);
	await git(main, "worktree", "add", "-q", "-b", "spare", spare);
	return { main, stood, spare };
}

/** The removals of a tree asked of git, among the commands `asked`. */
const removals = (asked: string[][]): string[][] =>
	asked.filter((args) => args.includes("remove"));

idleMachine();

describe("the main checkout, listed from a tree beside it", () => {
	it("is marked as the one the others hang off, and no other is", async () => {
		const { main, stood, spare } = await cloneWithTrees();

		const trees = await createGitHistory({ exec }).worktrees(stood, "main");

		// The main one first, as git lists it, and the rest in git's order.
		expect(trees.map((tree) => [tree.path, tree.main])).toEqual([
			[main, true],
			[spare, undefined],
			[stood, undefined],
		]);
	});

	it("is named first to a caller that keeps trees unasked, and is asked nothing once kept", async () => {
		const { main, stood } = await cloneWithTrees();
		await writeFile(`${main}/notes.txt`, "the person's own, uncommitted");
		const { asked, watched } = watching();

		const trees = await createGitHistory({ exec }).worktrees(stood, "main", {
			kept: (path, listed) => path === listed[0],
			statusExec: watched,
		});

		expect(
			asked.filter((args) => args[args.indexOf("-C") + 1] === main),
			"the statuses asked of the main checkout",
		).toEqual([]);
		expect(trees[0]).toMatchObject({ path: main, main: true });
		expect(trees[0], "nothing says what it holds").not.toHaveProperty("dirty");
	});

	it("is kept by the plan, clean and merged as it is, which offers only the tree nothing holds", async () => {
		const { main, stood, spare } = await cloneWithTrees();

		const plan = orphanedTrees({
			askedFrom: stood,
			worktrees: await createGitHistory({ exec }).worktrees(stood, "main"),
			remembered: [],
		});

		expect(plan.reclaimable).toEqual([{ path: spare, branch: "spare" }]);
		expect(plan.retained).toContainEqual({ path: main, why: HANGS_OFF });
	});

	it("is marked from the main checkout itself too", async () => {
		const { main } = await cloneWithTrees();

		const trees = await createGitHistory({ exec }).worktrees(main, "main");

		expect(trees.filter((tree) => tree.main).map((tree) => tree.path)).toEqual([
			main,
		]);
	});

	it("is no tree of a bare repository, whose first tree is a linked one like the rest", async () => {
		const { main } = await cloneWithTrees();
		const bare = `${main}-bare.git`;
		const first = `${main}-first`;
		const second = `${main}-second`;
		dirs.push(bare, first, second);
		await git(main, "clone", "-q", "--bare", main, bare);
		await git(bare, "worktree", "add", "-q", "-b", "first", first, "main");
		await git(bare, "worktree", "add", "-q", "-b", "second", second, "main");

		const trees = await createGitHistory({ exec }).worktrees(second, "main");

		expect(trees.map((tree) => [tree.path, tree.main])).toEqual([
			[first, undefined],
			[second, undefined],
		]);
		// So the plan weighs the first as it weighs any tree nothing holds.
		const plan = orphanedTrees({
			askedFrom: second,
			worktrees: trees,
			remembered: [],
		});
		expect(plan.reclaimable).toEqual([{ path: first, branch: "first" }]);
	});
});

describe("a checkout whose git folder lies apart from it", () => {
	/** Such a clone, its git folder, and a worktree beside them. */
	async function apart(): Promise<{
		work: string;
		store: string;
		side: string;
	}> {
		const { main } = await cloneWithTrees();
		const work = `${main}-work`;
		const store = `${main}-store.git`;
		const side = `${main}-side`;
		dirs.push(work, store, side);
		await git(main, "clone", "-q", `--separate-git-dir=${store}`, main, work);
		await git(work, "worktree", "add", "-q", "-b", "side", side);
		return { work, store, side };
	}

	it("is not in git's list at all, which names its git folder first, so no plan can offer it", async () => {
		const { work, store, side } = await apart();

		const trees = await createGitHistory({ exec }).worktrees(side, "main");

		expect(trees.map((tree) => [tree.path, tree.main])).toEqual([
			[store, true],
			[side, undefined],
		]);
		const plan = orphanedTrees({
			askedFrom: side,
			worktrees: trees,
			remembered: [],
		});
		expect(plan.reclaimable).toEqual([]);
		expect(plan.retained.map((tree) => tree.path)).not.toContain(work);
	});

	it("is left to git by a reclaim offered it all the same, which calls it no working tree", async () => {
		const { work, side } = await apart();

		const outcome = await reclaimTrees({ exec, mainPath: side }, [
			{ path: work, branch: "main" },
		]);

		expect(outcome.trees).toEqual([
			{
				kind: "refused",
				path: work,
				why: expect.stringContaining("is not a working tree"),
			},
		]);
		expect(existsSync(`${work}/README.md`), "its files are kept").toBe(true);
	});
});

describe("a reclaim offered the main checkout", () => {
	it("refuses it in its own words, asked from a tree beside it, and asks git nothing about it", async () => {
		const { main, stood } = await cloneWithTrees();
		const { asked, watched } = watching();

		const outcome = await reclaimTrees({ exec: watched, mainPath: stood }, [
			{ path: main, branch: "main" },
		]);

		expect(outcome.trees).toEqual([
			{ kind: "refused", path: main, why: HANGS_OFF },
		]);
		// Nothing at all: no guard's refusal and no clock can stand between.
		expect(asked, "what was asked of git").toEqual([]);
	});

	it("refuses it asked from the main checkout itself", async () => {
		const { main } = await cloneWithTrees();
		const { asked, watched } = watching();

		const outcome = await reclaimTrees({ exec: watched, mainPath: main }, [
			{ path: main, branch: "main" },
		]);

		expect(outcome.trees).toEqual([
			{ kind: "refused", path: main, why: HANGS_OFF },
		]);
		expect(removals(asked)).toEqual([]);
	});

	it("takes back a tree whose folder went by its turn, as git clears its entry", async () => {
		const { main, stood, spare } = await cloneWithTrees();
		rmSync(spare, { recursive: true });

		const outcome = await reclaimTrees({ exec, mainPath: stood }, [
			{ path: spare, branch: "spare" },
		]);

		expect(outcome.trees).toEqual([
			{ kind: "reclaimed", path: spare, branch: "spare" },
		]);
		expect(await git(main, "worktree", "list")).not.toContain(spare);
	});

	it("doesn't call a tree inside the clone the main checkout once its own `.git` has gone", async () => {
		const { main, stood } = await cloneWithTrees();
		const inside = `${main}/.wt/inside`;
		await git(main, "worktree", "add", "-q", "-b", "inside", inside);
		rmSync(`${inside}/.git`);

		const outcome = await reclaimTrees({ exec, mainPath: stood }, [
			{ path: inside, branch: "inside" },
		]);

		// Git's own words for what is wrong with it, as before.
		expect(outcome.trees).toEqual([
			{
				kind: "refused",
				path: inside,
				why: expect.not.stringContaining(HANGS_OFF),
			},
		]);
	});

	it("carries on to the tree behind it", async () => {
		const { main, stood, spare } = await cloneWithTrees();

		const outcome = await reclaimTrees({ exec, mainPath: stood }, [
			{ path: main, branch: "main" },
			{ path: spare, branch: "spare" },
		]);

		expect(outcome.trees).toEqual([
			{ kind: "refused", path: main, why: HANGS_OFF },
			{ kind: "reclaimed", path: spare, branch: "spare" },
		]);
		expect(existsSync(spare), `${spare} is reclaimed`).toBe(false);
	});
});
