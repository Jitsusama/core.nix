/**
 * What a session asked its person, as it ends for good.
 *
 * A want reaches the person's machine in its session's presence and
 * nowhere else, and what keeps their list there lets an ask go only
 * once its session is heard without it. A session that ended said so
 * with its wants still in its presence, so the ask stood on with
 * nothing left to take the answer: on 16 December 2026 three rows
 * held for the person's word stood on their list an hour and more
 * after the cells that raised them had ended. Joel, 11 December: "we
 * can't have things waiting on me that i can't interact with".
 *
 * So a session that ends for good by its own choice settles each ask
 * of the person's before its last word
 * (extensions/mesh-workflow/peer/asks-end.ts), and its presence says
 * none from then. Here is what is kept of them, so nothing asked is
 * lost silently: the line its hypha's Journey holds. A cell that ends
 * itself unfinished says them to its web first, in its remains
 * (remains.ts).
 *
 * Only an end the session chose takes them back: it ended itself, its
 * hypha's end ended it, or a quit was asked at its own window. A
 * signal that took it away, as a machine's reboot, a window closed
 * under it or a hold its node ends, is no choice of anyone's to close
 * what the person was asked (Joel, 14 December: «i just don't like
 * undelivered things being closed without me having a say»), and that
 * session may be started again and take the answer. Its record says
 * which it was ({@link endWasChosen}), and where the record can't say,
 * the asks stand as they did.
 *
 * Only what the presence said is named: one ask of each kind, the one
 * a list showed. A row held beneath another of its kind stays in its
 * session's file of rows (lib/guardian/kept-rows.ts), and is raised
 * again with the rest if that session is ever started again.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { parseSessionRecord } from "../internal/quest/sessions/session-registry.ts";
import type { Want } from "./want.ts";

/**
 * Whether the session `session` chose the end it is making, as its
 * record in the folder `sessions` says: the record stands open, or
 * says it quit. pi reports a signal as a quit, and the record is
 * stamped signalled in the same dispatch the signal arrives in
 * (quest-workflow's signal-stamp.ts), so this is read once that
 * dispatch is over. A session with no record, or one that can't be
 * read, can't be told from one a signal took, and chose nothing.
 */
export function endWasChosen(session: string, sessions: string): boolean {
	try {
		const record = parseSessionRecord(
			JSON.parse(readFileSync(join(sessions, `${session}.json`), "utf8")),
		);
		if (record === undefined) return false;
		return record.endReason === undefined || record.endReason === "quit";
	} catch {
		// No record to read: nothing says the end was chosen.
		return false;
	}
}

/**
 * One thing a session asked its person: its line, and since when. One
 * their own machine answers for them, as a secret's ask sent home is,
 * is none of these (a peer's `asks`, peer.ts), and stands as it was.
 */
export type PersonAsk = Pick<Want, "kind" | "said" | "since">;

/** A time to the minute, as «2026-12-16T16:36Z». */
const minute = (at: string) => `${at.slice(0, 16)}Z`;

/** Each ask in its own words and since when, as one phrase. */
export function asksNamed(asks: readonly PersonAsk[]): string {
	return asks
		.map((ask) => `«${ask.said}» (asked ${minute(ask.since)})`)
		.join(" | ");
}

/**
 * The line a hypha's Journey keeps of what its cell `cell` asked the
 * person as its session ended for good, or nothing where it asked
 * nothing.
 */
export function asksEndedLine(
	cell: string,
	asks: readonly PersonAsk[],
): string | undefined {
	if (asks.length === 0) return undefined;
	const things = asks.length === 1 ? "1 thing" : `${asks.length} things`;
	return `Its cell ${cell} ended for good while it asked the person ${things}, which left their list with it, since no session is left to take an answer: ${asksNamed(asks)}.`;
}
