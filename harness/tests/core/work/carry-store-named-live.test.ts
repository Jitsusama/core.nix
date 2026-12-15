/**
 * What a store is asked, to name what a bundle needs, through real git.
 *
 * A tree that views a remote's branches has its store asked which of
 * the branches it views holds each commit its bundle leaves out. Asked
 * of every one of them, git walks each branch's history: a store of
 * 9656 branches took 58 seconds to name one commit on 15 December,
 * and a session leaving its machine waited that long for each. The
 * answer is nearly always the branch the store is on, or one standing
 * at the commit, and git says either without a walk of the rest. So
 * the cases here keep what the store is asked, beside what it names.
 */

import { describe, expect, it } from "vitest";
import { bundleTree } from "../../../lib/core/work/carry.ts";
import { git } from "../../support/git-fixture.ts";
import { borrowing, commit, exec, folder } from "./support/borrowed-tree.ts";

/** Real git, keeping each ask of which refs hold a commit. */
function kept() {
	const asks: (readonly string[])[] = [];
	const through = (command: string, args: readonly string[]) => {
		if (args.some((arg) => arg.startsWith("--contains="))) asks.push(args);
		return exec(command, args);
	};
	return { asks, through };
}

/** Those of `asks` put of each of `branches` at once. */
const ofEach = (
	asks: readonly (readonly string[])[],
	...branches: readonly string[]
): (readonly string[])[] =>
	asks.filter((args) =>
		branches.every((branch) => args.includes(`refs/heads/${branch}`)),
	);

describe("naming what a bundle needs by its machine's store", () => {
	it("asks of the store's own branch, and of what stands at the need, where that branch holds it", async () => {
		const { store, tree, main } = await borrowing();
		const second = await git(tree, "rev-parse", `${main}~1`);
		await git(tree, "update-ref", "refs/remotes/origin/main", main);
		await git(tree, "update-ref", "refs/remotes/origin/other", second);
		await commit(tree, "work");
		const { asks, through } = kept();

		const outcome = await bundleTree(
			through,
			tree,
			folder("handover"),
			"topic-tree",
			store,
		);

		expect(outcome, "the store's own branch names the need").toMatchObject({
			kind: "bundled",
			carried: { commits: 1, needs: [{ commit: main, on: "origin/main" }] },
		});
		expect(
			ofEach(asks, "main", "other"),
			"no ask walks every branch its tree views",
		).toEqual([]);
	});

	it("asks no more where a branch stands at a need the store's own doesn't hold", async () => {
		const { lender, store, tree, main } = await borrowing();
		await git(lender, "checkout", "-q", "-b", "side");
		const side = await commit(lender, "side");
		await git(lender, "checkout", "-q", "main");
		await git(tree, "reset", "-q", "--hard", side);
		await git(tree, "update-ref", "refs/remotes/origin/main", main);
		await git(tree, "update-ref", "refs/remotes/origin/side", side);
		await commit(tree, "work");
		const { asks, through } = kept();

		const outcome = await bundleTree(
			through,
			tree,
			folder("handover"),
			"topic-tree",
			store,
		);

		expect(outcome, "the branch standing there names the need").toMatchObject({
			kind: "bundled",
			carried: { commits: 1, needs: [{ commit: side, on: "origin/side" }] },
		});
		expect(
			ofEach(asks, "main", "side"),
			"no ask walks every branch its tree views",
		).toEqual([]);
	});

	// A pin: where neither says, every branch is walked once, as before.
	it("asks of every branch its tree views where neither names the need", async () => {
		const { lender, store, tree, main } = await borrowing();
		await git(lender, "checkout", "-q", "-b", "side");
		const first = await commit(lender, "side");
		const ahead = await commit(lender, "ahead");
		await git(lender, "checkout", "-q", "main");
		await git(tree, "reset", "-q", "--hard", first);
		await git(tree, "update-ref", "refs/remotes/origin/main", main);
		await git(tree, "update-ref", "refs/remotes/origin/side", ahead);
		await commit(tree, "work");
		const { asks, through } = kept();

		const outcome = await bundleTree(
			through,
			tree,
			folder("handover"),
			"topic-tree",
			store,
		);

		expect(outcome, "the branch that moved past it names it").toMatchObject({
			kind: "bundled",
			carried: { commits: 1, needs: [{ commit: first, on: "origin/side" }] },
		});
		expect(
			ofEach(asks, "main", "side"),
			"every branch its tree views is walked once",
		).toHaveLength(1);
	});
});
