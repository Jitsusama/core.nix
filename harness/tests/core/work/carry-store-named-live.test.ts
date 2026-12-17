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

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { bundleTree } from "../../../lib/core/work/carry.ts";
import { git } from "../../support/git-fixture.ts";
import {
	asksWhatNames,
	asksWhatStandsAt,
	borrowing,
	commit,
	exec,
	folder,
	STOPPED,
} from "./support/borrowed-tree.ts";

/** Real git, keeping each ask of which refs hold a commit. */
function kept() {
	const asks: (readonly string[])[] = [];
	const through = (command: string, args: readonly string[]) => {
		if (args.some((arg) => arg.startsWith("--contains="))) asks.push(args);
		return exec(command, args);
	};
	return { asks, through };
}

/** A name of the store's own branch, `main`, or of a view of it. */
const OWN = /^refs\/(heads|remotes\/[^/]+)\/main$/;

/**
 * Those of `asks` that walk branches other than the store's own: each
 * but one of the store's own branch alone. What stands at a commit is
 * asked with no word of what holds it, so it is none of them. An ask
 * that names no ref is of every ref the store holds.
 */
const walks = (asks: readonly (readonly string[])[]): (readonly string[])[] =>
	asks.filter((args) => {
		const refs = args.filter((arg) => arg.startsWith("refs/"));
		return refs.length === 0 || !refs.every((ref) => OWN.test(ref));
	});

/** The tree at `tree` bundled through `through`, told its store. */
const bundled = (through: typeof exec, tree: string, store: string) =>
	bundleTree(through, tree, folder("handover"), "topic-tree", store);

/**
 * A tree with work of its own on the commit before its store's main,
 * whose view of main is older and whose view of another stands at
 * that commit: by its own views the need would be named by that one,
 * and by its store the store's own branch names it.
 */
async function viewingAnOldMain() {
	const { store, tree, main } = await borrowing();
	const second = await git(tree, "rev-parse", `${main}~1`);
	const first = await git(tree, "rev-parse", `${main}~2`);
	await git(tree, "reset", "-q", "--hard", second);
	await git(tree, "update-ref", "refs/remotes/origin/main", first);
	await git(tree, "update-ref", "refs/remotes/origin/other", second);
	await commit(tree, "work");
	const named = {
		kind: "bundled",
		carried: { commits: 1, needs: [{ commit: second, on: "origin/main" }] },
	};
	return { store, tree, named };
}

