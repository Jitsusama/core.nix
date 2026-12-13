/**
 * Bundling a tree that borrows its history, at ends no case held.
 *
 * Each case here is one a faults run over the bundling found unheld:
 * a line of it could change and every other case still pass. They
 * are made as their neighbours in `carry-borrowed-live.test.ts` are,
 * with a store, a tree that borrows its objects and real git, which
 * a stand-in stops at one question where a case needs it to.
 */

import { existsSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { bundleTree } from "../../../lib/core/work/carry.ts";
import { git } from "../../support/git-fixture.ts";
import {
	borrowing,
	commit,
	endingAt,
	exec,
	folder,
	STOPPED,
	storeEndingAt,
} from "./support/borrowed-tree.ts";

describe("bundling a tree that borrows its history and views a remote, at its ends", () => {
	// The store names its own branch for the tree's head, and the tree
	// another. A walk that failed says nothing of what the store holds,
	// so the store is not asked and the tree's own view names it.
	it("goes by its own views where git couldn't walk what no remote holds", async () => {
		const { store, tree, main } = await borrowing();
		await git(tree, "update-ref", "refs/remotes/origin/topic", main);
		const into = folder("handover");

		const outcome = await bundleTree(
			endingAt("--boundary", { ...STOPPED, stderr: "Terminated" }),
			tree,
			into,
			"topic-tree",
			store,
		);

		expect(outcome, "its head is under the branch it views").toEqual(
			expect.objectContaining({
				kind: "nothing",
				needs: [{ commit: main, on: "origin/topic" }],
			}),
		);
	});

	// A remote's HEAD names no branch to fetch, in the tree or in the
	// store. A need only such a view holds goes under no branch, as it
	// did before any store was asked: the store was not what left it
	// out, so the tree is not refused for it.
	it.each([
		["holds it under no branch", false],
		["views a remote's HEAD at it", true],
	])(
		"bundles one whose only view is a remote's HEAD, its need under no branch, where the store %s",
		async (_how, viewed) => {
			const { lender, store, tree } = await borrowing();
			await git(lender, "checkout", "-q", "--detach");
			const ahead = await commit(lender, "ahead");
			await git(lender, "checkout", "-q", "main");
			if (viewed) {
				await git(lender, "update-ref", "refs/remotes/upstream/HEAD", ahead);
			}
			await git(tree, "update-ref", "refs/remotes/origin/HEAD", ahead);
			await git(tree, "reset", "-q", "--hard", ahead);
			await commit(tree, "work");
			const into = folder("handover");

			const outcome = await bundleTree(exec, tree, into, "topic-tree", store);

			expect(outcome, "its one commit is bundled").toMatchObject({
				kind: "bundled",
				carried: { commits: 1 },
			});
			expect(
				outcome.kind === "bundled" ? outcome.carried.needs : [],
				"what it needs is named by no branch",
			).toEqual([{ commit: ahead }]);
		},
	);
});

describe("bundling a tree that views no remote, at its ends", () => {
	// A git stopped partway may have printed a number before it ended.
	it("refuses one whose count of commits was stopped, though it printed a number", async () => {
		const { store, tree } = await borrowing();
		await commit(tree, "work");
		const into = folder("handover");
		const stopped = endingAt("--count", {
			code: 143,
			stdout: "1\n",
			stderr: "Terminated",
		});

		const outcome = await bundleTree(stopped, tree, into, "topic-tree", store);

		expect(outcome, "a count that failed is no count").toEqual({
			kind: "refused",
			reason:
				"git couldn't count the commits a bundle of topic would hold, so what to bundle of it isn't known: Terminated",
		});
		expect(
			existsSync(join(into, "topic-tree.bundle")),
			"and no bundle is written",
		).toBe(false);
	});

	// With nothing to bundle its head is the need, and the store is the
	// only word for it: answered with no branch, the tree would arrive
	// needing a commit under no name.
	it("refuses one with nothing to bundle whose store named no branch holding its head", async () => {
		const { store, tree, main } = await borrowing();
		const into = folder("handover");

		const outcome = await bundleTree(
			storeEndingAt("--contains=", { code: 0, stdout: "", stderr: "" }),
			tree,
			into,
			"topic-tree",
			store,
		);

		expect(outcome, "a need under no name can't be fetched").toEqual({
			kind: "refused",
			reason: `the store at ${store} named no branch holding ${main}, which a bundle of topic leaves out, so where it arrives couldn't be told what to fetch first`,
		});
	});
});
