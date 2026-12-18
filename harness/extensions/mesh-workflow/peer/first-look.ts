/**
 * When a start first looks at its steer inboxes: as soon as a turn
 * asked from them can be asked, and on no clock.
 *
 * Three things come first. Every extension has started, which pi says
 * by asking for resources once each `session_start` has answered, so a
 * turn the look asks goes out with the tools every extension settled,
 * as pi's own first prompt does (quest-workflow's first words wait
 * so). The start has read whether a pause was left for it: a look made
 * while that read went on took the Pause from under it, and the start
 * handed over what it had caught up on, asking its turn, before the
 * Pause was either read there or taken here. And no first prompt of
 * pi's is on its way, since pi refuses a second turn beside that one
 * and loses its words: the look is then made once that prompt is a
 * run, and what waited goes into the run or after it (afterFirstPrompt).
 * A start handed no words, as a wake from a park or a reload is, looks
 * as it ends, and what waited through a restart is a turn of its own.
 *
 * Until 18 December 2026 the look was made three seconds into every
 * start. A parked session a steer woke took the steer 2.8 to 3.0 s
 * after its pi was up, four times of four, and a first prompt slower
 * than three seconds would have lost its words to the look all the
 * same.
 */

import { withSession } from "../../../lib/core/session/index.ts";
import { afterFirstPrompt } from "../../../lib/internal/session/first-prompt.ts";

/** pi, as far as it says a session's start is over or its end. */
interface Starts {
	on(
		name: "resources_discover" | "session_shutdown",
		handler: () => void,
	): void;
}

/** The first look a start owes, until it is made or dropped. */
export interface FirstLook {
	/**
	 * Owes `look` for the start made now, whose read of what was left
	 * settles `known`. The look a start before it owed is dropped.
	 * `session` is the conversation the start is of, where it is known:
	 * the look is made as that one, whoever fires the hook it waits on,
	 * since a host keeps each conversation's first prompt apart.
	 */
	owe(known: Promise<void>, look: () => void, session?: string): void;
	/** Drops the look owed: its start is over, or the session ended. */
	drop(): void;
}

/** The first look of each start of the session `pi` speaks for. */
export function createFirstLook(pi: Starts): FirstLook {
	// The look owed once every extension has started, and what stops it
	// waiting after that, on the start's read and on pi's first prompt.
	let owed: (() => void) | undefined;
	let waits: (() => void) | undefined;
	const drop = (): void => {
		owed = undefined;
		waits?.();
		waits = undefined;
	};
	pi.on("session_shutdown", drop);
	// pi draws the session once every handler of this has answered, so
	// the look is begun in the turn of the loop after.
	pi.on("resources_discover", () => {
		const look = owed;
		owed = undefined;
		if (look) setImmediate(look);
	});
	return {
		owe(known, look, session) {
			drop();
			const wait = (): (() => void) =>
				session === undefined
					? afterFirstPrompt(look)
					: withSession(session, () =>
							afterFirstPrompt(() => withSession(session, look)),
						);
			owed = () => {
				// Ended or started again while what was left is read: not made.
				let dropped = false;
				waits = () => {
					dropped = true;
				};
				void known.then(() => {
					if (!dropped) waits = wait();
				});
			};
		},
		drop,
	};
}
