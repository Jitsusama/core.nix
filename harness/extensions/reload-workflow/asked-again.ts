/**
 * A room's seat asked from outside to begin again on its own
 * conversation (lib/internal/reload/begin-again.ts), weighed as its
 * follower weighs a harness laid (`room.ts`), by the same checks, and
 * answered each time where it stands.
 *
 * An ask stands as a lay does. A check that doesn't pass by itself
 * (a room that keeps no conversation, a record or a folder a start
 * would miss, a tree that has moved, a start nothing says would begin
 * where the conversation was made) drops it, said with what would
 * satisfy it. What passes (a run, a fleet or a round out, a prompt,
 * its person at its window) is said once, and the seat goes by itself
 * at the first look or run's end that loses nothing. A command out is
 * waited on by no ask: the seat stops each as it goes, tells its
 * askers which, and its start tells its session. It goes whatever
 * harness is laid, since an ask is for a new process and not for
 * other code, and at once, in no place of a spread: whoever asks
 * several seats paces them.
 *
 * Each ask and each answer is written in the session's log as it is
 * said, so a runtime a reload made takes up what still stands, and
 * the start that follows a quit knows whom it owes word.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import {
	BEGIN_AGAIN_ENTRY,
	type BeginAgainAsk,
	type BeginAgainSaid,
	beginAgainNote,
	sayBeginAgain,
	standingAsksIn,
} from "../../lib/internal/reload/begin-again.ts";
import { heldByRun } from "../../lib/internal/session/free.ts";
import type { StoppedCall } from "../../lib/internal/session/restart-carries.ts";
import { isFromPerson } from "../../lib/mesh/steer-who.ts";

/**
 * How long an ask stands on what passes: past it the asker is told
 * what held it and the ask is dropped, so that a seat held for days
 * doesn't quit for an ask nobody remembers.
 */
export const STANDS_MS = 24 * 60 * 60_000;

/**
 * How many quits that didn't hold an ask stands through: each is said
 * to its asker twice, as it goes and as it stays, so a pi that can't
 * quit would otherwise write to it every minute for a day.
 */
export const QUITS_TRIED = 3;

/** A check that refuses an ask, and what would satisfy it. */
export interface Refused {
	readonly why: string;
	readonly mends?: string;
}

/** What weighing an ask takes from the seat's follower. */
export interface AskedSeat {
	readonly pi: Pick<ExtensionAPI, "appendEntry" | "events">;
	readonly now: () => number;
	/** When this process began, which tells its asks from an earlier one's. */
	readonly runs: number;
	/** The session's log, read once for what a reload left standing. */
	readonly branch: () => readonly unknown[];
	readonly session: string;
	/** The folder it runs in, where its start begins. */
	readonly folder: () => string;
	/** The first check that doesn't pass by itself, if one refuses. */
	readonly refuses: () => Refused | undefined;
	/**
	 * What starting again now would lose, if anything, as a run ends
	 * where `settled`; its person at its window counts where `own`.
	 */
	readonly holds: (settled: boolean, own: boolean) => string | undefined;
	/**
	 * Start the seat again, by the follower's own steps, for `askedBy`;
	 * answers why it stays where it does. Its person at its window keeps
	 * it where `own`.
	 */
	readonly go: (
		own: boolean,
		askedBy: readonly string[],
	) => Promise<string | undefined>;
	/** Whether its node is being asked or it is on its way out already. */
	readonly busy: () => boolean;
	/** What it has out that the start takes up, named, if anything. */
	readonly out: () => string | undefined;
	/** Why a start that found its runtime gone stayed: nothing is said of it. */
	readonly gone: string;
}

/** The asks a seat holds, and what its follower tells them. */
export interface Asked {
	/** Take `ask`, and weigh it now. */
	ask(ask: BeginAgainAsk): void;
	/** Weigh what stands again, as the follower looks or a run ends. */
	consider(settled: boolean): void;
	/**
	 * The seat quits now, having `stopped` those commands of its own to:
	 * every asker is told, and the log says when.
	 */
	left(stopped?: readonly StoppedCall[]): void;
	/** Its quit didn't hold: every asker is told it is up after all. */
	stayed(): void;
}

/** An ask as the seat holds it. */
interface Standing {
	readonly ask: BeginAgainAsk;
	readonly heardAt: number;
	/** What it was last told holds the seat. */
	told?: string;
	/** How many quits made for it didn't hold. */
	unheld: number;
}

