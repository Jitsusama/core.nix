/**
 * The takes a run pauses between, and what a run leaves for the next.
 *
 * Some ended trees go only by a run that paces its takes: one whose
 * work is put aside first, one on a branch no remote holds, one at a
 * merged pull request's head, a snapshot holding only deleted files.
 * The first run on a machine meets a backlog of these, so each but
 * the first waits the runner's pause. A run may also be given a bound
 * on how many it tries, as a host's sweep is, which runs on a thread
 * its sessions share: past it each such tree is kept for the next
 * run, saying so.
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

/** A run's count of the takes it pauses between. */
export interface PacedTakes {
	/**
	 * Counts one more take the run is about to try, waiting its pause
	 * before each but the first. True where the run's bound is spent:
	 * the tree is then kept for the next run, and nothing is waited.
	 * A try is counted whether or not the tree goes, so a run whose
	 * every tree is kept under its lock still ends at its bound.
	 */
	spentBefore(tree: HeldTree): Promise<boolean>;
}

/**
 * The count for one run, across every repository and slice of it, so
 * only its first paced take goes unpaused and `deps.pacedTakes` bounds
 * them all together. `left` hears each tree kept past the bound, by
 * where it truly lies, as it hears every tree a run leaves.
 */
export function pacedTakes(
	deps: Pick<SweepDeps, "betweenIdleTakes" | "pacedTakes">,
	outcome: SweepOutcome,
	left: Set<string>,
): PacedTakes {
	let tries = 0;
	return {
		async spentBefore(tree) {
			const most = deps.pacedTakes;
			if (most !== undefined && tries >= most) {
				left.add(resolvedPath(tree.path));
				outcome.kept.push({ path: tree.path, why: pacedBoundKept(most) });
				outcome.pacedLeft = (outcome.pacedLeft ?? 0) + 1;
				return true;
			}
			if (tries++ > 0) await deps.betweenIdleTakes?.();
			return false;
		},
	};
}
