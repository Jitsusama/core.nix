/**
 * An arrival that finds its trees cut ahead of its carry, through
 * real git (lib/internal/carry/trees-ahead-mark.ts, arrive-tree.ts):
 * each is taken up where it stands, with no worktree cut and nothing
 * fetched, and stands as its carry left it; and what an arrival does
 * with one that lacks files, holds a stranger's, is being taken away,
 * or whose changes don't apply.
 */

import { existsSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as later } from "node:timers/promises";
import { afterEach, describe, expect, it } from "vitest";
import type { Exec } from "../../../../lib/core/exec/index.ts";
import { standsAhead } from "../../../../lib/internal/carry/trees-ahead-mark.ts";
import { git } from "../../../support/git-fixture.ts";
import {
	cuttingAhead,
	namedAhead,
	standingAhead,
} from "./support/cut-ahead.ts";
import { bareOrigin, exec, removeAll } from "./support/machines.ts";
import { TREES } from "./support/room.ts";
import {
	saidOfTree,
	standing,
	worktreesCarried,
} from "./support/worktrees-carried.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const { carriedWorktrees, arrivingHome, arriveAt } = worktreesCarried(made);

/**
 * A session's `count` worktrees carried from one home, and the home
 * it arrives in with every one of them cut ahead there.
 */
async function cutAheadOf(count: number) {
	const origin = await bareOrigin(made);
	const carried = await carriedWorktrees(origin, count);
	const { home, checkout } = await arrivingHome(origin);
	const { cut } = cuttingAhead(made, home, carried.from);
	const lines = await cut(namedAhead(carried.handed));
	expect(lines.map((line) => line.did)).toEqual(
		carried.handed.map(() => "cut"),
	);
	return { ...carried, home, checkout };
}

/** An exec that keeps the words of every git that cuts a worktree, clones or fetches. */
function making() {
	const made: string[] = [];
	const through: Exec = (command, args) => {
		const cuts = args.includes("worktree") && args.includes("add");
		if (cuts || args.includes("fetch") || args.includes("clone")) {
			made.push(args.join(" "));
		}
		return exec(command, args);
	};
	return { through, made };
}

/**
 * An exec that holds the first git run in the tree `held` until one
 * has checked the tree `other` out on its branch, and says which
 * came first: that, or the few seconds it waits at most.
 */
function holdingUntilSettled(held: string, other: string) {
	let settled = () => {};
	const checkedOut = new Promise<"the other tree settled">((resolve) => {
		settled = () => resolve("the other tree settled");
	});
	let first: Promise<string> | undefined;
	const through: Exec = async (command, args) => {
		if (args.includes(held) && first === undefined) {
			first = Promise.race([
				checkedOut,
				later(5000, "nothing else went meanwhile", { ref: false }),
			]);
			await first;
		}
		const ran = await exec(command, args);
		if (args.includes(other) && args.includes("checkout")) settled();
		return ran;
	};
	return { through, released: () => first };
}

/**
 * An exec that keeps, for each git `marks` names, how many gits
 * naming the tree `beside` were going as it began, and holds the
 * first git naming `beside` a moment so that one let through too
 * soon would meet it.
 */
function meeting(beside: string, marks: (args: readonly string[]) => boolean) {
	const going = new Set<readonly string[]>();
	const met: number[] = [];
	let held = false;
	const through: Exec = async (command, args) => {
		if (marks(args)) {
			met.push([...going].filter((one) => one.includes(beside)).length);
		}
		going.add(args);
		try {
			if (args.includes(beside) && !held) {
				held = true;
				await later(300);
			}
			return await exec(command, args);
		} finally {
			going.delete(args);
		}
	};
	return { through, met };
}

/** The folder git keeps for the worktree `name` of `checkout`. */
const entryOf = (checkout: string, name: string) =>
	join(checkout, ".git", "worktrees", name);