/** Hold the asks made of `seat`, taking up what a reload left standing. */
export function answersAsks(seat: AskedSeat): Asked {
	const standing = new Map<string, Standing>();
	const keyOf = (ask: BeginAgainAsk) => `${ask.by}\n${ask.at}`;
	try {
		for (const { ask, heardAt } of standingAsksIn(seat.branch(), seat.runs)) {
			standing.set(keyOf(ask), { ask, heardAt, unheld: 0 });
		}
	} catch {
		// A log that can't be read leaves nothing standing.
	}
	let weighing = false;

	const note = (ask: BeginAgainAsk, is: "asked" | BeginAgainSaid["is"]) => {
		try {
			seat.pi.appendEntry(
				BEGIN_AGAIN_ENTRY,
				beginAgainNote(ask, is, seat.runs, seat.now()),
			);
		} catch {
			// A stale runtime has no log to write to.
		}
	};
	const say = (ask: BeginAgainAsk, said: BeginAgainSaid) => {
		note(ask, said.is);
		sayBeginAgain(seat.pi.events, ask, said);
	};
	// A refusal ends every ask that stands: each would meet the same check.
	const drop = (refused: Refused) => {
		for (const { ask } of standing.values()) {
			say(ask, { is: "stays", ...refused });
		}
		standing.clear();
	};
	// Told once, and once more where a run gave way to something the
	// asker can name and wait on: a hold that comes and goes at every
	// look would otherwise be a message each.
	const waits = (why: string) => {
		for (const one of standing.values()) {
			if (one.told !== undefined && !(heldByRun(one.told) && !heldByRun(why))) {
				continue;
			}
			one.told = why;
			say(one.ask, { is: "waits", why });
		}
	};
	const lapse = () => {
		for (const [key, one] of standing) {
			if (seat.now() - one.heardAt < STANDS_MS) continue;
			standing.delete(key);
			say(one.ask, {
				is: "stays",
				why: `it stood a day on what holds this session and that never ended (${one.told ?? "a run under way"})`,
				mends: "Ask again once that has ended",
			});
		}
	};
	// The person's own ask is their order, as an ordered carry is: only
	// a cell's ask waits out their being at its window.
	const own = () =>
		![...standing.values()].some(({ ask }) => isFromPerson(ask.by));
	// Who asks, as its session reads them, each once.
	const askedBy = () => [
		...new Set(
			[...standing.values()].map(({ ask }) =>
				isFromPerson(ask.by) ? "the person" : ask.by,
			),
		),
	];

	const weigh = async (settled: boolean): Promise<void> => {
		if (standing.size === 0 || weighing || seat.busy()) return;
		weighing = true;
		try {
			lapse();
			if (standing.size === 0) return;
			const refused = seat.refuses();
			if (refused !== undefined) {
				drop(refused);
				return;
			}
			const holds = seat.holds(settled, own());
			if (holds !== undefined) {
				waits(holds);
				return;
			}
			const stayed = await seat.go(own(), askedBy());
			// Leaving, said as it quit; or its runtime has gone, and the one
			// a reload made holds its asks.
			if (stayed === undefined || stayed === seat.gone) return;
			const after = seat.refuses();
			if (after !== undefined) drop(after);
			else waits(stayed);
		} catch {
			// A stale context belongs to a runtime that has gone.
		} finally {
			weighing = false;
		}
	};

	return {
		ask(ask) {
			const key = keyOf(ask);
			if (standing.has(key)) return;
			standing.set(key, { ask, heardAt: seat.now(), unheld: 0 });
			note(ask, "asked");
			void weigh(false);
		},
		consider(settled) {
			void weigh(settled);
		},
		left(stopped = []) {
			if (standing.size === 0) return;
			let folder: string;
			let out: string | undefined;
			try {
				folder = seat.folder();
				out = seat.out();
			} catch {
				// A stale runtime quits nothing, and tells nobody it does.
				return;
			}
			for (const { ask } of standing.values()) {
				say(ask, {
					is: "leaving",
					session: seat.session,
					folder,
					...(out === undefined ? {} : { out }),
					...(stopped.length === 0
						? {}
						: { stopped: stopped.map(({ id }) => id) }),
				});
			}
		},
		stayed() {
			for (const [key, one] of standing) {
				one.unheld += 1;
				if (one.unheld >= QUITS_TRIED) {
					standing.delete(key);
					say(one.ask, {
						is: "stays",
						why: `its quit didn't hold ${QUITS_TRIED} times running, so it is up as it was`,
						mends:
							"What would satisfy it: a pi whose quit holds, which its own log says what keeps; another ask tries again",
					});
					continue;
				}
				one.told =
					"its quit didn't hold, so it is up as it was, and it tries again by itself";
				say(one.ask, { is: "waits", why: one.told });
			}
		},
	};
}
