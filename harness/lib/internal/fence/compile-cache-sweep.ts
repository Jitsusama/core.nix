/**
 * Sweeping node's compile cache in the runtime folder. node keeps an
 * entry for each module it compiles, in a folder for each of its
 * versions, and never removes one. Every install of the harness lies
 * at a path of its own, so each adds a set; and where a session's
 * commands run with the cache's place in their environment, as on a
 * machine that is itself the fence, every node a command runs adds an
 * entry for each file of each tree it loads. The runtime folder is
 * memory every session of the login shares, and full, nothing can
 * write there: on 18 December 2026 one cloud machine's cache held
 * 14.5 GB in 2,378,721 entries of one version, none of them four
 * days unused and some nine hundred thousand read or written inside
 * one, where a machine made that morning held 37 MB.
 *
 * The rule: an entry neither read nor written for a day goes, and
 * while the entries hold more than an eighth of the file system the
 * cache lies in, or more than 2 GiB, the least lately read or written
 * go first until they hold no more, but never one read or written
 * within the hour. A version's folder whose every entry went as
 * unused goes with them, and so does one that stood empty and
 * unchanged for a day. The day alone would have left that machine
 * 9 GB. What goes is compiled again by the next node to load it, and
 * a node whose version's folder went while it ran writes nothing and
 * ends as it would have.
 *
 * A read moves an entry's time there at the first read after it was
 * written and then once its time is a day old (a tmpfs mounted
 * relatime), so an entry in steady use may go in the moment between
 * its time turning a day old and its next read, and is compiled again.
 *
 * Only a plain file is taken, in the cache's folder or a version's:
 * no link is followed or removed, no folder below a version's is
 * entered, and a cache that is a link or another account's is left
 * whole (files/least-used.ts). One pass runs on a machine at a time,
 * an hour after the last began, and takes 500,000 entries or 4 GiB at
 * the most: in memory a removal waits on no disk, and a pass an hour
 * must outrun what that machine took in, some thirty-eight thousand
 * entries an hour by its day's count. It runs in a process of its own that a session
 * starts as a run of its ends (scripts/age-compiled-code.ts), on a
 * machine with a pi host or without one, and never in a start's way:
 * until 18 December only a host's start swept, on its own thread, so
 * a machine where no host started was never swept.
 */

import { statfsSync } from "node:fs";
import {
	ageLeastUsed,
	type LeastUsedAged,
	type LeastUsedRule,
	leastUsedDue,
} from "../files/least-used.ts";
import type { PassBudget } from "../files/pass.ts";

const GIB = 1024 ** 3;

/** How long an entry may lie unread and unwritten before it is swept. */
export const IDLE_COMPILED_MS = 24 * 60 * 60 * 1000;

/** How long after one pass began the next is due. */
export const SWEEP_EVERY_MS = 60 * 60 * 1000;

/** The most the entries may hold, however large the memory they lie in. */
export const RUNTIME_CODE_MOST_BYTES = 2 * GIB;

/** The share of the file system it lies in that the cache may hold: one in so many. */
const RUNTIME_CODE_SHARE = 8;

/** How lately an entry was read or written for no pass to take it. */
const USED_LATELY_MS = 60 * 60 * 1000;

/** The most one pass takes: small entries reach the count first. */
export const SWEEP_MOST: PassBudget = { entries: 500_000, bytes: 4 * GIB };

/**
 * The most the cache may hold in a file system of `size` bytes: an
 * eighth of it, and never more than {@link RUNTIME_CODE_MOST_BYTES}.
 */
export function runtimeCodeMost(size: number): number {
	return Math.min(RUNTIME_CODE_MOST_BYTES, size / RUNTIME_CODE_SHARE);
}

/** The bytes the file system `folder` lies in can hold, where it says. */
function sizeOfSystem(folder: string): number {
	try {
		const { blocks, bsize } = statfsSync(folder);
		return blocks * bsize;
	} catch {
		// Gone or unreadable: the fixed bound alone holds.
		return Number.POSITIVE_INFINITY;
	}
}

/** When a pass runs and what it takes; the defaults are the product's. */
export interface RuntimeSweep {
	readonly now?: number;
	/** The most the entries may hold. */
	readonly mostBytes?: number;
	/** The most one pass takes before it stops. */
	readonly most?: PassBudget;
}

/** The rule a pass over the cache at `folder` goes by. */
function ruleOf(folder: string, how: RuntimeSweep): LeastUsedRule {
	return {
		idleMs: IDLE_COMPILED_MS,
		mostBytes: how.mostBytes ?? runtimeCodeMost(sizeOfSystem(folder)),
		usedLatelyMs: USED_LATELY_MS,
		everyMs: SWEEP_EVERY_MS,
		most: how.most ?? SWEEP_MOST,
		// Whatever plain file lies there: node's entries, what it left
		// half-written, and the stamp an earlier harness swept by.
		named: () => true,
		within: true,
	};
}

/**
 * Whether a pass over the cache at `folder` is due at `now`: a folder
 * of this account's stands there, and no pass began within the hour.
 */
export function runtimeCompiledDue(
	folder: string,
	now: number,
): Promise<boolean> {
	return leastUsedDue(folder, now, SWEEP_EVERY_MS);
}

/**
 * Remove from `folder`, node's compile cache in the runtime folder,
 * each entry neither read nor written for a day, each version's folder
 * left with nothing, and then the least lately used past what the
 * cache may hold, unless a pass began within the hour or another
 * holds the folder. Never rejects. The walk holds the thread it runs
 * on.
 */
export function sweepRuntimeCompiled(
	folder: string,
	how: RuntimeSweep = {},
): Promise<LeastUsedAged> {
	return ageLeastUsed(folder, ruleOf(folder, how), how.now);
}
