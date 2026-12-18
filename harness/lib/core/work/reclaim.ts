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
 * known by the `.git` folder it holds, since an offer is only as good
 * as what its caller knew. Git refuses to remove one itself; this
 * refuses first. Only where a checkout's git folder lies apart from
 * it, as a submodule's does, is git's refusal what stands: no list of
 * worktrees names such a checkout, so no plan can offer it.
 */

import { existsSync, statSync } from "node:fs";
import { join } from "node:path";
import { displayPath } from "../../ui/path.ts";
import { type Exec, run } from "../exec/index.ts";
import { busyAmong } from "./busy-among.ts";
import { detachedAt, onlyDeleted, quietGit } from "./history.ts";
import { resolvedPath } from "./in-use.ts";
import { dropMergedBranch } from "./merged-branch.ts";
import { KEPT_MAIN_CHECKOUT, type Reclaimable } from "./tidy.ts";

/** Why a clean tree stays even when no record claims it. */
export const IN_USE =
	"a process or session is using it, so ask again once it has finished";
export const USE_UNKNOWN =
	"this machine can't say whether something works in it, so ask from a session that can see the machine's processes";

/**
 * Ask about folders, not just records: a launcher may cut a tree the
 * broker has never seen. A failed session read is no more evidence of
 * an idle tree than a partial view of the machine's processes.
 */
export async function treeUse(
	paths: readonly string[],
): Promise<ReadonlySet<string> | undefined> {
	if (paths.length === 0) return new Set();
	try {
		return await busyAmong(paths.map(resolvedPath));
	} catch {
		return undefined;
	}
}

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
	const git = quietGit(exec, tree.path);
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
 * Whether the tree at `path` is a repository's main checkout: its
 * `.git` is a folder, where a linked worktree's is a file naming its
 * place in that folder.
 *
 * Read from the folder and not asked of git. Nothing is run or opened
 * for it, so no setting of the tree's, no refusal of pi's guard and no
 * clock can leave it unsaid, and no words a fenced command chose are
 * said back. A tree whose folder has gone holds none, and goes on to
 * git, which clears its entry.
 */
function mainCheckout(path: string): boolean {
	try {
		return statSync(join(path, ".git")).isDirectory();
	} catch {
		return false;
	}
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
	let unread = false;
	for (const tree of offered) {
		// Ahead of everything asked of git about it.
		if (mainCheckout(tree.path)) {
			trees.push({ kind: "refused", path: tree.path, why: KEPT_MAIN_CHECKOUT });
			continue;
		}
		try {
			// Every earlier removal may have taken long enough for another
			// session to start in this tree. Never spend a previous reading.
			const busy: ReadonlySet<string> | undefined = unread
				? undefined
				: await treeUse([tree.path]);
			if (busy === undefined || busy.size > 0) {
				unread = busy === undefined;
				trees.push({
					kind: "refused",
					path: tree.path,
					why: unread ? USE_UNKNOWN : IN_USE,
				});
				continue;
			}
			// A forced removal must still read the snapshot last, after the
			// potentially slow walk of the machine's processes.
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
