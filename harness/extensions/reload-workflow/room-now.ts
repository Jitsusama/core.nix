/**
 * A room's seat asked by a carry to start again now on the harness
 * its node laid: what its follower answers the ask with
 * (lib/internal/reload/start-again.ts), as follow-now.ts says what an
 * install's follower does.
 *
 * An idle seat waits its place in a spread, and one at rest its hour
 * (room.ts). An ordered carry can't wait those out, and a seat that
 * leaves on a harness its node left long ago may lack the fix for
 * what its carry meets. So the carry asks, and a seat past the bar
 * starts again at once, by the checks any start of its passes,
 * leaving the order for the start to take up.
 *
 * Inside the bar it stays, with nothing to say, and the carry goes on
 * the code the seat runs (lib/internal/reload/lacked.ts): a start
 * made here first would spend seconds of the move on a machine the
 * seat is leaving. A seat that has quit already for a start is
 * waited for all the same, one whose node is being asked says so,
 * as before, and one whose lag can't be read starts again, as before.
 *
 * A seat just thawed from a park its node froze it at is past the bar
 * whatever its lag: frozen, it would have woken from that park on the
 * harness laid, so it starts again on it now (park-workflow's freeze.ts).
 */

import type { Lag } from "../../lib/internal/reload/lacked.ts";
import type {
	StartAgain,
	StartAgainAnswer,
} from "../../lib/internal/reload/start-again.ts";

/** The follower's own hands, as an ask to start again now needs them. */
export interface SeatHands {
	/** Whether this pi has quit for its node to start it again. */
	leaving(): boolean;
	/** Why it can be asked nothing for now, where it can't. */
	busy(): string | undefined;
	/**
	 * The harness laid, where it is another than the seat runs, and
	 * what keeps the seat from starting again on it, where something does.
	 */
	judge(): { readonly laid?: string; readonly why?: string };
	/** Where the seat stands against the bar, read after `judge`. */
	lag(): Lag;
	/**
	 * Start again on `laid`, running `before` just ahead of the quit;
	 * answers why the seat stays, where it does.
	 */
	go(laid: string, before?: () => void): Promise<string | undefined>;
}

/** What answers an ask to start the seat again now, through `hands`. */
export function startsNow(hands: SeatHands): StartAgain["now"] {
	return async (before, _behind, past): Promise<StartAgainAnswer> => {
		if (hands.leaving()) {
			try {
				before?.();
			} catch {
				// It quits all the same, and what its first ask left is there.
			}
			return { leaving: true };
		}
		const busy = hands.busy();
		if (busy !== undefined) return { leaving: false, why: busy };
		const { laid, why } = hands.judge();
		// Inside the bar it goes as it is, whatever would keep it here.
		if (laid === undefined || (past !== true && hands.lag() === "inside")) {
			return { leaving: false };
		}
		if (why !== undefined) return { leaving: false, why };
		const stayed = await hands.go(laid, before);
		return stayed === undefined
			? { leaving: true }
			: { leaving: false, why: stayed };
	};
}
