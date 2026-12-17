/**
 * The approvals of a session that stand on its person's list as a
 * reply of its ends on an ask, read for the send-back that weighs
 * that ask (settle-first.ts).
 *
 * An approval stands two ways. An act a guard holds for their word
 * is a row the session keeps in its file (`lib/guardian/kept-rows.ts`):
 * the call was refused, the run went on, and the reply that ends it
 * is the one that asks them to let it through. A panel standing in
 * the session's window is the other, where a run ends beside one.
 * Each is said by what it asks and when it was first asked, which is
 * the start its row shows them.
 *
 * Nothing here decides whether the ask is the approval's: the
 * send-back says what stands and the session says which it is.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { type KeptRow, readKeptRows } from "../../lib/guardian/kept-rows.ts";
import {
	type StandingAsk,
	standingAsks,
} from "../../lib/guardian/unanswered.ts";
import {
	beforeAsking,
	type SettleFirstMemory,
	type StandingApproval,
	settleFirstText,
} from "./settle-first.ts";

/** Where a session's standing approvals are read. */
export interface ApprovalReads {
	/** The rows `session` keeps for their word. */
	rows?(session: string): readonly KeptRow[];
	/** The approval panels standing in this session. */
	panels?(): readonly StandingAsk[];
}

/**
 * The approvals of `session` that stand on its person's list: each
 * act it holds for their word that they have not left, or whose row
 * stands again after they did, then each panel standing. None where
 * the session has no name yet; a file that can't be read says none.
 */
export function approvalsStanding(
	session: string | undefined,
	{ rows = readKeptRows, panels = standingAsks }: ApprovalReads = {},
): StandingApproval[] {
	let kept: readonly KeptRow[] = [];
	try {
		kept = session === undefined ? [] : rows(session);
	} catch {
		// Unread, no row is known to stand: the ask is weighed as any is.
	}
	const stands = kept.filter((row) => row.left !== true || row.back === true);
	return [
		...stands.map(({ what, at }) => ({ what, since: at })),
		...panels().map(({ title, since }) => ({ what: title, since })),
	];
}

/**
 * Decide what follows a run that ended asking `asked`, as
 * {@link beforeAsking} does, with the approvals `stands` reads said
 * in the words it is sent back with. They are read only for a run
 * that is sent back, and never where the caller gives `words` of its
 * own, as it does where no person is there to be asked.
 */
export function beforeAskingBeside(
	stands: () => readonly StandingApproval[],
	asked: string | undefined,
	memory: SettleFirstMemory,
	words?: (asked: string, earlier: boolean) => string,
	earlier = false,
): string | undefined {
	const said =
		words ??
		((line: string, before: boolean) =>
			settleFirstText(line, before, stands()));
	return beforeAsking(asked, memory, said, earlier);
}

/** {@link beforeAskingBeside}, reading the approvals of `ctx`'s session. */
export function besideApprovals(
	ctx: ExtensionContext,
): (
	asked: string | undefined,
	memory: SettleFirstMemory,
	words?: (asked: string, earlier: boolean) => string,
	earlier?: boolean,
) => string | undefined {
	const stands = () => approvalsStanding(ctx.sessionManager.getSessionId());
	return (asked, memory, words, earlier) =>
		beforeAskingBeside(stands, asked, memory, words, earlier);
}
