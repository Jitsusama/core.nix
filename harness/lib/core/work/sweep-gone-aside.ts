/**
 * Setting aside whole the ended trees whose repository is gone.
 *
 * A worktree of a clone that was deleted keeps only its folder, and git
 * can no longer read it. Where the clone lay in a finished quest's
 * scratch folder the sweep removes it (`sweep-orphan.ts`); any other
 * was kept for good, said as "its repository is gone" run after run:
 * on 16 December one cloud machine's sweep kept 141 of them, and a
 * desktop's 12, and only `reclaim`, asked by hand, moved one.
 *
 * Nothing can say whether such a tree holds work nobody saved, so it is
 * never removed where it stands. The sweep does what `reclaim` does
 * (`stranded.ts`): it moves the tree whole beside the trees, under its
 * record's lock while every session the record names has ended, keeps
 * its `.git` as `.git-was` and forgets its record. Never one a process
 * works in or holds a file open in, one git's entry marks locked, one
 * cut in the last ten minutes, or one a quest claims; and none where
 * the machine can't say who works where. What removes it is the rule
 * for every tree set aside whole (`set-aside/`), once its quiet days
 * have passed, keeping every file its checkout didn't write: so a tree
 * set aside here frees no room until then.
 *
 * Only a tree standing where the broker cuts them is moved, since the
 * move is a rename beside that folder. One elsewhere, and every one
 * where the sweep isn't told that folder, is kept as before: a run is
 * told it only where it paces its removals, as the sweeper outside
 * every host does.
 */

import { dirname } from "node:path";
import type { ProcessFacts } from "../process/index.ts";
import type { HeldTree } from "./broker.ts";
import { resolvedPath } from "./in-use.ts";
import {
	SET_ASIDE_GOES,
	setAside,
	splitStranded,
	strandedDir,
} from "./stranded.ts";
import type { SweepDeps, SweepOutcome } from "./sweep.ts";
import { SWEEP_NUMBERS } from "./sweep-numbers.ts";
import { leftForTheNextRun } from "./sweep-paced.ts";

/** Why an ended tree whose repository is gone is kept where it stands. */
export const GONE = "its repository is gone";

/** {@link SWEEP_NUMBERS.goneAsides}, as a run counts them. */
export const GONE_ASIDE_PER_SWEEP = SWEEP_NUMBERS.goneAsides;

/**
 * Why such a tree was set aside, as the sweep's log says it: what was
 * read, that nothing was removed, and what later removes it.
 */
export const GONE_SET_ASIDE = `its repository is gone and every session its record named had ended, so it was set aside whole, every file in it, unread by git, which frees no room yet: ${SET_ASIDE_GOES}`;

/** Why a tree past a run's number of such moves is kept. */
export function goneBoundKept(most: number): string {
	return `${GONE}, and this run sets at most ${most} such trees aside, so the next run takes it up`;
}

/** A tree set aside whole, where it stands now and why it went there. */
export interface GoneAside {
	path: string;
	/** Where it stands now, every file in it. */
	aside: string;
	why: string;
}

/** What the run knows as it reaches these trees. */
export interface GoneRun {
	/** Every path something claims, as the disk resolves it. */
	claimed: readonly string[];
	/** Whether the run takes no more trees now. */
	past(): boolean;
	/** The ended trees this run leaves for the next. */
	left: Set<string>;
}

/** What a thrown thing says. */
function messageOf(error: unknown): string {
	return error instanceof Error ? error.message : String(error);
}

/** Whether a claim names `path`, a folder in it or one holding it. */
function claims(claimed: readonly string[], path: string): boolean {
	return claimed.some(
		(one) =>
			one === path || one.startsWith(`${path}/`) || path.startsWith(`${one}/`),
	);
}

/**
 * Set aside whole each of `trees`, ended trees whose repository is
 * gone, at most {@link GONE_ASIDE_PER_SWEEP} of them, and say every one
 * in `outcome`: set aside, kept and why, or refused.
 */
export async function setGoneAside(
	deps: SweepDeps,
	facts: ProcessFacts,
	trees: readonly HeldTree[],
	run: GoneRun,
	outcome: SweepOutcome,
): Promise<void> {
	if (trees.length === 0) return;
	const dir =
		deps.treesDir === undefined ? undefined : resolvedPath(deps.treesDir);
	const movable: HeldTree[] = [];
	for (const tree of trees) {
		const path = resolvedPath(tree.path);
		if (
			dir !== undefined &&
			dirname(path) === dir &&
			!claims(run.claimed, path)
		) {
			movable.push(tree);
		} else {
			outcome.kept.push({ path: tree.path, why: GONE });
		}
	}
	if (movable.length === 0 || deps.treesDir === undefined) return;
	// One look for them all, since each walks every process.
	const split = await splitStranded(
		movable.map((tree) => ({ path: tree.path, why: GONE })),
		{
			...(deps.busyAmong === undefined
				? {}
				: { busyAmong: deps.busyAmong.bind(deps) }),
			...(deps.now === undefined ? {} : { now: deps.now() }),
		},
	);
	outcome.kept.push(...split.kept);
	const into = strandedDir(deps.treesDir);
	const records = {
		recall: () => deps.memory.recall(),
		whileUnheld: (path: string, take: () => Promise<boolean>) =>
			deps.memory.whileUnheld(path, take, facts),
	};
	let moved = 0;
	for (const free of split.free) {
		const tree = movable.find((one) => one.path === free.path);
		if (tree !== undefined && run.past()) {
			leftForTheNextRun(tree, outcome, run.left);
			continue;
		}
		if (moved === GONE_ASIDE_PER_SWEEP) {
			outcome.kept.push({
				path: free.path,
				why: goneBoundKept(GONE_ASIDE_PER_SWEEP),
			});
			continue;
		}
		moved += 1;
		try {
			const [done] = await setAside([free], { into, records });
			said(done, free.path, outcome);
		} catch (error) {
			// Its record's lock held past the wait, or its records unreadable,
			// keeps this tree alone, as it keeps any the sweep takes.
			outcome.kept.push({ path: free.path, why: messageOf(error) });
		}
	}
}

/** Say what became of one tree in the run's outcome. */
function said(
	done: Awaited<ReturnType<typeof setAside>>[number] | undefined,
	path: string,
	outcome: SweepOutcome,
): void {
	switch (done?.kind) {
		case "set-aside":
			outcome.goneAside = [
				...(outcome.goneAside ?? []),
				{ path, aside: done.aside, why: GONE_SET_ASIDE },
			];
			return;
		case "stuck":
			outcome.refused.push({
				path,
				why: `it was moved to ${done.aside}, every file in it, but only half set aside: ${done.why}`,
			});
			return;
		case "kept":
			outcome.kept.push({ path, why: done.why });
			return;
		case "refused":
			outcome.refused.push({
				path,
				why: `setting it aside whole was refused: ${done.why}`,
			});
			return;
		default:
			// Gone by its turn, as a reclaim took it: nothing stands to say.
			return;
	}
}