describe("naming what a bundle needs by its machine's store", () => {
	it("asks of the store's own branch, and of what stands at the need, where that branch holds it", async () => {
		const { store, tree, main } = await borrowing();
		const second = await git(tree, "rev-parse", `${main}~1`);
		await git(tree, "update-ref", "refs/remotes/origin/main", main);
		await git(tree, "update-ref", "refs/remotes/origin/other", second);
		await commit(tree, "work");
		const { asks, through } = kept();

		const outcome = await bundled(through, tree, store);

		expect(outcome, "the store's own branch names the need").toMatchObject({
			kind: "bundled",
			carried: { commits: 1, needs: [{ commit: main, on: "origin/main" }] },
		});
		expect(walks(asks), "no ask walks every branch its tree views").toEqual([]);
	});

	// How a session's tree most often stands: cut from the store's own
	// branch, which has moved on since, with nothing left at its base.
	it("asks no more where the store's own branch has moved past the need", async () => {
		const { store, tree, main } = await borrowing();
		const second = await git(tree, "rev-parse", `${main}~1`);
		const first = await git(tree, "rev-parse", `${main}~2`);
		await git(tree, "reset", "-q", "--hard", second);
		await git(tree, "update-ref", "refs/remotes/origin/main", main);
		await git(tree, "update-ref", "refs/remotes/origin/other", first);
		await commit(tree, "work");
		const { asks, through } = kept();

		const outcome = await bundled(through, tree, store);

		expect(outcome, "the store's own branch names the need").toMatchObject({
			kind: "bundled",
			carried: { commits: 1, needs: [{ commit: second, on: "origin/main" }] },
		});
		expect(walks(asks), "no ask walks every branch its tree views").toEqual([]);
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

		const outcome = await bundled(through, tree, store);

		expect(outcome, "the branch standing there names the need").toMatchObject({
			kind: "bundled",
			carried: { commits: 1, needs: [{ commit: side, on: "origin/side" }] },
		});
		expect(walks(asks), "no ask walks every branch its tree views").toEqual([]);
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

		const outcome = await bundled(through, tree, store);

		expect(outcome, "the branch that moved past it names it").toMatchObject({
			kind: "bundled",
			carried: { commits: 1, needs: [{ commit: first, on: "origin/side" }] },
		});
		expect(
			walks(asks),
			"every branch its tree views is walked once",
		).toHaveLength(1);
	});

	// A ref of the store's that no tree views and nobody asked of, left
	// naming no object by a fetch that stopped, fails any reading that
	// opens what each ref names. What stands at a commit is read from
	// the names alone, so it is answered there too.
	it("asks no more where a ref nobody asked of names no object", async () => {
		const { store, tree, named } = await viewingAnOldMain();
		mkdirSync(join(store, "refs", "remotes", "fork"), { recursive: true });
		writeFileSync(
			join(store, "refs", "remotes", "fork", "gone"),
			`${"1".repeat(40)}\n`,
		);
		const { asks, through } = kept();

		const outcome = await bundled(through, tree, store);

		expect(outcome, "the store's own branch names the need").toMatchObject(
			named,
		);
		expect(walks(asks), "no ask walks every branch its tree views").toEqual([]);
	});

	// A pin. A git stopped at what stands at the need said nothing of
	// it, though the store's own branch answered: every branch is then
	// walked once, since one standing there may be the one to name.
	it("asks of every branch, as before, where git can't say what stands at the need", async () => {
		const { store, tree, named } = await viewingAnOldMain();
		const { asks, through } = kept();
		const stopped = (command: string, args: readonly string[]) =>
			asksWhatStandsAt(args)
				? Promise.resolve(STOPPED)
				: through(command, args);

		const outcome = await bundled(stopped, tree, store);

		expect(outcome, "the store's own branch names the need").toMatchObject(
			named,
		);
		expect(walks(asks), "every branch is walked once").toHaveLength(1);
	});

	// A tree that views no remote has its store asked of its own branch
	// and its views of that branch at the tree's origin, and of no view
	// at another address. The store's branch here moved off the head
	// between two readings, and a view at another address stands there.
	it("names no need by a view the store wasn't asked of, standing at it", async () => {
		const { store, tree, main } = await borrowing();
		const through = (command: string, args: readonly string[]) => {
			const ofStore = args.some((arg) => arg.startsWith("--git-dir="));
			if (ofStore && asksWhatStandsAt(args)) {
				const stdout = `${main} refs/remotes/fork/main\n`;
				return Promise.resolve({ code: 0, stdout, stderr: "" });
			}
			if (args.some((arg) => arg.startsWith("--contains="))) {
				return Promise.resolve({ code: 0, stdout: "", stderr: "" });
			}
			return exec(command, args);
		};

		const outcome = await bundled(through, tree, store);

		expect(outcome, "a view at another address names nothing").toEqual({
			kind: "refused",
			reason: `the store at ${store} named no branch holding ${main}, which a bundle of topic leaves out, so where it arrives couldn't be told what to fetch first`,
		});
	});

	// A pin. The store's branch moved off the head as above and nothing
	// stands there, so the one branch asked is walked again: a walk git
	// couldn't end is why no need is named, and a store that named none
	// would be said in its place.
	it("says why where git couldn't end the walk of every branch", async () => {
		const { store, tree, main } = await borrowing();
		const walked: (readonly string[])[] = [];
		const through = (command: string, args: readonly string[]) => {
			if (!asksWhatNames(args)) return exec(command, args);
			const none = { code: 0, stdout: "", stderr: "" };
			if (asksWhatStandsAt(args)) return Promise.resolve(none);
			walked.push(args);
			return Promise.resolve(walked.length === 1 ? none : STOPPED);
		};

		const outcome = await bundled(through, tree, store);

		expect(outcome, "the walk's end is why").toEqual({
			kind: "refused",
			reason: `git couldn't say which branch of the store at ${store} holds ${main}, which a bundle of topic leaves out, so where it arrives couldn't be told what to fetch first: git exited 143`,
		});
	});
});
