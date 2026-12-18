/**
 * Which of the trees a session holds are named ahead of its carry,
 * through real git (lib/internal/carry/trees-ahead-named.ts): each
 * a landing could cut, by where it lies, its origin, its branch and
 * the commit under its own that a remote holds.
 */

import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { treesNamedAhead } from "../../../../lib/internal/carry/trees-ahead-named.ts";
import { git } from "../../../support/git-fixture.ts";
import {
	bareOrigin,
	cloneAt,
	exec,
	folder,
	removeAll,
	worktreesOf,
} from "./support/machines.ts";
import { TREES } from "./support/room.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/**
 * A home a session runs in, with a checkout of an origin and
 * `count` worktrees of it where the work tool cuts trees, each on a
 * branch with a commit no remote has and a change: the trees, and
 * what names them there.
 */
async function heldIn(count: number) {
	const origin = await bareOrigin(made);
	const home = folder(made, "leaving");
	const checkout = await cloneAt(origin, join(home, "src", "origin"));
	const under = join(home, TREES);
	const { trees } = await worktreesOf(checkout, under, count);
	const main = await git(checkout, "rev-parse", "origin/main");
	const named = (paths: readonly string[]) =>
		treesNamedAhead(exec, paths, { home, trees: under });
	return { origin, home, checkout, under, trees, main, named };
}

describe("a session's trees named ahead of its carry", () => {
	it("are each named by its place within home, its origin, its branch and the commit under its own that origin holds", async () => {
		const { origin, trees, main, named } = await heldIn(2);

		expect(await named(trees)).toEqual(
			[0, 1].map((at) => ({
				path: `~/${TREES}/app-${at}`,
				origin,
				branch: `topic-${at}`,
				needs: [{ commit: main, on: "origin/main" }],
			})),
		);
	}, 60_000);

	it("name a tree with no commit of its own by the head origin holds", async () => {
		const { origin, checkout, under, main, named } = await heldIn(0);
		const tree = join(under, "plain");
		await git(checkout, "worktree", "add", "-q", "-b", "plain", tree);

		expect(await named([tree])).toEqual([
			{
				path: `~/${TREES}/plain`,
				origin,
				branch: "plain",
				needs: [{ commit: main, on: "origin/main" }],
			},
		]);
	}, 60_000);

	it("leave out a tree on no branch, a sparse one, one outside the work tool's trees, a folder within a tree and one that is gone", async () => {
		const { checkout, under, trees, named } = await heldIn(3);
		const [detached = "", sparse = "", whole = ""] = trees;
		await git(detached, "checkout", "-q", "--detach");
		await git(sparse, "sparse-checkout", "set", "--cone", "docs");
		mkdirSync(join(whole, "inside"), { recursive: true });

		const said = await named([
			detached,
			sparse,
			checkout,
			join(whole, "inside"),
			join(under, "gone"),
			whole,
		]);

		expect(said.map((tree) => tree.branch)).toEqual(["topic-2"]);
	}, 60_000);

	it("leave out a tree whose every commit is its own, which no landing could fetch", async () => {
		const { checkout, under, named } = await heldIn(0);
		const tree = join(under, "orphan");
		await git(checkout, "worktree", "add", "-q", "--detach", tree);
		await git(tree, "checkout", "-q", "--orphan", "alone");
		await git(tree, "commit", "-q", "--allow-empty", "-m", "alone");

		expect(await named([tree])).toEqual([]);
	}, 60_000);
});
