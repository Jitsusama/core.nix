/**
 * A release asked of a tree that holds uncommitted work.
 *
 * It was refused in words about re-pointing a tree, with three ways
 * (commit, stash, another tree) none of which gave back a tree whose
 * work was meant to go or was kept elsewhere: five sessions in a day
 * on one machine each found a road of their own round it. A release
 * was asked, so the tree goes, and its work is put aside whole first,
 * the way a sweep puts an ended tree's (`sweep-put-aside.ts`): one
 * commit under `refs/pi-aside/` in the tree's repository, which costs
 * the files that differ rather than the tree, is kept by the sweep's
 * own days and says in its message how the tree is brought back.
 *
 * Only a worktree the work tool's own git cut, held by this session
 * alone, goes so: another provider's release may undo more than a
 * folder, so its tree stands and the refusal says a release was asked
 * and the way that keeps the work. Where the work can't be put aside
 * (a rebase part way, a submodule, more untracked bytes than a
 * repository should take) the tree stands as it was, and the reason
 * is said.
 */

import type { HeldTree, TreeBroker } from "../../../lib/core/work/broker.ts";
import { folderStands } from "../../../lib/core/work/folder-stands.ts";
import type { WorkingState } from "../../../lib/core/work/history.ts";
import { plainWords } from "../../../lib/core/work/stranded.ts";
import { SWEEP_NUMBERS } from "../../../lib/core/work/sweep-numbers.ts";
import {
	type PutAside,
	putAside,
} from "../../../lib/core/work/sweep-put-aside.ts";
import { gitRules } from "../../../lib/internal/sandbox/sandbox.ts";
import {
	repositoryOf,
	treeGit,
} from "../../../lib/internal/sandbox/tree-git.ts";
import { count } from "../../../lib/ui/count.ts";
import { displayPath } from "../../../lib/ui/path.ts";
import { treeExec } from "../broker.ts";
import { GLYPH } from "../render.ts";
import { noteAsides } from "../sweep-kept-work.ts";
import { releasedForSessionOnly } from "./release-stands.ts";
import { type Answer, refuse, say } from "./shared.ts";

/** The provider whose trees are plain git worktrees, which this takes away itself. */
const GIT_WORKTREE = "git-worktree";

/** How many changed paths an answer names before it counts the rest. */
const NAMED = 5;

/** What the tree held, as the commit that keeps it says. */
const HELD = "it held work no commit kept";

/** The paths `state` names as changed, the first few and a count of the rest. */
function changedSaid(state: WorkingState): string {
	const named = state.changed.slice(0, NAMED).map((one) => one.path);
	const rest = state.changed.length - named.length;
	return `${named.join(", ")}${rest > 0 ? `, and ${rest} more` : ""}`;
}

/** Where the tree stands still, and the way that keeps its work and then frees it. */
function stands(found: HeldTree): string {
	return `It stands as it was at ${displayPath(found.path)}, still held. \`work record\` commits that work and \`work push\` keeps the commit on the remote; then release it again.`;
}

/** Thrown inside the move, so the tree's record and this session's hold stay. */
class Stays extends Error {}

/**
 * Give back `found`, whose `state` holds uncommitted work: put the
 * work aside whole and take the tree away, or say that a release was
 * asked, why the tree stands, and the way that gives it back.
 */
export async function releaseHoldingWork(
	broker: TreeBroker,
	found: HeldTree,
	state: WorkingState,
	signal: AbortSignal | undefined,
): Promise<Answer> {
	const key = found.identity.key;
	const asked = `A release was asked of ${key}, and it holds uncommitted work (${changedSaid(state)})`;
	const git =
		found.providerId === GIT_WORKTREE
			? treeGit(found.path, gitRules().home)
			: undefined;
	if (git === undefined) {
		return refuse(
			`${GLYPH.refused} ${asked}, which its release would throw away: ${found.providerId} cut it, and only a tree the work tool's own git cut has its work put aside at a release. ${stands(found)}`,
		);
	}
	const main = repositoryOf(git.common);
	const exec = treeExec(signal);
	// Written inside the move, which the compiler doesn't follow.
	const done: { put?: PutAside; refusal: string } = { refusal: "" };
	const outcome = await broker
		.setAside(found, async (path) => {
			const now = Date.now();
			const tried = await putAside(exec, {
				tree: path,
				gitDir: git.gitDir,
				main,
				path,
				why: HELD,
				released: true,
				stillSince: now,
				now,
			});
			if ("kept" in tried) {
				done.refusal = `${asked} that could not be put aside first: ${plainWords(tried.kept)}. ${stands(found)}`;
				throw new Stays();
			}
			done.put = tried;
			// Noted before the tree goes, so a sweep reads this repository
			// for the ref when its days are up whatever follows.
			noteAsides([{ checkout: main }]);
			const removed = await exec("git", [
				"-C",
				main,
				"worktree",
				"remove",
				"--force",
				path,
			]);
			if (removed.code !== 0 || folderStands(path)) {
				const why = plainWords(
					removed.stderr.trim() || "its folder still stands",
				);
				done.refusal = `${key} is not released: its uncommitted work was put aside as the commit ${tried.ref} names in ${displayPath(main)}, but git could not take the tree away: ${why}. It stands at ${displayPath(path)}, still held, with that work staged in it. Once what keeps git from removing the folder is gone, \`git -C ${main} worktree remove --force ${path}\` takes it away, the work being kept by that commit.`;
				throw new Stays();
			}
		})
		.catch((error: unknown) => {
			if (error instanceof Stays) return undefined;
			throw error;
		});
	if (outcome === undefined) return refuse(`${GLYPH.refused} ${done.refusal}`);
	if (outcome.kind === "released" && outcome.kept !== undefined) {
		return releasedForSessionOnly(found, outcome.kept);
	}
	const kept = done.put;
	// A move that ran and didn't throw put the work aside.
	if (kept === undefined) throw new Error(`${key} moved with no work kept.`);
	return say(
		`${GLYPH.named} Released ${key}. It held uncommitted work (${changedSaid(state)}), which was put aside whole first: ${count(kept.files, "file", "files")}, as the commit ${kept.ref} names in ${displayPath(main)}, kept ${SWEEP_NUMBERS.keptWorkDays} days. \`git -C ${main} show -s ${kept.ref}\` says the commands that bring the tree back as it stood.`,
		{ ok: true, released: key, aside: kept.ref, asideIn: main },
	);
}
