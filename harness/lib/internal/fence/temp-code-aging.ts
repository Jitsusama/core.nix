/**
 * Keeping the compiled code pis share in the temporary folder bounded.
 * jiti keeps each file it compiles in the temporary folder's `jiti`,
 * named for the file's whole path, and never removes one. Every tree
 * and every install of the harness lies at a path of its own, so each
 * adds a set of a few thousand, and every hypha's temporary folder
 * links to the one cache (quest-workflow's scratch.ts). On 18 December
 * 2026 one cloud machine's held 410,550 files and 4.0 GB, none older
 * than three days, and another's 1.6 million.
 *
 * The rule: a file there neither read nor written for a week goes, and
 * while the files there hold more than 2 GiB on the disk, the least
 * lately read or written go first until they hold no more, but never
 * one read or written within the hour. So a file a pi is writing
 * stays, and a miss costs the next pi to load that file a compile and
 * a write. The week is the plain rule, and is all that bites on a
 * machine a person works at. The 2 GiB is what holds a machine that
 * lays many trees a day, where a week of them is several times that.
 * A read moves a file's time on the disks measured (ext4 mounted
 * relatime moves it once a day, a tmpfs at every read); on one that
 * moves none, a file in use goes a week after it was written, or
 * sooner past the 2 GiB, and is compiled again.
 *
 * Only a plain file named as jiti names a compiled one is taken, no
 * folder in the cache is entered, and the pass is the one every cache
 * of compiled code goes by (files/least-used.ts): no link followed or
 * removed, one pass on a machine at a time, an hour after the last
 * began, 20,000 files or 256 MiB at the most, so a cache far past its
 * bound drains over hours. What stays open is the instant between
 * jiti finding a file and reading it: a pi that loads a file unused
 * for a week in that instant fails that import.
 */

import {
	ageLeastUsed,
	type LeastUsedAged,
	type LeastUsedRule,
	leastUsedDue,
	leastUsedStamp,
} from "../files/least-used.ts";
import { PASS_MOST, type PassBudget } from "../files/pass.ts";

/** How long a compiled file may lie unread and unwritten. */
export const IDLE_IN_TEMP_MS = 7 * 24 * 60 * 60 * 1000;

/** The most the compiled files may hold on the disk. */
export const TEMP_CODE_MOST_BYTES = 2 * 1024 ** 3;

/** How long after one pass began the next is due. */
export const AGE_TEMP_EVERY_MS = 60 * 60 * 1000;

/** How lately a file was read or written for no pass to take it. */
export const USED_LATELY_MS = 60 * 60 * 1000;

/**
 * A compiled file as jiti names one: the source's folder and name, a
 * mark for each way it was compiled, eight hex digits of a hash of its
 * path, and the kind of module.
 */
const COMPILED = /\.[0-9a-f]{8}\.(?:mjs|cjs)x?$/u;

/** The stamp of the pass over the compiled code kept in `folder`. */
export function agedTempCodeStamp(folder: string): string {
	return leastUsedStamp(folder);
}

/** When a pass runs and what it takes; the defaults are the product's. */
export interface TempCodeAging {
	readonly now?: number;
	readonly idleMs?: number;
	readonly everyMs?: number;
	/** The most the compiled files may hold on the disk. */
	readonly mostBytes?: number;
	/** The most one pass takes before it stops. */
	readonly most?: PassBudget;
}

/** The rule a pass over jiti's cache goes by. */
function ruleOf(how: TempCodeAging): LeastUsedRule {
	return {
		idleMs: how.idleMs ?? IDLE_IN_TEMP_MS,
		mostBytes: how.mostBytes ?? TEMP_CODE_MOST_BYTES,
		usedLatelyMs: USED_LATELY_MS,
		everyMs: how.everyMs ?? AGE_TEMP_EVERY_MS,
		most: how.most ?? PASS_MOST,
		named: (name) => COMPILED.test(name),
	};
}

/**
 * Whether a pass over `folder` is due at `now`: a folder of this
 * account's stands there, and no pass began within the hour. One read
 * of a small file, for whatever starts the pass.
 */
export function tempCodePassDue(
	folder: string,
	now: number,
	everyMs: number = AGE_TEMP_EVERY_MS,
): Promise<boolean> {
	return leastUsedDue(folder, now, everyMs);
}

/**
 * Remove from `path`, the compiled code pis share in a temporary
 * folder, each file neither read nor written within `idleMs` of `now`,
 * and then the least lately used past `mostBytes`, unless a pass began
 * within `everyMs` or another holds the folder. It stops once it has
 * taken `most`. Never rejects: what can't be read or removed is left
 * for the next pass. The walk holds the thread it runs on.
 */
export function ageTempCode(
	path: string,
	how: TempCodeAging = {},
): Promise<LeastUsedAged> {
	return ageLeastUsed(path, ruleOf(how), how.now);
}
