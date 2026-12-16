/**
 * Taking back a tree nothing owns any more.
 *
 * This is the one cleanup verb here that acts rather than reporting,
 * and the asymmetry with {@link tidyPlan} is deliberate. Deleting a
 * branch destroys the only name a commit had, so tidy refuses to do
 * it. Removing a worktree destroys a directory and git's bookkeeping
 * for it, and leaves the branch where it was: the commits stay
 * reachable, and re-cutting the tree at the same branch puts a person
 * back where they were. The one branch that goes is one whose every
 * commit is on the remote's trunk (merged-branch.ts), which loses
 * nothing either. A report whose only follow-through is the
 * `git worktree` call the guide says never to make is not a path, so
 * this supplies the path.
 *
 * What may be taken back is {@link orphanedTrees}'s decision, and this
 * removes nothing it did not offer. The dirty tree and the tree whose
 * work trunk cannot vouch for stay where they are. One kind of tree git
 * calls dirty is offered and goes: a snapshot at its pin holding only
 * files deleted and not staged, each of which its commit holds.
 *
 * One tree stays even when offered: a repository's main checkout,
 * since an offer is only as good as what its caller knew. Each tree
 * offered is asked which it is before git is asked to remove it, and
 * one git can't say that of stays too. Git refuses to remove a main
 * checkout itself, but nothing here rests on that: it is never asked.
 */

import { existsSync } from "node:fs";
import { join } from "node:path";
import { displayPath } from "../../ui/path.ts";
import { type Exec, run } from "../exec/index.ts";
import { detachedAt, onlyDeleted } from "./history.ts";
import { resolvedPath } from "./in-use.ts";
import { dropMergedBranch } from "./merged-branch.ts";
import { KEPT_MAIN_CHECKOUT, type Reclaimable } from "./tidy.ts";

/** Why a tree stays where git couldn't say whether it is the main checkout. */
const UNREAD_MAIN_CHECKOUT =
	"git couldn't say whether it is the checkout the others hang off, so it stays";

/** What became of one tree. */
export type ReclaimedTree =
	| {
			kind: "reclaimed";
			path: string;
			branch?: string;
			/** Set when the branch went too, since trunk has all of it. */
			branchGone?: true;
	  }
	/**
	 * Git would not let go of it, and the tree is still there.
	 *
	 * Reported per tree rather than thrown, because the whole point of
	 * this verb is a backlog: one tree git objects to must not strand
	 * the fourteen behind it.
	 */
	| { kind: "refused"; path: string; why: string };

/** What a sweep did, tree by tree, in the order it went. */
export interface ReclaimOutcome {
	trees: ReclaimedTree[];
}

/** Where a reclaim runs and what it runs with. */
export interface ReclaimDeps {
	exec: Exec;
	/**
	 * A tree of the repository whose worktrees these are, where git is
	 * run: its main checkout, or any tree beside it.
	 */
	mainPath: string;
}

/**
 * Whether a snapshot offered for the files deleted from it and not
 * staged still holds no more than those, on no branch at the commit it
 * was pinned at, read just before it goes: git refuses to remove such
 * a tree, and its commit holds each file. Anything else is left to
 * git's refusal, and so is a tree holding a submodule, whose clone
 * lies under the tree's own git folder and goes with it: the one word
 * that lifts git's refusal of a change lifts its refusal of that too.
 *
 * This read is the last there is of such a tree. Git asked to remove
 * one by force looks at nothing, and lists every worktree first, so a
 * file written there while it lists goes unseen.
 */
async function onlyDeletedStill(
	exec: Exec,
	tree: Reclaimable,
): Promise<boolean> {
	if (tree.deletedAt === undefined || tree.branch !== undefined) return false;
	const git = (...args: string[]) =>
		exec("git", ["-C", tree.path, "--no-optional-locks", ...args]);
	const own = await git("rev-parse", "--absolute-git-dir");
	if (
		own.code !== 0 ||
		existsSync(join(own.stdout.trim(), "modules")) ||
		existsSync(join(tree.path, ".gitmodules"))
	) {
		return false;
	}
	if (!(await detachedAt(exec, tree.path, tree.deletedAt))) return false;
	const status = await git(
		"status",
		"--porcelain=v1",
		"--ignore-submodules=none",
		"--untracked-files=normal",
	);
	return status.code === 0 && onlyDeleted(status.stdout);
}

/**
 * Whether the tree at `path` is its repository's main checkout, or
 * git's words where it couldn't say.
 *
 * Asked of the tree itself: a main checkout's git folder is the one its
 * repository keeps in common, where a linked worktree's lies under it.
 * That holds in a submodule and where the git folder lies apart from
 * its checkout, which git's list of worktrees names by the git folder,
 * so a comparison with the listed path would miss the checkout there.
 */
async function mainCheckout(
	exec: Exec,
	path: string,
): Promise<boolean | { unread: string }> {
	const said = await exec("git", [
		"-C",
		path,
		"rev-parse",
		"--path-format=absolute",
		"--git-dir",
		"--git-common-dir",
	]);
	const [own, common] = said.stdout.trim().split("\n");
	if (said.code !== 0 || !own || !common) {
		return { unread: said.stderr.trim() || `git ended ${said.code}` };
	}
	return resolvedPath(own) === resolvedPath(common);
}

/**
 * Take back each tree offered, and say what happened to every one.
 *
 * `git worktree remove` takes the directory and the administrative
 * files; whatever was checked out there is still a branch afterwards,
 * which is what makes this recoverable and therefore allowed to act.
 * The one exception keeps that true: a branch whose every commit is on
 * the remote's trunk goes with its tree, since trunk holds all of it
 * (merged-branch.ts).
 */
export async function reclaimTrees(
	deps: ReclaimDeps,
	offered: readonly Reclaimable[],
): Promise<ReclaimOutcome> {
	const trees: ReclaimedTree[] = [];
	for (const tree of offered) {
		// Ahead of everything else asked of it, and closed where git can't
		// say: a tree that may be the main checkout is not git's to try.
		const main = await mainCheckout(deps.exec, tree.path);
		if (main !== false) {
			const why =
				main === true
					? KEPT_MAIN_CHECKOUT
					: `${UNREAD_MAIN_CHECKOUT}: ${main.unread}`;
			trees.push({ kind: "refused", path: tree.path, why });
			continue;
		}
		try {
			const force = (await onlyDeletedStill(deps.exec, tree))
				? ["--force"]
				: [];
			await run(
				deps.exec,
				"git",
				["-C", deps.mainPath, "worktree", "remove", ...force, tree.path],
				`Taking back ${displayPath(tree.path)}`,
			);
			const gone =
				tree.branch !== undefined &&
				tree.branch !== "" &&
				(await dropMergedBranch(deps.exec, deps.mainPath, tree.branch));
			trees.push({
				kind: "reclaimed",
				path: tree.path,
				...(tree.branch ? { branch: tree.branch } : {}),
				...(gone ? { branchGone: true as const } : {}),
			});
		} catch (error) {
			// Git's own words. It refuses a tree with anything untracked in
			// it even when status called the tree clean, since an ignored
			// build directory is untracked too, and hearing that from git
			// beats being told the tree "could not be removed".
			trees.push({
				kind: "refused",
				path: tree.path,
				why: error instanceof Error ? error.message : String(error),
			});
		}
	}

	return { trees };
}
