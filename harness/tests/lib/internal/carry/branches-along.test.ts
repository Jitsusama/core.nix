/**
 * The other local branches of a carried checkout, as its carry takes
 * them, through real git: a fake exec would answer whatever it was
 * told and prove nothing about a bundle.
 */

import { existsSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	BOUNDS,
	branchesAlong,
} from "../../../../lib/internal/carry/branches-along.ts";
import { carryAway } from "../../../../lib/internal/carry/carry-away.ts";
import {
	doneFileOf,
	readHandover,
} from "../../../../lib/internal/carry/handover.ts";
import { git } from "../../../support/git-fixture.ts";
import { QUEST } from "./support/arriving.ts";
import {
	bareOrigin,
	cloneAt,
	commit,
	exec,
	folder,
	removeAll,
} from "./support/machines.ts";

/** Each folder a case made, removed once it ends. */
const made: string[] = [];
afterEach(() => removeAll(made));

/**
 * A clone at `~/src/app` on `topic`, a commit ahead of main, with two
 * more branches cut from main: `side`, two commits no remote has, and
 * `pushed`, a commit origin holds; and `stacked`, cut from `pushed`,
 * a commit no remote has on one the tree's own branch lacks.
 */
async function treeOfBranches() {
	const origin = await bareOrigin(made);
	const home = folder(made, "home");
	const tree = await cloneAt(origin, join(home, "src", "app"));
	const main = await git(tree, "rev-parse", "HEAD");
	await git(tree, "checkout", "-q", "-b", "side");
	await commit(tree, "side.txt", "one\n");
	const side = await commit(tree, "side-more.txt", "two\n");
	await git(tree, "checkout", "-q", "-b", "pushed", "main");
	const pushed = await commit(tree, "pushed.txt", "sent\n");
	await git(tree, "push", "-q", "origin", "pushed");
	await git(tree, "checkout", "-q", "-b", "stacked");
	const stacked = await commit(tree, "stacked.txt", "on top\n");
	await git(tree, "checkout", "-q", "-b", "topic", "main");
	const head = await commit(tree, "work.txt", "unpushed\n");
	const into = join(folder(made, "scratch"), QUEST, "handover", "kestrel");
	return { origin, home, tree, into, main, side, pushed, stacked, head };
}

