/**
 * What a landing says of the parts of a scratch it laid and took
 * away, for the machine the session left to let go of the scratch it
 * kept (settle-scratch-parts.ts): `scratchPartsTaken`, in the
 * arrival's record and in its word home.
 *
 * A scratch past one archive crosses in parts (scratch-parts.ts),
 * and the machine it left kept it twice: the files where they stood
 * and the packed parts under `bulk/<that machine>/`. One session
 * moved between two cloud machines in December 2026 left 7,138,670,520
 * bytes of files there beside the 8 parts they were packed into, and
 * nothing took either. A scratch in one archive is let go on the
 * landing's word of the archive it took (scratch-taken.ts); this is
 * that word for parts.
 *
 * It is one sum and not a list: a done file names up to 4,096 parts,
 * and that many listed would pass what is read of a word home. It
 * says how many parts, their bytes in all, and the SHA-256 over a
 * line for each part in the done file's order: its name, its bytes
 * and the SHA-256 of them, parted by a byte of nothing. So it is of
 * no one file's bytes, and names every part's.
 *
 * It is said only by the laying that itself counted every part its
 * done file names against that file's bytes and sum, laid each to
 * its end with nothing left but files that stood newer, and took
 * each away ({@link partsTakenBy}). A laying taken up where an
 * earlier one stopped knows the parts before it only by the record
 * of them in the scratch (scratch-parts-record.ts), which a fenced
 * command of the hypha can write: it says no such word, and the
 * machine left keeps the scratch. That laying runs in the session's
 * own pi or as a node's run in the session's fence; the word of
 * either lies in the hypha's outbox, which a fenced command writes
 * as well, so it is a claim wherever it was said. What it is held
 * against is on the machine left: that machine's own parts, hashed
 * there, and its own done file.
 */

import { createHash } from "node:crypto";
import { isRecord } from "../record.ts";
import { WRITTEN_AT } from "./beside-record.ts";
import type { Part } from "./scratch-parts.ts";
import { laidWhole } from "./scratch-taken.ts";

/** What a record says of a late laying's parts, written anew each laying. */
export const OF_PARTS = ["scratchParts", "scratchPartsTaken"] as const;

/** The parts of a scratch as one sum: how many, their bytes, and the sum. */
export interface PartsSummed {
	/** How many parts the scratch went in. */
	readonly parts: number;
	/** The bytes of all of them. */
	readonly bytes: number;
	/**
	 * The SHA-256, in lower-case hex, over a line for each part in
	 * its done file's order: its name, its bytes and the SHA-256 of
	 * them, parted by a byte of nothing.
	 */
	readonly sha256: string;
}

/** That sum, and when the last of the parts was taken away. */
export interface PartsTaken extends PartsSummed {
	readonly at: string;
}

/** A sum, in lower-case hex. */
const SUM = /^[0-9a-f]{64}$/;

/** `parts`, in their done file's order, as one sum. */
export function partsSummed(parts: readonly Part[]): PartsSummed {
	const sum = createHash("sha256");
	let bytes = 0;
	for (const { file, bytes: holds, sha256 } of parts) {
		sum.update(`${file}\u0000${holds}\u0000${sha256}\n`);
		bytes += holds;
	}
	return { parts: parts.length, bytes, sha256: sum.digest("hex") };
}

/** Whether `count` is a whole number above nought. */
const isCount = (count: unknown): count is number =>
	typeof count === "number" && Number.isSafeInteger(count) && count > 0;

/**
 * `said` where it reads as a landing's word of parts taken: counts
 * above nought, a sum, and a time as a harness writes one.
 */
export function partsTakenIn(said: unknown): PartsTaken | undefined {
	if (!isRecord(said)) return undefined;
	const { parts, bytes, sha256, at } = said;
	if (!isCount(parts) || !isCount(bytes)) return undefined;
	if (typeof sha256 !== "string" || !SUM.test(sha256)) return undefined;
	if (typeof at !== "string" || !WRITTEN_AT.test(at)) return undefined;
	return { parts, bytes, sha256, at };
}

/**
 * What a laying that ended at `at` says of the `parts` its done
 * file names, having itself `taken` those it counted, laid to their
 * end and took away, in the order it did: their sum, or nothing
 * where it took another list than every one of them, as a laying
 * taken up from a record does, or `laid`, what it says of the
 * scratch, isn't that it was laid whole.
 */
export function partsTakenBy(
	parts: readonly Part[],
	taken: readonly Part[],
	laid: unknown,
	at: string,
): PartsTaken | undefined {
	if (!laidWhole(laid) || taken.length !== parts.length) return undefined;
	if (!parts.every((part, n) => part === taken[n])) return undefined;
	return { ...partsSummed(parts), at };
}
