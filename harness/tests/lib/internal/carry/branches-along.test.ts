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
 * `pushed`, a commit origin holds.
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
	await git(tree, "checkout", "-q", "-b", "topic", "main");
	const head = await commit(tree, "work.txt", "unpushed\n");
	const into = join(folder(made, "scratch"), QUEST, "handover", "kestrel");
	return { origin, home, tree, into, main, side, pushed, head };
}

describe("the other local branches of a carried checkout", () => {
	it("names each where it stood and bundles what its own branch doesn't hold", async () => {
		const { tree, into, main, side, pushed } = await treeOfBranches();

		const others = await branchesAlong(exec, tree, into, "app-1", "topic");

		expect(others).toEqual({
			bundle: "app-1.branches.bundle",
			branches: [
				{ branch: "main", head: main },
				{ branch: "pushed", head: pushed },
				{ branch: "side", head: side },
			],
		});
		expect(
			await git(
				tree,
				"bundle",
				"list-heads",
				join(into, "app-1.branches.bundle"),
			),
			"the bundle holds the branch no remote has, and not the one origin holds",
		).toBe(`${side} refs/heads/side`);
	});

	it("writes no bundle where a remote or its own branch holds every other", async () => {
		const { tree, into, main, pushed } = await treeOfBranches();
		await git(tree, "branch", "-q", "-D", "side");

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
		await git(tree, "branch", "-q", "-D", "side", "pushed", "main");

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

	it("says which stayed where they hold more commits than a carry bundles beside a tree", async () => {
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
		expect(others?.stayed).toBe(
			"1 of its other local branches stayed on the machine it left, since they hold 2 commits its own branch doesn't, more than the 1 a carry bundles beside a tree: side.",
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
			/^1 of its other local branches stayed on the machine it left, since their bundle is \d+ bytes, over the 10 bytes the share carries: side\.$/,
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
			"2 of its other local branches stayed on the machine it left, past the 1 a carry takes beside a tree: pushed, side.",
		);
	});
});

describe("a session's carry of a checkout with other branches", () => {
	it("names them in its done file, sized, and takes an earlier carry's bundle of them out", async () => {
		const { home, tree, into, main, side, pushed } = await treeOfBranches();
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
		]);
		const bundle = others?.bundle ?? "-";
		expect(existsSync(join(into, bundle)), "their bundle is beside it").toBe(
			true,
		);
		expect(
			Object.keys((done?.sizes ?? {}) as Record<string, number>),
			"and sized, so an arrival knows what is owed of it",
		).toContain(bundle);

		await git(tree, "branch", "-q", "-D", "side");
		await carryAway(carrying);

		const again = readHandover(doneFileOf(into, "s-1"));
		expect(again?.trees[0]?.others?.bundle).toBeUndefined();
		expect(
			existsSync(join(into, bundle)),
			"the earlier bundle, which no done file names by now, is gone",
		).toBe(false);
	});
});
