/**
 * A session's rows that hold an act for the person's word, kept
 * theirs to answer through its starts and its parks.
 *
 * A row lives in its session's process (lib/guardian/wanted.ts), so
 * whatever ends or rests that process has to be heard here: a start
 * raises again what the session's file keeps; a park names each row
 * on the bus and then lowers it, so the session's presence names what
 * it holds and no longer says and the person's daemon keeps the row on
 * their list (lib/internal/session/held-asks.ts); a park taken back
 * raises them again; and an answer that reaches a session their pick
 * woke before this extension has started has them raised for it,
 * since extensions start in no promised order. Each time the rows
 * stand again it says none rests, which lets the presence drop the
 * names in the record after the one that says the ask.
 *
 * A session with a row that has stood less than half a day still
 * refuses to park ({@link rowsHoldPark}): the row of a parked session
 * stays on the person's list only once their daemon and their
 * launcher read the names, and until both are live the refusal is all
 * that keeps a younger row there.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { type SessionRef, sessionKeyOf } from "../../lib/core/session/index.ts";
import {
	raiseKeptRows,
	restingAsks,
	restRows,
	rowsHoldPark,
	tellHeldThrough,
} from "../../lib/guardian/wanted.ts";
import {
	onHeldAsksDue,
	sayHeldAsks,
} from "../../lib/internal/session/held-asks.ts";
import {
	isParking,
	isParkUndone,
	PARK_ASK,
	PARK_UNDONE,
	PARKING,
} from "../../lib/internal/session/park.ts";
import { sessionRolledFrom } from "../../lib/internal/session/rolled-fork.ts";

/** What a pick on a row that held an act for the person's word is told as. */
const HELD_ANSWERED = "review-held-answered";

/**
 * Keep the rows of each session `pi` runs through its starts and its
 * parks. Answers what a start of a session calls with its context:
 * the bus hands a handler the event and nothing else, and what a park
 * is refused for is read from the session's context.
 */
export function heldRowsThrough(
	pi: ExtensionAPI,
): (ctx: ExtensionContext) => void {
	// A pick on a row is told to the session through this load, and
	// starts it on the act.
	const tell = (content: string) =>
		pi.sendMessage(
			{ customType: HELD_ANSWERED, content, display: true },
			// Into the run under way, since their yes runs from the pick.
			{ triggerTurn: true, deliverAs: "steer" },
		);
	// Raise what `session`'s file keeps and this process doesn't hold,
	// then say which rows still rest: none, unless one couldn't be said.
	const raise = (session: SessionRef, id: string, before?: string) => {
		tellHeldThrough(session, tell);
		raiseKeptRows(session, {}, before);
		sayHeldAsks(pi.events, id, restingAsks(session));
	};

	// The session this load last started, which a park names: on plain
	// pi one process keeps one session's rows, whichever id asks.
	let own: string | undefined;
	// A session doesn't park while a row of its holds an act for the
	// person's word, until every reader keeps the row of a parked one.
	let holdPark: ((ask: unknown) => void) | undefined;
	pi.events.on(PARK_ASK, (data: unknown) => holdPark?.(data));
	// The park itself: each row is named, and then says no more.
	pi.events.on(PARKING, (data: unknown) => {
		if (!isParking(data) || data.session !== own) return;
		const { session } = data;
		restRows(session, (held) => sayHeldAsks(pi.events, session, held));
	});
	// A park that failed part-way leaves the process running: its rows
	// stand again, as the asks they were.
	pi.events.on(PARK_UNDONE, (data: unknown) => {
		if (isParkUndone(data) && data.session === own) raise(own, own);
	});
	// An answer is about to be given to an approval of the session's,
	// which may be before this load has started it: the bus is the
	// session's own, so the one it names is the one this load serves.
	onHeldAsksDue(pi.events, (session) => {
		if (own === undefined || session === own) raise(session, session);
	});

	return (ctx) => {
		own = sessionKeyOf(ctx);
		holdPark = rowsHoldPark(ctx);
		// A row held before this start stands again, as it stood: a
		// session started again is another process, which holds none, and
		// the person's list would lose a row no key of theirs answered.
		// One whose log rolled onto this fresh one carries on under
		// another id, and takes the rows of the session it was.
		raise(
			ctx,
			sessionKeyOf(ctx),
			sessionRolledFrom(
				ctx.sessionManager.getBranch?.() ?? [],
				ctx.sessionManager.getHeader?.(),
			),
		);
	};
}
