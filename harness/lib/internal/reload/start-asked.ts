/**
 * A start a session asked for with the reload tool, from the ask until
 * it is made or the session stays, and whether one waits.
 *
 * On a room a reload onto a tree is a start: the seat asks its node to
 * start it again as the run that asked ends, and stays where a run is
 * under way or a job's end is unsaid by then
 * (extensions/reload-workflow/room.ts). Away mode sends a run back to
 * work as it ends, by a job whose result begins the next run at once.
 * A session whose person was away asked for such a start and it was
 * never made: each time, the seat found the run its send-back began
 * and that job out (3Y8S66, counted 18 December 2026).
 *
 * So the seat keeps its ask here, and leaves in the reload's slot
 * whether one waits. Away mode asks, and holds its send-back in the
 * log while one does (extensions/away-workflow/held-back.ts); the
 * seat's follower keeps a job's result unsent over the same stretch.
 *
 * One waits while the run that asked is under way, while its node is
 * asked, and once the seat is on its way out. A run's end the seat
 * never made a start at, as when its node was being asked for another,
 * leaves the ask kept for the next run's end and waiting for nothing:
 * what was held is then sent, and the run it begins ends in a start.
 */

import { reloadSlot } from "./slot.ts";

/** What a start kept here needs of its seat. */
export interface StartSeat<Asked> {
	/** Whether a run has started since the last one settled. */
	underWay(): boolean;
	/** Whether the seat has ended its pi for its node to start it again. */
	leaving(): boolean;
	/** Make the start: why the seat stayed, or nothing once it is leaving. */
	make(asked: Asked): Promise<string | undefined>;
	/** Tell the session why the start it asked for wasn't made. */
	stayed(asked: Asked, why: string): void;
}

/** The start a session asked for, kept for its seat. */
export interface StartAsked<Asked> {
	/** Keep `asked` for the end of the run that asked: the last ask made. */
	ask(asked: Asked): void;
	/** Drop one kept, as a run stopped drops it: whether one was. */
	drop(): boolean;
	/** The run under way has ended: make the start kept, if one is. */
	runEnded(): boolean;
	/** Whether one waits: for its run's end, on its node, or on its quit. */
	waits(): boolean;
	/** Say no more of it to whoever asks, as the seat's follower stops. */
	forget(): void;
}

/**
 * Keep the start a session asks for, for `seat`, and say in the
 * reload's slot whether one waits: the newest seat's word stands.
 */
export function keepStartAsked<Asked>(
	seat: StartSeat<Asked>,
): StartAsked<Asked> {
	let kept: Asked | undefined;
	// Its node is being asked, or the checks before that are being made.
	let making = false;
	// Its node said yes: it waits on while the seat is on its way out.
	let went = false;
	const make = async (asked: Asked): Promise<void> => {
		making = true;
		went = false;
		let stayed: string | undefined;
		try {
			stayed = await seat.make(asked);
		} finally {
			making = false;
		}
		if (stayed === undefined) {
			went = true;
			return;
		}
		try {
			seat.stayed(asked, stayed);
		} catch {
			// A stale runtime has nobody to tell.
		}
	};
	const waits = (): boolean =>
		(kept !== undefined && seat.underWay()) ||
		making ||
		(went && seat.leaving());
	const slot = reloadSlot();
	slot.startAsked = waits;
	return {
		ask(asked) {
			kept = asked;
		},
		drop() {
			const waited = kept !== undefined;
			kept = undefined;
			return waited;
		},
		runEnded() {
			if (kept === undefined) return false;
			const asked = kept;
			kept = undefined;
			void make(asked);
			return true;
		},
		waits,
		forget() {
			if (slot.startAsked === waits) slot.startAsked = undefined;
		},
	};
}

/** Whether a start this session asked for waits, as its seat says it. */
export function startAskedWaits(): boolean {
	return reloadSlot().startAsked?.() === true;
}
