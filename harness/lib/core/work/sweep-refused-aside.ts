/**
 * Setting aside whole the ended trees pi won't run git in.
 *
 * pi runs git outside the fence, so it refuses a tree whose git a
 * fenced command could have set up: a worktree of a repository the
 * fence doesn't keep read-only, as a snapshot cut from a clone in a
 * quest's scratch folder. Once every session its record names had
 * ended, such a tree was kept for good, said as "pi won't run git
 * there" run after run, since nothing could judge it: on 16 December
 * two cloud machines' sweeps kept 33 trees for that reason, 31 of them
 * snapshots of sessions still open, each of which would have stayed
 * once its session ended.
 *
 * It goes the road a tree whose repository is gone goes
 * (`sweep-gone-aside.ts`), and by the same guards: moved whole beside
 * the trees, its `.git` kept as `.git-was` and its record forgotten,
 * with no git run in it and nothing removed. The two kinds share one
 * number of moves a run, those whose repository is gone first, and are
 * said apart in the run's outcome. One still kept is counted by its
 * refusal's kind as before (`sweep-refused.ts`).
 *
 * Its repository stands, which a gone tree's doesn't. So the rule that
 * later takes the tree back (`set-aside/`) reads that repository's
 * objects to tell the checkout's files, where by a gone one it has
 * only their dates. That read runs no git and writes nothing, but what
 * it reads a fenced command could have written: a blob such a command
 * put there makes a file of the same bytes, written in the checkout's
 * first minutes, read as the checkout's own.
 *
 * Only a tree whose `.git` is a file of its own is moved, as only that
 * can be parted from git's entry. A snapshot a session still open
 * holds is no tree of these: the idle rules keep it (`sweep-idle.ts`).
 */

import type { ProcessFacts } from "../process/index.ts";
import type { HeldTree } from "./broker.ts";
import { looksCut, SET_ASIDE_GOES } from "./stranded.ts";
import type { SweepDeps, SweepOutcome } from "./sweep.ts";
import {
	GONE_ASIDE_PER_SWEEP,
	type GoneRun,
	setUnreadAside,
} from "./sweep-gone-aside.ts";
import { GIT_WONT_RUN, type GitRefusal } from "./sweep-refused.ts";

/**
 * Why such a tree was set aside, as the sweep's log says it: what was
 * read, that nothing was removed, and what later removes it.
 */
export const WONT_RUN_SET_ASIDE = `pi won't run git there and every session its record named had ended, so it was set aside whole, every file in it, unread by git, which frees no room yet: ${SET_ASIDE_GOES}`;

/** Why a tree past a run's number of such moves is kept. */
export function wontRunBoundKept(most: number): string {
	return `${GIT_WONT_RUN}, and this run sets at most ${most} trees git can't read aside, so the next run takes it up`;
}

/** An ended tree pi's git was refused in, with the refusal's words. */
export interface RefusedTree {
	tree: HeldTree;
	said: string;
}

/**
 * Set aside whole each of `refused`, ended trees pi won't run git in,
 * at most `most` of them, and say every one in `outcome`: set aside,
 * kept and why, with its refusal, or refused.
 */
export async function setRefusedAside(
	deps: SweepDeps,
	facts: ProcessFacts,
	refused: readonly RefusedTree[],
	run: GoneRun,
	outcome: SweepOutcome,
	most: number,
): Promise<void> {
	const saidOf = new Map(refused.map(({ tree, said }) => [tree.path, said]));
	await setUnreadAside(
		deps,
		facts,
		refused.map(({ tree }) => tree),
		run,
		outcome,
		{
			kept: GIT_WONT_RUN,
			boundKept: wontRunBoundKept(GONE_ASIDE_PER_SWEEP),
			setAside: WONT_RUN_SET_ASIDE,
			parts: looksCut,
			aside: (into, one) => {
				into.gitWouldntRunAside = [...(into.gitWouldntRunAside ?? []), one];
			},
			keeps: (into, path) => {
				const kept: GitRefusal = { path, said: saidOf.get(path) ?? "" };
				into.gitWouldntRun = [...(into.gitWouldntRun ?? []), kept];
			},
		},
		most,
	);
}
