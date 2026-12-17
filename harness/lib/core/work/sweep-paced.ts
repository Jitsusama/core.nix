/**
 * The takes a run pauses between, and what a run leaves for the next.
 *
 * Two kinds of ended tree go only by a run that paces its takes: one
 * whose work is put aside first, and one on a branch no remote holds.
 * A run may be given a bound on how many of those it tries, as a
 * host's sweep is, which runs on a thread its sessions share: past it
 * each such tree is kept for the next run, saying so. Such a run tries
 * none where its quests' claims couldn't all be read, since a quest
 * left out claims no tree and its trees would go as nobody's, or once
 * another sweep has taken its lock over.
 *
 * A tree at a merged pull request's head, and a snapshot holding only
 * deleted files, go by any run and count against no bound; a paced
 * run waits its pause before each of those too, as the first run on a
 * machine meets a backlog of them.
 */

import type { HeldTree } from "./broker.ts";
import { resolvedPath } from "./in-use.ts";
import type { SweepDeps, SweepOutcome } from "./sweep.ts";

/** Keeps an ended tree its rules offered, for a run with time to take it. */
export function leftForTheNextRun(
	tree: HeldTree,
	outcome: SweepOutcome,
	left: Set<string>,
): void {
	left.add(resolvedPath(tree.path));
	outcome.kept.push({
		path: tree.path,
		why:
			outcome.stoodDownFor === undefined
				? "the run stopped judging to end inside its unit, so the next run judges it"
				: `the run stood down for ${outcome.stoodDownFor}, so the next run judges it`,
	});
	outcome.endedLeft = (outcome.endedLeft ?? 0) + 1;
}

/** Why a tree past a run's bound on paced takes is kept. */
export function pacedBoundKept(most: number): string {
	return `this run paces at most ${most} takes, so the next run judges it`;
}

/** Why a paced take is kept where the quests' claims couldn't all be read. */
export function pacedUnreadKept(unread: string): string {
	return `no claim can be trusted while ${unread}, so a tree that may be a hypha's is left as it is`;
}

/** Why a paced take is kept once another sweep holds this one's lock. */
export const PACED_LOCK_LOST =
	"another sweep took this run's lock over, so that sweep judges it";

/**
 * `deps` for a bounded run's walk of the ended trees, whose reading of
 * which trees processes hold, once it couldn't say, can't say for the
 * rest of the walk and asks the machine no more: a listing that failed
 * once costs each later tree its seconds under a record's lock, to
 * keep it all the same. A run with no bound is given back as it came.
 */
export function blindEndsBounded(deps: SweepDeps): SweepDeps {
	const busyAmong = deps.busyAmong;
	if (deps.pacedTakes === undefined || busyAmong === undefined) return deps;
	let blind = false;
	return {
		...deps,
		busyAmong: async (paths) => {
			if (blind) return undefined;
			const busy = await busyAmong(paths);
			blind = busy === undefined;
			return busy;
		},
	};
}

/** A run's pacing of its takes. */
export interface Pacing {
	/**
	 * Whether the run may try one more take of those its bound counts,
	 * waiting its pause first for each but the run's first take. Where
	 * it may not, the tree is kept for the next run, saying why, and
	 * nothing is waited. A try is counted whether or not the tree goes,
	 * so a run whose every tree is kept under its lock still ends at
	 * its bound.
	 */
	mayTry(tree: HeldTree): Promise<boolean>;
	/**
	 * Waits the run's pause before a take its bound doesn't count, for
	 * each but the run's first take.
	 */
	between(): Promise<void>;
}

/** What a run's pacing is held to beyond its bound. */
export interface PacingAsks {
	/** Why the quests' claims couldn't all be read, where they couldn't. */
	unread?: string | undefined;
	/** Whether the sweep's lock is still this run's. */
	ours?: () => boolean;
}

/**
 * The pacing of one run, across every repository and slice of it, so
 * only its first take goes unpaused and `deps.pacedTakes` bounds its
 * tries together. `left` hears each tree kept untried, by where it
 * truly lies, as it hears every tree a run leaves, so the next run
 * judges those before the ones this run tried.
 */
export function pacing(
	deps: Pick<SweepDeps, "betweenIdleTakes" | "pacedTakes">,
	outcome: SweepOutcome,
	left: Set<string>,
	asks: PacingAsks = {},
): Pacing {
	let tries = 0;
	let takes = 0;
	const between = async () => {
		if (takes++ > 0) await deps.betweenIdleTakes?.();
	};
	const keptUntried = (tree: HeldTree, why: string): false => {
		left.add(resolvedPath(tree.path));
		outcome.kept.push({ path: tree.path, why });
		outcome.pacedLeft = (outcome.pacedLeft ?? 0) + 1;
		return false;
	};
	return {
		between,
		async mayTry(tree) {
			const most = deps.pacedTakes;
			if (asks.unread !== undefined) {
				outcome.pacedUnread = asks.unread;
				return keptUntried(tree, pacedUnreadKept(asks.unread));
			}
			if (asks.ours?.() === false) return keptUntried(tree, PACED_LOCK_LOST);
			if (most !== undefined && tries >= most) {
				return keptUntried(tree, pacedBoundKept(most));
			}
			tries += 1;
			await between();
			return true;
		},
	};
}
