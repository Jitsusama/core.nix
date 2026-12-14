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
	viewedBy,
} from "./support/borrowed-tree.ts";

describe("bundling a tree that borrows its history and views a remote, at its ends", () => {
	// The store names its own branch for the tree's head, and the tree
	// another. A walk that failed says nothing of what the store holds,
	// so the store is asked nothing and the tree's own view names it:
	// the tree gives up the store's say on what to leave out. With work
	// of its own the walk is asked again for what its bundle stands on,
	// and this stand-in stops every walk, which refuses such a tree: so
	// here only a tree with none shows this end. A walk that failed once
	// and then answered would show it with work too, which no case holds.
	it("goes by its own views, with nothing to bundle, where git couldn't walk what no remote holds", async () => {
		const { store, tree, main } = await borrowing();
		await git(tree, "update-ref", "refs/remotes/origin/topic", main);
		const into = folder("handover");
		let asked = 0;
		const stopped = (command: string, args: readonly string[]) => {
			if (args.some((arg) => arg.includes(store))) asked += 1;
			return args.includes("--boundary")
				? Promise.resolve(STOPPED)
				: exec(command, args);
		};

		const outcome = await bundleTree(stopped, tree, into, "topic-tree", store);

		expect(outcome, "its head is under the branch it views").toEqual(
			expect.objectContaining({
				kind: "nothing",
				needs: [{ commit: main, on: "origin/topic" }],
			}),
		);
		expect(asked, "and the store is asked nothing").toBe(0);
	});

	// A remote's HEAD names no branch to fetch. Here it is a plain ref
	// where no branch stands, made by hand as a fetch of HEAD into that
	// ref would leave it, the store holding its commit under no ref, as
	// after a fetch of its own that named none. Such a need goes under no
	// branch, as it did before any store was asked: the store was not
	// what left it out, so the tree is not refused for it here. It may
	// still be refused where it arrives, by a store that lacks it.
	it("bundles one whose only view is a remote's HEAD at no branch, its need under no branch", async () => {
		const { lender, store, tree } = await borrowing();
		await git(lender, "checkout", "-q", "--detach");
		const ahead = await commit(lender, "ahead");
		await git(lender, "checkout", "-q", "main");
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
	});

	// As git writes it, a remote's HEAD points at one of its branches
	// and so stands where that branch does. Asked of the store as a
	// branch, the store's own view of a remote's HEAD would answer, by
	// name before the branch beside it, and nothing can fetch a HEAD.
	// The store is on another branch, so none of its own comes first.
	it("names a need by the branch a remote's HEAD points at, not by that HEAD", async () => {
		const { lender, store, tree } = await borrowing();
		const ahead = await viewedBy(lender, "upstream", "https://example.com/u");
		await git(
			lender,
			"symbolic-ref",
			"refs/remotes/upstream/HEAD",
			"refs/remotes/upstream/main",
		);
		await git(lender, "checkout", "-q", "-b", "other");
		await git(tree, "update-ref", "refs/remotes/origin/main", ahead);
		await git(
			tree,
			"symbolic-ref",
			"refs/remotes/origin/HEAD",
			"refs/remotes/origin/main",
		);
		await git(tree, "reset", "-q", "--hard", ahead);
		await commit(tree, "work");
		const into = folder("handover");

		const outcome = await bundleTree(exec, tree, into, "topic-tree", store);

		expect(
			outcome.kind === "bundled" ? outcome.carried.needs : outcome,
			"the branch is what a machine arriving can ask for",
		).toEqual([{ commit: ahead, on: "origin/main" }]);
	});
});

describe("bundling a tree git didn't finish reading, at its ends", () => {
	// A git that ended badly may still have answered: its end, not its
	// words, says whether to believe it. Believed, this count of none
	// would send the tree, told no store, as carried with its one
	// commit left behind.
	it("refuses one whose count of commits ended badly, though it printed a number", async () => {
		const { tree, main } = await borrowing();
		await git(tree, "update-ref", "refs/remotes/origin/main", main);
		await commit(tree, "work");
		const into = folder("handover");
		const stopped = endingAt("--count", {
			code: 143,
			stdout: "0\n",
			stderr: "Terminated",
		});

		const outcome = await bundleTree(stopped, tree, into, "topic-tree");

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
});

describe("bundling a tree that views no remote, at its ends", () => {
	// With nothing to bundle its head is the need, and the store is the
	// only word for it. A store that stood still would name the branch
	// it had just said holds the head; one whose branch moved off that
	// head between the two readings, set back, rewritten or deleted,
	// names none, and the tree would arrive needing a commit under no
	// name. A branch that moved ahead still holds the head and is named.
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
