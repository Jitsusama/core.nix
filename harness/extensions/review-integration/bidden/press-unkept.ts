/**
 * A press to post that a session was told of and their node holds
 * none of: the line kept for it.
 *
 * The person's surface asks their node to keep a press before it
 * tells the session, so a session told they pressed to post finds
 * the bidding at its own node and the review goes. Where the node
 * that serves the session hears of it late, or not at all, the
 * publish is held as before and the session says so once in its
 * reply, which nothing can count. That is an answer of theirs a
 * session did not get, so each is kept in the session's log under
 * {@link UNKEPT_ENTRY}, naming the change, once for each telling.
 */

import { isRecord } from "../../../lib/internal/record.ts";
import { POST_IT } from "../../../lib/internal/session/held-review.ts";
import { pickedIn } from "../../../lib/mesh/looks/picked.ts";

/** The session-log entry a press told and not kept is written under. */
export const UNKEPT_ENTRY = "review-press-unkept";

/** A press to post told to the session that their node holds none of. */
export interface Unkept {
	/** The change, spelled as a bidding on it is. */
	readonly change: string;
	/** When the session was told of the press. */
	readonly told: number;
}

/** Whether the log `branch` keeps a line for the telling at `told`. */
function keptFor(
	branch: readonly unknown[],
	change: string,
	told: number,
): boolean {
	return branch.some(
		(entry) =>
			isRecord(entry) &&
			entry.type === "custom" &&
			entry.customType === UNKEPT_ENTRY &&
			isRecord(entry.data) &&
			entry.data.change === change &&
			entry.data.told === told,
	);
}

/**
 * What the person last picked on the row that opens `file`, as the log
 * `branch` tells it after `since`, each entry dated by `writtenAt`:
 * the label of their press, kept at their node or not. Nothing where
 * the session was told of no pick on that row since.
 */
export function toldPick(
	branch: readonly unknown[],
	file: string,
	since: number,
	writtenAt: (entry: unknown) => number | undefined,
): string | undefined {
	for (let place = branch.length - 1; place >= 0; place -= 1) {
		const entry = branch[place];
		const pick = pickedIn(entry);
		if (pick?.target !== file) continue;
		const told = writtenAt(entry);
		if (told === undefined) continue;
		// The newest telling decides: one from before the showing was
		// for a row that stood then.
		return told > since ? pick.label : undefined;
	}
	return undefined;
}

/**
 * The newest telling in the log `branch`, written after `since`, that
 * the person pressed to post on the row that opens `file`, a review
 * of `change`, each entry dated by `writtenAt`. Nothing where the
 * session was told of none since, or a line is kept for it already.
 * The caller says whether their node holds the press.
 */
export function unkeptPress(
	branch: readonly unknown[],
	change: string,
	file: string,
	since: number,
	writtenAt: (entry: unknown) => number | undefined,
): Unkept | undefined {
	for (let place = branch.length - 1; place >= 0; place -= 1) {
		const entry = branch[place];
		const pick = pickedIn(entry);
		if (pick?.label !== POST_IT || pick.target !== file) continue;
		const told = writtenAt(entry);
		if (told === undefined) continue;
		// The newest telling decides: one from before the showing was
		// for a row that stood then.
		if (told <= since || keptFor(branch, change, told)) return undefined;
		return { change, told };
	}
	return undefined;
}