describe("the other local branches of a carried checkout", () => {
	it("names each where it stood and bundles what its own branch doesn't hold", async () => {
		const { origin, tree, into, main, side, pushed, stacked } =
			await treeOfBranches();

		const others = await branchesAlong(exec, tree, into, "app-1", "topic");

		expect(others).toEqual({
			bundle: "app-1.branches.bundle",
			branches: [
				{ branch: "main", head: main },
				{ branch: "pushed", head: pushed },
				{ branch: "side", head: side },
				{ branch: "stacked", head: stacked },
			],
		});
		const bundle = join(into, "app-1.branches.bundle");
		expect(
			await git(tree, "bundle", "list-heads", bundle),
			"the bundle holds the branches no remote has, and not the one origin holds",
		).toBe(`${side} refs/heads/side\n${stacked} refs/heads/stacked`);
		// A room's store may lack what origin took since it was cloned, so
		// the bundle must stand on nothing but what the tree's own branch holds.
		const lacking = join(folder(made, "lacking"), "app");
		await git(
			folder(made, "cloning"),
			...["clone", "-q", "--single-branch", "--branch", "main"],
			origin,
			lacking,
		);
		await git(lacking, "bundle", "verify", "-q", bundle);
		await git(lacking, "fetch", "-q", bundle, "refs/heads/stacked");
		expect(
			await git(lacking, "rev-parse", "FETCH_HEAD"),
			"taken where origin's own branch never came",
		).toBe(stacked);
	});

	it("leaves out the branch a linked worktree of the checkout is on, which is that tree's to carry", async () => {
		const { tree, into, home } = await treeOfBranches();
		const cut = join(home, "src", "cut");
		await git(tree, "worktree", "add", "-q", "-b", "cut", cut, "side");

		const others = await branchesAlong(exec, tree, into, "app-1", "topic");

		expect(others?.branches.map(({ branch }) => branch)).toEqual([
			"main",
			"pushed",
			"side",
			"stacked",
		]);
		expect(others, "and it is not said stayed").not.toHaveProperty("stayed");
	});

	it("bundles a branch only a remote other than origin holds, since an arrival is given origin alone", async () => {
		const { tree, into } = await treeOfBranches();
		const fork = join(folder(made, "fork"), "fork.git");
		await git(folder(made, "forking"), "init", "-q", "--bare", fork);
		await git(tree, "remote", "add", "fork", fork);
		await git(tree, "checkout", "-q", "-b", "forked", "main");
		const forked = await commit(tree, "forked.txt", "sent elsewhere\n");
		await git(tree, "push", "-q", "fork", "forked");
		await git(tree, "fetch", "-q", "fork");
		await git(tree, "checkout", "-q", "topic");

		const others = await branchesAlong(exec, tree, into, "app-1", "topic");

		expect(
			await git(
				tree,
				"bundle",
				"list-heads",
				join(into, others?.bundle ?? "-"),
			),
		).toContain(`${forked} refs/heads/forked`);
	});

	it("writes no bundle where a remote or its own branch holds every other", async () => {
		const { tree, into, main, pushed } = await treeOfBranches();
		await git(tree, "branch", "-q", "-D", "side", "stacked");

		const others = await branchesAlong(exec, tree, into, "app-1", "topic");

		expect(others).toEqual({
			branches: [
				{ branch: "main", head: main },
				{ branch: "pushed", head: pushed },
			],
		});
		expect(existsSync(into), "nothing is written for them").toBe(false);
	});

	it("names none for a tree with no other branch", async () => {
		const { tree, into } = await treeOfBranches();
		await git(tree, "branch", "-q", "-D", "side", "pushed", "main", "stacked");

		expect(
			await branchesAlong(exec, tree, into, "app-1", "topic"),
		).toBeUndefined();
	});

	it("names none for a tree cut from a checkout, whose other branches are that checkout's", async () => {
		const { tree, into, home } = await treeOfBranches();
		const cut = join(home, "src", "cut");
		await git(tree, "worktree", "add", "-q", "-b", "cut", cut, "main");

		expect(
			await branchesAlong(exec, cut, into, "cut-1", "cut"),
		).toBeUndefined();
	});

	it("sends the branches holding the fewest where together they hold more commits than a carry bundles, and says which stayed", async () => {
		const { tree, into, main, side, pushed } = await treeOfBranches();

		const others = await branchesAlong(exec, tree, into, "app-1", "topic", {
			...BOUNDS,
			commits: 2,
		});

		expect(others?.branches, "all but the one that didn't fit").toEqual([
			{ branch: "main", head: main },
			{ branch: "pushed", head: pushed },
			{ branch: "side", head: side },
		]);
		expect(
			await git(
				tree,
				"bundle",
				"list-heads",
				join(into, others?.bundle ?? "-"),
			),
		).toBe(`${side} refs/heads/side`);
		expect(others?.stayed).toBe(
			'1 of its other local branches stayed on the machine it left, since with them its other branches hold 4 commits its own branch doesn\'t, more than the 2 a carry bundles beside a tree, and these hold the most: "stacked".',
		);
	});

	it("keeps here every branch that needs a bundle where none fits, and writes none", async () => {
		const { tree, into, main, pushed } = await treeOfBranches();

		const others = await branchesAlong(exec, tree, into, "app-1", "topic", {
			...BOUNDS,
			commits: 1,
		});

		expect(others?.branches, "those that need no bundle still go").toEqual([
			{ branch: "main", head: main },
			{ branch: "pushed", head: pushed },
		]);
		expect(others?.bundle, "and no bundle is named").toBeUndefined();
		expect(others?.stayed).toMatch(
			/and these hold the most: "side", "stacked"\.$/,
		);
		expect(existsSync(into), "nothing is written for them").toBe(false);
	});

	it("names only those its own branch holds where they hold more commits origin doesn't than a carry walks", async () => {
		const { tree, into, main } = await treeOfBranches();

		const others = await branchesAlong(exec, tree, into, "app-1", "topic", {
			...BOUNDS,
			walked: 1,
		});

		expect(others?.branches).toEqual([{ branch: "main", head: main }]);
		expect(others?.bundle, "and no bundle is named").toBeUndefined();
		expect(others?.stayed).toBe(
			'3 of its other local branches stayed on the machine it left, since they hold more than the 1 commits origin doesn\'t that a carry walks: "pushed", "side", "stacked".',
		);
		expect(existsSync(into), "nothing is written for them").toBe(false);
	});

	it("takes out a bundle the share wouldn't carry and says its branches stayed", async () => {
		const { tree, into } = await treeOfBranches();

		const others = await branchesAlong(exec, tree, into, "app-1", "topic", {
			...BOUNDS,
			largest: 10,
		});

		expect(others?.bundle).toBeUndefined();
		expect(others?.stayed).toMatch(
			/^2 of its other local branches stayed on the machine it left, since their bundle is \d+ bytes, over the 10 bytes the share carries: "side", "stacked"\.$/,
		);
		expect(readdirSync(into), "the bundle is taken out again").toEqual([]);
	});

	it("counts the branches past the most it reads, and names the first of them", async () => {
		const { tree, into, main } = await treeOfBranches();

		const others = await branchesAlong(exec, tree, into, "app-1", "topic", {
			...BOUNDS,
			branches: 1,
		});

		expect(others?.branches).toEqual([{ branch: "main", head: main }]);
		expect(others?.stayed).toBe(
			'3 of its other local branches stayed on the machine it left, past the 1 a carry takes beside a tree: "pushed", "side", "stacked".',
		);
	});
});

describe("a session's carry of a checkout with other branches", () => {
	it("names them in its done file, sized, and takes an earlier carry's bundle of them out", async () => {
		const { home, tree, into, main, side, pushed, stacked } =
			await treeOfBranches();
		const carrying = {
			exec,
			into,
			home,
			quest: QUEST,
			session: { id: "s-1", cwd: tree },
			trees: [tree],
		};

		await carryAway(carrying);

		const done = readHandover(doneFileOf(into, "s-1"));
		const others = done?.trees[0]?.others;
		expect(others?.branches).toEqual([
			{ branch: "main", head: main },
			{ branch: "pushed", head: pushed },
			{ branch: "side", head: side },
			{ branch: "stacked", head: stacked },
		]);
		const bundle = others?.bundle ?? "-";
		expect(existsSync(join(into, bundle)), "their bundle is beside it").toBe(
			true,
		);
		expect(
			Object.keys((done?.sizes ?? {}) as Record<string, number>),
			"and sized, so an arrival knows what is owed of it",
		).toContain(bundle);

		await git(tree, "branch", "-q", "-D", "side", "stacked");
		await carryAway(carrying);

		const again = readHandover(doneFileOf(into, "s-1"));
		expect(again?.trees[0]?.others?.bundle).toBeUndefined();
		expect(
			existsSync(join(into, bundle)),
			"the earlier bundle, which no done file names by now, is gone",
		).toBe(false);
	});
});
