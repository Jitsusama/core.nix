/**
 * What the record a held log stands on carries of the turns it leaves
 * on disk, so what reads the log the manager holds reads as it would
 * from the whole of it: the spend and the first prompt of those turns,
 * whether the person spoke in the log, and which approvals taken back
 * they have spoken since.
 *
 * The last two are what a post in the person's name is decided by
 * (lib/internal/session/person-behind.ts, approvals.ts). A roll says
 * them in its record; nothing rolls a hosted conversation, whose log
 * is held in part at each compaction instead, so the record held in
 * place of what is left out says them here. Without them a review the
 * person asked for was refused once the conversation compacted
 * between the ask and the post.
 */

import {
	compactionHistory,
	FIRST_PROMPT_CARRY,
} from "../../lib/compaction/history.ts";
import { FREED_CARRY, freedIn } from "../../lib/internal/session/approvals.ts";
import {
	personSpokeIn,
	SPOKE_CARRY,
} from "../../lib/internal/session/person-behind.ts";
import {
	type Entry,
	type RolloverRecord,
	rolledFrom,
} from "../../lib/internal/session/rollover.ts";
import {
	SPEND_CARRY,
	spentOnBranch,
} from "../../lib/internal/spend/session-spend.ts";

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
