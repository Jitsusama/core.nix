/**
 * The mark of a tree cut ahead, where two meet on it
 * (lib/internal/carry/trees-ahead-mark.ts), through real git: which
 * marked trees an arrival makes beside the others, a second taking
 * away that finds a tree going, an arrival whose tree is taken away
 * under it, and the trees an arrival has taken out to make its own.
 */

import { existsSync, renameSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { Exec } from "../../../../lib/core/exec/index.ts";
import type { HandedTree } from "../../../../lib/internal/carry/handover.ts";
import {
	aheadTakenOut,
	besideWithAhead,
	standsAhead,
	takenUpAhead,
} from "../../../../lib/internal/carry/trees-ahead-mark.ts";
import { git } from "../../../support/git-fixture.ts";
import { cuttingAhead, namedAhead } from "./support/cut-ahead.ts";
import { bareOrigin, exec, removeAll } from "./support/machines.ts";
import { TREES } from "./support/room.ts";
import { standing, worktreesCarried } from "./support/worktrees-carried.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const { carriedWorktrees, arrivingHome, arriveAt } = worktreesCarried(made);

/** A session's `count` worktrees carried, each cut ahead in the home it arrives in. */
async function cutAheadOf(count: number) {
	const origin = await bareOrigin(made);
	const carried = await carriedWorktrees(origin, count);
	const { home, checkout } = await arrivingHome(origin);
	const { cut } = cuttingAhead(made, home, carried.from);
	await cut(namedAhead(carried.handed));
	const here = { home, trees: join(home, TREES) };
	/** The tree `at`, as its done file names it, and where it stands here. */
	const tree = (at: number) => {
		const handed = carried.handed[at] as HandedTree;
		return { handed, path: join(home, TREES, `app-${at}`) };
	};
	return { ...carried, home, checkout, here, tree };
}

/** The mark of the worktree `name` of `checkout`, under the name it bears while `going` or not. */
const markOf = (checkout: string, name: string, going = false) =>
	join(
		checkout,
		".git",
		"worktrees",
		name,
		going ? "carry-ahead.going" : "carry-ahead",
	);

describe("the trees cut ahead that an arrival makes beside the others", () => {
	it("are those of the shape that is cut beside: none that brings a sparse checkout or other branches, or whose branch meets another's", async () => {
		const { handed, here } = await cutAheadOf(4);
		const [plain, sparse, others, clashing] = handed as [
			HandedTree,
			HandedTree,
			HandedTree,
			HandedTree,
		];
		const trees: HandedTree[] = [
			plain,
			{ ...sparse, sparse: { cone: true, patterns: ["docs"] } },
			{ ...others, others: { branches: [] } },
			// A branch within another's name: git keeps the two in one folder.
			{ ...clashing, branch: `${plain.branch}/more` },
		];

		const beside = besideWithAhead(new Set(), trees, here);

		expect([...beside].map((tree) => tree.path)).toEqual([]);
		expect(
			[...besideWithAhead(new Set(), trees.slice(0, 3), here)].map(
				(tree) => tree.path,
			),
			"the plain one, once no branch meets its own",
		).toEqual([plain.path]);
	}, 60_000);
});

describe("a tree cut ahead that two would take", () => {
	it("stays going, as it was found, where a second taking away can't take it out", async () => {
		const { home, checkout, tree } = await cutAheadOf(1);
		const { path } = tree(0);
		const stands = standsAhead(path, home);
		if (stands === undefined) throw new Error("the tree bears no mark");
		// The first to take it: claimed, and its removal still under way.
		renameSync(markOf(checkout, "app-0"), markOf(checkout, "app-0", true));
		writeFileSync(join(path, "stray.txt"), "written as it is taken out\n");

		const out = await aheadTakenOut(exec, stands, path);

		expect(out).toMatchObject({
			stays: expect.stringContaining("contains modified or untracked files"),
		});
		expect(
			existsSync(markOf(checkout, "app-0", true)),
			"the mark of a tree being taken away",
		).toBe(true);
		expect(
			existsSync(markOf(checkout, "app-0")),
			"the mark of a tree that stands whole",
		).toBe(false);
	}, 60_000);

	it("is made by its arrival where a taking away took it from under the arrival as it was taken up", async () => {
		const { from, heads, home, checkout, tree } = await cutAheadOf(2);
		const { path } = tree(1);
		const stands = standsAhead(path, home);
		if (stands === undefined) throw new Error("the tree bears no mark");
		let taken: unknown;
		// Taken away once the arrival has read the mark and before it takes it.
		const through: Exec = async (command, args) => {
			if (
				taken === undefined &&
				args.includes(path) &&
				args.includes("--git-common-dir")
			) {
				taken = await aheadTakenOut(exec, stands, path);
			}
			return exec(command, args);
		};

		const arrived = await arriveAt(home, from, through);

		expect(taken, "what the taking away answered").toBe("gone");
		expect(arrived.whole, "everything came").toBe(true);
		expect(await standing(home, "app-1")).toEqual({
			common: join(checkout, ".git"),
			branch: "topic-1",
			head: heads[1],
			changed: "changed in 1\n",
		});
	}, 60_000);
});

describe("a tree cut ahead that its arrival makes anew", () => {
	it("is taken out where the carried tree brings a sparse checkout", async () => {
		const { checkout, here, tree } = await cutAheadOf(1);
		const { handed, path } = tree(0);

		const taken = await takenUpAhead(
			exec,
			{ ...handed, sparse: { cone: true, patterns: ["docs"] } },
			path,
			here,
		);

		expect(taken, "nothing stands there, so it is made as any is").toBe(
			undefined,
		);
		expect(existsSync(path), "the tree cut whole").toBe(false);
		expect(
			await git(checkout, "worktree", "list", "--porcelain"),
		).not.toContain("app-0");
	}, 60_000);

	it("is taken out for a checkout of the session's own whose branch a tree here holds, and refused for any other", async () => {
		const { checkout, here, tree } = await cutAheadOf(2);
		await git(checkout, "checkout", "-q", "-b", "topic-0");
		const own = tree(0);
		const other = tree(1);
		await git(checkout, "branch", "topic-1");
		await git(
			checkout,
			"worktree",
			"add",
			"-q",
			join(here.home, "held"),
			"topic-1",
		);

		const mine = await takenUpAhead(
			exec,
			{ ...own.handed, own: true },
			own.path,
			here,
		);
		const theirs = await takenUpAhead(exec, other.handed, other.path, here);

		expect(mine, "made apart, as a session's own checkout is").toBe(undefined);
		expect(existsSync(own.path), "the tree cut ahead for its own").toBe(false);
		expect(theirs).toMatchObject({
			why: expect.stringContaining("Its branch topic-1 is checked out at"),
		});
		expect(
			standsAhead(other.path, here.home)?.cut,
			"the other still stands cut ahead",
		).toBeDefined();
	}, 60_000);
});
