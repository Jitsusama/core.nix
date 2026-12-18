/**
 * A session's rows that hold an act for the person's word, kept
 * theirs to answer through its starts and its parks.
 *
 * A row lives in its session's process (wanted.ts), so whatever ends
 * or rests that process has to be heard by the extension that keeps
 * the rows, review-integration, which calls this once as it loads: a
 * start raises again what the session's file keeps; a park names
 * each row on the bus and then lowers it, so the session's presence
 * names what it holds and no longer says and the person's daemon
 * keeps the row on their list (lib/internal/session/held-asks.ts); a
 * park taken back raises them again; and an answer that reaches a
 * session their pick woke before that extension has started has them
 * raised for it, since extensions start in no promised order. Each
 * time the rows stand again it says none rests, which lets the
 * presence drop the names in the record after the one that says the
 * ask. Between a park's word and the park taken back nothing is
 * raised, whatever asks: an answer taken off the inbox then finds
 * the row lowered and waits for the wake.
 *
 * Every park rests its rows, one its wake follows at once too, as a
 * host drains or a room starts on a new harness: the names carry the
 * row over the gap between the two processes. A reader of presences
 * that knows no names loses the row from the park's word until the
 * start that follows raises it, where it used to lose it from the
 * next process's first record.
 *
 * A session with a row that has stood less than half a day still
 * refuses a park nothing wakes at once ({@link rowsHoldPark}): the
 * row of a parked session stays on the person's list only once their
 * daemon reads the names, and until it is live on their machine the
 * refusal is all that keeps a younger row there through such a park.
 *
 * Their yes on a row may be one their daemon kept while the session
 * was parked or its node was off (lib/mesh/steer-kept.ts). The line
 * that tells the session of the pick starts it on the act, so that
 * line says when the yes was given and how long it was kept, after
 * its own words and before the call is made again: a message after
 * it was read once the act was done.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { type SessionRef, sessionKeyOf } from "../core/session/index.ts";
import { keptAtTake } from "../internal/session/given-by.ts";
import { onHeldAsksDue, sayHeldAsks } from "../internal/session/held-asks.ts";
import {
	isParking,
	isParkUndone,
	PARK_ASK,
	PARK_UNDONE,
	PARKING,
} from "../internal/session/park.ts";
import { sessionRolledFrom } from "../internal/session/rolled-fork.ts";
import {
	raiseKeptRows,
	restingAsks,
	restRows,
	rowsHoldPark,
	tellHeldThrough,
} from "./wanted.ts";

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
	// starts it on the act: with the age of an answer kept before it
	// was handed on, which the take that tells it is being given.
	const tell = (told: string) =>
		pi.sendMessage(
			{
				customType: HELD_ANSWERED,
				content: `${told}${keptAtTake()}`,
				display: true,
			},
			// Into the run under way, since their yes runs from the pick.
			{ triggerTurn: true, deliverAs: "steer" },
		);
	// Raise what `session`'s file keeps and this process doesn't hold,
	// then say which rows still rest: none, unless one couldn't be said.
	// Nothing is said where `unsaid`: a load that has started no
	// session can't tell a session with no row from one whose rows it
	// has yet to take.
	const raise = (
		session: SessionRef,
		id: string,
		before?: string,
		unsaid = false,
	) => {
		tellHeldThrough(session, tell);
		raiseKeptRows(session, {}, before);
		if (!unsaid) sayHeldAsks(pi.events, id, restingAsks(session));
	};

	// The session this load last started, which a park names: on plain
	// pi one process keeps one session's rows, whichever id asks.
	let own: string | undefined;
	// Whether its park is under way: its rows rest until the wake.
	let parking = false;
	// A session doesn't park while a row of its holds an act for the
	// person's word, until every reader keeps the row of a parked one.
	let holdPark: ((ask: unknown) => void) | undefined;
	pi.events.on(PARK_ASK, (data: unknown) => holdPark?.(data));
	// The park itself: each row is named, and then says no more.
	pi.events.on(PARKING, (data: unknown) => {
		if (!isParking(data) || data.session !== own) return;
		const { session } = data;
		parking = true;
		restRows(session, (held) => sayHeldAsks(pi.events, session, held));
	});
	// A park that failed part-way leaves the process running: its rows
	// stand again, as the asks they were.
	pi.events.on(PARK_UNDONE, (data: unknown) => {
		if (!isParkUndone(data) || data.session !== own) return;
		parking = false;
		raise(own, own);
	});
	// An answer is about to be given to an approval of the session's,
	// which may be before this load has started it: the bus is the
	// session's own, so the one it names is the one this load serves.
	// Before its start nothing is said of what rests: a session whose
	// log rolled keeps its rows under the id it had until the start
	// takes them, and the start says what stands.
	onHeldAsksDue(pi.events, (session) => {
		if (parking) return;
		if (own === undefined) raise(session, session, undefined, true);
		else if (session === own) raise(session, session);
	});

	return (ctx) => {
		own = sessionKeyOf(ctx);
		parking = false;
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
