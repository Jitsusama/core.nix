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
 * session may be started again and take the answer. So may one its
 * host stopped, a held pi that quit at nobody's ask, and one that
 * carried to another machine. Who asked the quit and the session's
 * record say which it was ({@link endWasChosen}), and where they
 * can't say, the asks stand as they did.
 *
 * Only an act held for the person's word is taken back, since nobody
 * is left to do it. A question, an answer left to read and a blocked
 * line truly want their word, so they stand and pass to the next
 * session of the hypha (VV0WMB's rulings, 16 December 2026).
 *
 * Only what the presence said is named: one ask of each kind, the one
 * a list showed. A row held beneath another of its kind stays in its
 * session's file of rows (lib/guardian/kept-rows.ts), and is raised
 * again with the rest if that session is ever started again.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { parseSessionRecord } from "../internal/quest/sessions/session-registry.ts";
import { KEY_QUITS } from "../internal/session/quit-asker.ts";
import type { Want } from "./want.ts";

/** A session's quit, as far as the session itself can tell of it. */
export interface SessionEnd {
	readonly session: string;
	/** The folder of session records. */
	readonly sessions: string;
	/** Who named a plain pi's quit (quit-asker.ts), or nobody. */
	readonly asker: string | undefined;
	/** Whether a host holds the conversation, which names no asker. */
	readonly hosted: boolean;
	/** Whether a carry held the session as its close landed. */
	readonly carried: boolean;
}

/**
 * How the askers that end a session for good by a choice open: its
 * own mesh_end, a Close steered to it, and its own end of its hypha
 * (end-self.ts, pausing.ts and quest-workflow's ends-with-quest.ts).
 * An asker that opens otherwise chose nothing here, so a new one
 * keeps the asks until it is named; a hypha another session ended is
 * such a one still.
 */
const CHOSEN = ["mesh_end from ", "Close ", "itself, having "];

/** Whether who asked a plain pi's quit chose its end for good. */
function askerChose(asker: string | undefined): boolean {
	if (asker === undefined) return false;
	if (Object.values<string>(KEY_QUITS).includes(asker)) return true;
	return CHOSEN.some((opening) => asker.startsWith(opening));
}

/**
 * How the record of `session` in the folder `sessions` says it ended:
 * `open` where it still stands, or nothing where none can be read.
 */
function endRecorded(session: string, sessions: string): string | undefined {
	try {
		const record = parseSessionRecord(
			JSON.parse(readFileSync(join(sessions, `${session}.json`), "utf8")),
		);
		return record === undefined ? undefined : (record.endReason ?? "open");
	} catch {
		// No record to read: nothing says how it ended.
		return undefined;
	}
}

/**
 * Whether the session chose the quit it is making. One that carried
 * asks on where it went. A plain pi chose where the person's keys, a
 * mesh_end, a Close or its hypha's end asked the quit and its record
 * stands open or says it quit: pi reports a signal as a quit, and the
 * record is stamped signalled in the dispatch the signal arrives in
 * (quest-workflow's signal-stamp.ts), so this is read once that
 * dispatch is over. A host names no asker, so there only a record
 * that says it quit, which a close stamps and a stop never does, is
 * a choice. Anything else can't be told from an end that carries the
 * session on, and chose nothing.
 */
export function endWasChosen(end: SessionEnd): boolean {
	if (end.carried) return false;
	const recorded = endRecorded(end.session, end.sessions);
	if (end.hosted) return recorded === "quit";
	if (recorded !== "open" && recorded !== "quit") return false;
	return askerChose(end.asker);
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
