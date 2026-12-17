/**
 * What the record a held log stands on carries of the turns it leaves
 * on disk, so what reads the log the manager holds reads as it would
 * from the whole of it: the spend and the first prompt of those turns,
 * whether the person spoke in the log, which approvals taken back
 * they have spoken since, and what the mesh says of their writing:
 * that they wrote in those turns, and when they last did.
 *
 * The last two are what a post in the person's name is decided by
 * (lib/internal/session/person-behind.ts, approvals.ts). A roll says
 * them in its record; nothing rolls a hosted conversation, whose log
 * is held in part at each compaction instead, so the record held in
 * place of what is left out says them here. Without them a review the
 * person asked for was refused once the conversation compacted
 * between the ask and the post.
 *
 * The mesh's word is what a roll says under its name (the roll's
 * handler in extensions/mesh-workflow/peer/runs.ts), and a start
 * reads it where the log it holds shows no line of theirs. A hosted
 * conversation's presence goes as it ends, so without it one opened
 * again after a compaction read as undriven, and said no time they
 * last wrote or the time of a roll long before.
 */

import {
	compactionHistory,
	FIRST_PROMPT_CARRY,
} from "../../lib/compaction/history.ts";
import { isRecord } from "../../lib/internal/record.ts";
import { FREED_CARRY, freedIn } from "../../lib/internal/session/approvals.ts";
import { isPersonWords } from "../../lib/internal/session/driven.ts";
import {
	personSpokeIn,
	SPOKE_CARRY,
} from "../../lib/internal/session/person-behind.ts";
import {
	type Entry,
	type RolloverRecord,
	rolledFrom,
} from "../../lib/internal/session/rollover.ts";
import { personLastWroteAt } from "../../lib/internal/session/said-line.ts";
import {
	SPEND_CARRY,
	spentOnBranch,
} from "../../lib/internal/spend/session-spend.ts";
import { MESH_CARRY, spokenBeforeRoll } from "../../lib/mesh/own-window.ts";

/**
 * The mesh's word for a record that stands in for `left`, where a
 * line of the person's is among them: what the latest record there
 * said, and over it that they wrote, and when they last did. Nothing
 * where they wrote none, so that record's word stands as it is.
 */
function meshWordOf(left: readonly Entry[]): { [MESH_CARRY]?: unknown } {
	if (!left.some(isPersonWords)) return {};
	const before = rolledFrom(left)?.carried[MESH_CARRY];
	// A line of theirs lies after the record before it, so its date is
	// the later; one with no date leaves that record's time as it is.
	const at = personLastWroteAt(left) ?? spokenBeforeRoll(left);
	return {
		[MESH_CARRY]: {
			...(isRecord(before) ? before : {}),
			driven: true,
			...(at === undefined ? {} : { spoken_at: new Date(at).toISOString() }),
		},
	};
}

/**
 * What the record carries where the view of `branch` leaves `left` on
 * disk. What an earlier record carried is read from the latest record
 * among those left, a lookalike included, as a whole open of the log
 * reads it, so the view and the whole log carry the same values.
 */
export function keptCarry(
	branch: readonly Entry[],
	left: readonly Entry[],
): RolloverRecord["carried"] {
	// The turn that paid the session's first prompt may be left on disk,
	// so the compaction trigger reads that prompt from here.
	const { firstPromptTokens } = compactionHistory(left);
	const freed = freedIn(branch);
	return {
		...rolledFrom(left)?.carried,
		...meshWordOf(left),
		[SPEND_CARRY]: { spend: spentOnBranch(left) },
		...(firstPromptTokens === null
			? {}
			: { [FIRST_PROMPT_CARRY]: { firstPromptTokens } }),
		// A host's command line is its own and no conversation's words, and
		// no node is asked of a hosted conversation's start, so every line
		// of the person's in the log counts.
		[SPOKE_CARRY]: personSpokeIn(branch, [], false),
		...(freed ? { [FREED_CARRY]: freed } : {}),
	};
}