describe("an arrival whose trees stand cut ahead of its carry", () => {
	it("takes each up where it stands, cutting no worktree and fetching nothing, as its carry left it", async () => {
		const { from, heads, home, checkout } = await cutAheadOf(3);
		const { through, made: gits } = making();

		const arrived = await arriveAt(home, from, through);

		expect(gits, "worktrees cut, clones and fetches").toEqual([]);
		expect(arrived.whole, "everything came").toBe(true);
		expect(arrived.trees.map((line) => `${line.did} ${line.path}`)).toEqual(
			heads.map((_, at) => `cloned ${join(home, TREES, `app-${at}`)}`),
		);
		for (const [at, head] of heads.entries()) {
			expect(await standing(home, `app-${at}`), `tree ${at}`).toEqual({
				common: join(checkout, ".git"),
				branch: `topic-${at}`,
				head,
				changed: `changed in ${at}\n`,
			});
			// The file itself: on its branch a tree reads as unmarked with it too.
			expect(
				existsSync(join(entryOf(checkout, `app-${at}`), "carry-ahead")),
				`the mark of tree ${at}`,
			).toBe(false);
		}
		// What changed is what its carry brought, and nothing the cut left.
		expect(await git(join(home, TREES, "app-2"), "status", "--porcelain")).toBe(
			"M README.md",
		);
	}, 60_000);

	it("takes each up beside the others, waiting out no tree's turn", async () => {
		const { from, heads, home } = await cutAheadOf(2);
		const { through, released } = holdingUntilSettled(
			join(home, TREES, "app-0"),
			join(home, TREES, "app-1"),
		);

		const arrived = await arriveAt(home, from, through);

		expect(await released(), "what the first tree's git waited out").toBe(
			"the other tree settled",
		);
		expect(arrived.whole, "everything came").toBe(true);
		expect((await standing(home, "app-0")).head).toBe(heads[0]);
		expect((await standing(home, "app-1")).head).toBe(heads[1]);
	}, 60_000);

	it("cuts no tree while one cut ahead is taken up or given its commits", async () => {
		const origin = await bareOrigin(made);
		const { from, heads, handed } = await carriedWorktrees(origin, 3);
		const { home } = await arrivingHome(origin);
		await cuttingAhead(made, home, from).cut(namedAhead(handed).slice(0, 1));
		const { through, met } = meeting(
			join(home, TREES, "app-0"),
			(args) => args.includes("worktree") && args.includes("add"),
		);

		const arrived = await arriveAt(home, from, through);

		expect(
			met,
			"gits in the tree cut ahead, as each of the two was cut",
		).toEqual([0, 0]);
		expect(arrived.whole, "everything came").toBe(true);
		expect((await standing(home, "app-0")).head).toBe(heads[0]);
	}, 60_000);

	it("takes one that brings other branches up in a turn of its own", async () => {
		const { from, heads, home } = await cutAheadOf(2);
		saidOfTree(from, 1, { others: { branches: [] } });
		const plain = join(home, TREES, "app-0");
		const { through, met } = meeting(plain, (args) =>
			args.includes(join(home, TREES, "app-1")),
		);

		const arrived = await arriveAt(home, from, through);

		expect(arrived.whole, "everything came").toBe(true);
		expect(
			met.length,
			"gits in the tree that brings other branches",
		).toBeGreaterThan(4);
		expect(
			met.filter((beside) => beside > 0),
			"those of them that began while a git went in the other tree",
		).toEqual([]);
		expect((await standing(home, "app-0")).head).toBe(heads[0]);
		expect((await standing(home, "app-1")).head).toBe(heads[1]);
	}, 60_000);

	it("takes up those cut ahead and makes the others, where only some were", async () => {
		const origin = await bareOrigin(made);
		const { from, heads, handed } = await carriedWorktrees(origin, 3);
		const { home, checkout } = await arrivingHome(origin);
		await cuttingAhead(made, home, from).cut(namedAhead(handed).slice(1, 2));
		const { through, made: gits } = making();

		const arrived = await arriveAt(home, from, through);

		expect(arrived.whole, "everything came").toBe(true);
		expect(
			gits.filter((words) => words.includes("worktree add")).length,
			"worktrees cut",
		).toBe(2);
		for (const [at, head] of heads.entries()) {
			expect(await standing(home, `app-${at}`), `tree ${at}`).toEqual({
				common: join(checkout, ".git"),
				branch: `topic-${at}`,
				head,
				changed: `changed in ${at}\n`,
			});
		}
	}, 60_000);

	it("writes again the files one lacks, and takes it up", async () => {
		const { from, heads, home, checkout } = await cutAheadOf(2);
		rmSync(join(home, TREES, "app-1", "README.md"));
		rmSync(join(home, TREES, "app-0", "README.md"));

		const arrived = await arriveAt(home, from);

		expect(arrived.whole, "everything came").toBe(true);
		expect(await standing(home, "app-1")).toEqual({
			common: join(checkout, ".git"),
			branch: "topic-1",
			head: heads[1],
			changed: "changed in 1\n",
		});
	}, 60_000);

	it("refuses one that holds a file no carry brought and leaves it as it is, unmarked, the others standing", async () => {
		const { from, heads, home, checkout } = await cutAheadOf(3);
		const tree = join(home, TREES, "app-1");
		const cutAt = (await standingAhead(home, "app-1")).head;
		writeFileSync(join(tree, "stray.txt"), "somebody's\n");

		const arrived = await arriveAt(home, from);

		expect(arrived.whole, "a refused tree isn't whole").toBe(false);
		expect(arrived.trees.map((line) => line.did)).toEqual([
			"cloned",
			"refused",
			"cloned",
		]);
		expect(arrived.trees[1]?.why).toBe(
			"The tree cut ahead of it there holds what no carry brought (stray.txt), so nothing is written over it: it stands there unmarked, to be read and taken out by hand before arriving again.",
		);
		expect(await standingAhead(home, "app-1")).toEqual({
			branch: "none",
			head: cutAt,
			changed: "?? stray.txt",
		});
		expect(standsAhead(tree, home)).toBeUndefined();
		expect(await git(checkout, "branch", "--list", "topic-1")).toBe("");
		expect((await standing(home, "app-2")).head).toBe(heads[2]);
	}, 60_000);

	it("takes out the one whose changes don't apply, and its branch, as it does one it cut", async () => {
		const { from, handed, home, checkout } = await cutAheadOf(2);
		writeFileSync(join(from, handed[1]?.patch ?? "none"), "no patch at all\n");

		const arrived = await arriveAt(home, from);

		expect(arrived.trees.map((line) => line.did)).toEqual([
			"cloned",
			"refused",
		]);
		expect(arrived.trees[1]?.why).toMatch(/^Its changes didn't apply/);
		expect(existsSync(join(home, TREES, "app-1")), "the refused tree").toBe(
			false,
		);
		expect(existsSync(entryOf(checkout, "app-1")), "git's entry for it").toBe(
			false,
		);
		expect(await git(checkout, "branch", "--list", "topic-1")).toBe("");
	}, 60_000);

	it("refuses one whose branch a tree here has checked out since, in the words of a tree it would cut, and leaves it marked", async () => {
		const { from, home, checkout } = await cutAheadOf(2);
		await git(checkout, "checkout", "-q", "-b", "topic-1");

		const arrived = await arriveAt(home, from);

		expect(arrived.trees.map((line) => line.did)).toEqual([
			"cloned",
			"refused",
		]);
		expect(arrived.trees[1]?.why).toContain("topic-1");
		expect(arrived.trees[1]?.why).toContain(checkout);
		expect(
			standsAhead(join(home, TREES, "app-1"), home)?.cut,
			"it still stands cut ahead",
		).toBe((await standingAhead(home, "app-1")).head);
	}, 60_000);

	it("makes its own tree where the one cut ahead was being taken away and never went", async () => {
		const { from, heads, home, checkout } = await cutAheadOf(2);
		const entry = entryOf(checkout, "app-1");
		// As a taking away that was stopped leaves it: claimed, and standing.
		renameSync(join(entry, "carry-ahead"), join(entry, "carry-ahead.going"));

		const arrived = await arriveAt(home, from);

		expect(arrived.whole, "everything came").toBe(true);
		expect(await standing(home, "app-1")).toEqual({
			common: join(checkout, ".git"),
			branch: "topic-1",
			head: heads[1],
			changed: "changed in 1\n",
		});
	}, 60_000);
});

describe("a tree's mark of being cut ahead", () => {
	it("counts no more once the tree stands at another commit than it was cut at", async () => {
		const { home, checkout } = await cutAheadOf(1);
		const tree = join(home, TREES, "app-0");
		expect(standsAhead(tree, home)?.cut).toBe(
			await git(checkout, "rev-parse", "origin/main"),
		);
		await git(tree, "commit", "-q", "--allow-empty", "-m", "somebody's");

		expect(standsAhead(tree, home)).toBeUndefined();
	}, 60_000);

	it("is read for no path outside a checkout the fence guards, and none that is no tree", async () => {
		const { home } = await cutAheadOf(1);

		expect(standsAhead(join(home, TREES, "app-9"), home)).toBeUndefined();
		expect(standsAhead(join(home, "src", "origin"), home)).toBeUndefined();
	}, 60_000);
});
