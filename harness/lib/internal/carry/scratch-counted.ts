/**
 * What a scratch holds in all, as one sum: its files counted, their
 * bytes, and the SHA-256 of each path with its size.
 *
 * A carry that follows a pass sent ahead (scratch-ahead.ts) says it
 * in its done file, from its last walk with the session's jobs
 * stopped, and the arrival counts the folder sent ahead against it
 * before a file is placed (scratch-ahead-placed.ts). What it
 * counted is kept in its record of the arrival, under `counted`,
 * only where every file was then placed: whoever turns the machine
 * the session left down reads there that every file the carry
 * named stands where it landed, and compares nothing by hand.
 * Where a file stayed, as one that stands newer in the scratch
 * does, the record says no count, and names what stayed as needed.
 *
 * The sum is of names and sizes, and of no file's bytes: summing
 * five gibibytes at the move would cost the seconds a scratch is
 * sent ahead to save. What each file holds was held by the sum of
 * the part that brought it, checked once as its pass was laid. So
 * a file written again at the same size where the leaving side's
 * look missed it, which tells one by its size, its two times and
 * its place on the disk (scratch-ahead.ts's `signatureOf`), or one
 * edited at the same length in the passes' folder at the landing,
 * which lies in a scratch a fenced command of the hypha can write,
 * is placed under a count that reads whole. A carry that packs its
 * scratch whole reads every byte with its session's jobs stopped.
 */

import { createHash } from "node:crypto";
import { isRecord } from "../record.ts";

/** What a scratch holds in all, and the sum that says so. */
export interface Whole {
	readonly files: number;
	readonly bytes: number;
	/** The SHA-256, in lower-case hex, of each path and size, sorted. */
	readonly sha256: string;
}

/**
 * What `files` hold in all, each a path and its bytes, in whatever
 * order they come: the count, the bytes of all, and the SHA-256 of
 * each path with its size, a line each, sorted by path. Two
 * scratches that hold the same files at the same sizes say the
 * same one; what each file holds is held by the sum of the part
 * that brought it.
 */
export function wholeOf(files: Iterable<readonly [string, number]>): Whole {
	const sorted = [...files].sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0));
	const hash = createHash("sha256");
	let bytes = 0;
	for (const [path, size] of sorted) {
		hash.update(`${path}\u0000${size}\n`);
		bytes += size;
	}
	return { files: sorted.length, bytes, sha256: hash.digest("hex") };
}

/** A sum, in lower-case hex. */
const SUM = /^[0-9a-f]{64}$/;

/** Whether `count` is a whole number from nought up. */
function isCount(count: unknown): count is number {
	return typeof count === "number" && Number.isSafeInteger(count) && count >= 0;
}

/** `said` where it reads as what a scratch holds in all. */
export function wholeIn(said: unknown): Whole | undefined {
	if (!isRecord(said)) return undefined;
	const { files, bytes, sha256 } = said;
	if (!isCount(files) || !isCount(bytes)) return undefined;
	if (typeof sha256 !== "string" || !SUM.test(sha256)) return undefined;
	return { files, bytes, sha256 };
}

/**
 * What an arrival's word of a scratch says it counted, where the
 * scratch was sent ahead and placed.
 */
export interface Counted {
	/**
	 * What the folder sent ahead was counted to hold before it was
	 * placed, which is what its done file says the scratch held in
	 * all; left out where a file of it stayed and wasn't placed.
	 */
	readonly counted?: Whole;
}

/** The count `scratch`, a record's word of a scratch, says; none where it says none. */
export function countedIn(scratch: unknown): Counted {
	const counted = isRecord(scratch) ? wholeIn(scratch.counted) : undefined;
	return counted === undefined ? {} : { counted };
}
