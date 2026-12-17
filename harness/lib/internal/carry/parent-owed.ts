/**
 * How an arrival's word home says its session's whole log has yet to
 * be laid, so that a program which knows nothing of a rolled log
 * still reads the machine left as one that holds something needed.
 *
 * A session starts on a rolled log, and its whole log follows it
 * (log-rolled.ts). Until that is laid where the session landed
 * (parent-laid.ts), the machine it left holds the only whole log.
 * Whoever lets that machine go decides by the arrival's word home,
 * and reads there what stayed of the hypha's scratch and may be
 * needed: the one list every such program reads, whatever its age.
 * A key of its own would be read by none older than this, which
 * would let the machine go with the log on it. So while the whole
 * log is owed, the word home names its file first among what stayed
 * and is needed, saying in its why that it is the session's log and
 * no part of its scratch, and counts it. The arrival's own record
 * and what the session is told of its scratch never hold it.
 *
 * Where the word home says nothing of a scratch, nothing is added:
 * such a word is read as one that doesn't say what stayed, and the
 * machine left is kept for that already.
 */

import type { ArrivalRecord } from "./arrival-record.ts";

/** Why a whole log named among what stayed is there. */
export const PARENT_OWED =
	"the earlier part of the session's log, no part of its scratch, which has yet to be laid where the session landed";

/**
 * `arrival`'s word of its scratch as it goes home: as it is, or,
 * where it names a whole log that no laying has said laid, with that
 * log's file first among what stayed and is needed.
 */
export function scratchSaidHome(
	arrival: Pick<ArrivalRecord, "scratch" | "parent" | "parentLaid">,
): ArrivalRecord["scratch"] {
	const { scratch, parent, parentLaid } = arrival;
	if (scratch === undefined || parent === undefined) return scratch;
	if (parentLaid !== undefined) return scratch;
	const owed = {
		path: parent.file,
		why: PARENT_OWED,
		needed: true,
		bytes: parent.bytes,
	};
	return {
		...scratch,
		stayed: [owed, ...scratch.stayed],
		stayedNeeded: scratch.stayedNeeded + 1,
	};
}
