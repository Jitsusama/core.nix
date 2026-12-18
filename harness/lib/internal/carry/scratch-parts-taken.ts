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
 *
 * An arrival of the same carry asked again finds every part laid
 * and gone, and writes its record anew. {@link partsTakenBefore} is
 * what it reads first: the earlier record's word of them taken,
 * which it carries on, as an archive's is (scratch-taken.ts).
 */

import { createHash } from "node:crypto";
import { basename, dirname } from "node:path";
import { isRecord } from "../record.ts";
import { CLOCKS_DIFFER_MS } from "./arrival-home.ts";
import { recordRead } from "./arrival-record.ts";
import { WRITTEN_AT } from "./beside-record.ts";
import type { Handover } from "./handover.ts";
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

/**
 * What the record of an earlier arrival of the carry `handover`,
 * whose handover folder here is `from`, says of its `parts` taken:
 * that word, where the record is of an arrival from that machine
 * that came no earlier than the done file and laid the scratch
 * whole, and the word is the sum of those very parts. Nothing where
 * there is no such record or it says none: an arrival asked again
 * then says none either.
 */
export function partsTakenBefore(
	handover: Handover,
	from: string,
	parts: readonly Part[],
): PartsTaken | undefined {
	let record: unknown;
	try {
		record = recordRead(dirname(dirname(from)), handover.session);
	} catch {
		// No record of an arrival before this one, or none that reads.
		return undefined;
	}
	if (!isRecord(record) || record.whole !== true) return undefined;
	if (record.from !== basename(from) || !laidWhole(record.scratch)) {
		return undefined;
	}
	const came = Date.parse(String(record.at));
	if (!(Date.parse(String(handover.at)) <= came + CLOCKS_DIFFER_MS)) {
		return undefined;
	}
	const taken = partsTakenIn(record.scratchPartsTaken);
	const own = partsSummed(parts);
	return taken !== undefined &&
		taken.parts === own.parts &&
		taken.bytes === own.bytes &&
		taken.sha256 === own.sha256
		? taken
		: undefined;
}
