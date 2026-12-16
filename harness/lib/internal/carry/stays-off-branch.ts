/**
 * What is read of a tree a carry leaves because it is on no branch:
 * the commit it is at and how many paths are changed or never added
 * there.
 *
 * A carry takes a tree by its branch, and one on no branch stays
 * whole (carry-away.ts). That was said on the screen and the standard
 * error of the machine left alone (stayed-said.ts), so a session
 * moved off a machine that is then stopped read nothing of it where
 * it landed: on 16 December 2026 a session's sixth tree, clean and on
 * no branch, did not come and no line of its arrival said so. So the
 * note written into the session's conversation before that is carried
 * names each such tree (stays-unsaid.ts), with the commit to cut it
 * again at and whether anything changed in it stays behind.
 *
 * What that costs is two gits a tree on no branch: one for its
 * commit, and one status, which walks no folder git ignores whole.
 */

import type { Exec } from "../../core/exec/index.ts";
import { whyNotRun } from "./room-git.ts";

/** A tree on no branch, as its session is told of it. */
export interface OffBranch {
	readonly tree: string;
	/** The commit it is at, whole, where git named one. */
	readonly commit?: string;
	/**
	 * How many paths git says are changed or never added there, or why
	 * it couldn't say.
	 */
	readonly changed: number | { readonly unread: string };
}

/** A commit's id as git writes one, whole. */
const COMMIT = /^[0-9a-f]{40,64}$/;

/**
 * What stands in the tree at `tree`, which is on no branch, asked
 * through `exec`. A git that wasn't run for the tree's settings is
 * said in the words it was refused with, as one that failed is in
 * git's own.
 */
export async function offBranchIn(
	exec: Exec,
	tree: string,
): Promise<OffBranch> {
	const head = await exec("git", [
		"-C",
		tree,
		"rev-parse",
		"--verify",
		"-q",
		"HEAD",
	]);
	const named = head.code === 0 ? head.stdout.trim() : "";
	const status = await exec("git", [
		"-C",
		tree,
		// The folder entered, whatever its settings name as its work tree.
		"--work-tree=.",
		"status",
		"--porcelain",
		// A rename is two paths to -z; told apart, each is one.
		"--no-renames",
		"-z",
	]);
	return {
		tree,
		...(COMMIT.test(named) ? { commit: named } : {}),
		changed:
			status.code === 0
				? status.stdout.split("\0").filter((path) => path !== "").length
				: {
						unread:
							whyNotRun(status) ??
							(status.stderr.trim() || `git exited ${status.code}`),
					},
	};
}
