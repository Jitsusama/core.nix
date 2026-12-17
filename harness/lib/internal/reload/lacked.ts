/**
 * When a room's seat first lacked the harness its node laid, and where
 * that puts it against the bar a carry goes inside.
 *
 * A session of an install is placed against that bar by its
 * installer's record of leaving the version it runs
 * (lib/internal/carry/current-code.ts). A room keeps no such record:
 * its harness is a store folder its node lays under a link, and the
 * link says only when it was last laid. What a room does keep is the
 * seat's own follower, which reads that link every half minute
 * (extensions/reload-workflow/room.ts). One that found its seat on
 * the harness laid, and at a later look finds another, saw that lay
 * land: the link's time is then when the seat's code was left, and a
 * lay after it moves nothing of that.
 *
 * Until 17 December 2026 a seat an ordered carry asked started again
 * on the harness laid however lately it was laid: an idle session 2.6
 * minutes behind a lay spent 7 seconds of its move starting again on
 * the machine it was leaving. So a seat whose follower saw its code
 * left no longer ago than the bar goes on the code it runs, as an
 * install's session does, and one past it starts again first, as
 * before. A follower that never saw its seat on the harness laid, as
 * one made by a reload in place hasn't, and one of a pi begun on
 * another, has only the link's time, the latest its code can have
 * been left: past the bar by that, it is past it, and inside it
 * nothing is read, as nothing is where the link says no time.
 */

import { BEHIND_FOR_MS } from "../carry/current-code.ts";

/** Where a seat stands against the bar: inside it, past it, or not read. */
export type Lag = "inside" | "past" | "unread";

/** A follower's record of the first lay its seat lacks. */
export interface Lacked {
	/** A look found the seat on the harness laid: it lacks none. */
	runsLaid(): void;
	/** A look at `now` found another laid; kept from the first such look. */
	lacksLaid(now: number): void;
	/**
	 * When the first lay it lacks was laid, by the link's own time, or
	 * by the look that found it where the link says none or a later
	 * one. Nothing where it lacks none.
	 */
	since(): number | undefined;
	/** Where the seat stands `now` against the bar a carry goes inside. */
	lag(now: number): Lag;
}

/**
 * The record a follower keeps of the first lay its seat lacks, read
 * from `laidAt`, the time of its node's link, at the look that first
 * finds another harness laid.
 */
export function lackedBy(laidAt: () => number | undefined): Lacked {
	// Whether a look of this follower found its seat on the harness laid.
	let ranLaid = false;
	// The first lay it lacks: when, and whether that is a reading of
	// when its code was left, or only the latest that can have been.
	let lacked: { at: number; linked: boolean; seen: boolean } | undefined;
	return {
		runsLaid: () => {
			ranLaid = true;
			lacked = undefined;
		},
		lacksLaid: (now) => {
			if (lacked !== undefined) return;
			const laid = laidAt();
			lacked = {
				at: Math.min(laid ?? now, now),
				linked: laid !== undefined,
				seen: ranLaid,
			};
		},
		since: () => lacked?.at,
		lag: (now) => {
			if (lacked === undefined) return "inside";
			if (!lacked.linked) return "unread";
			if (now - lacked.at > BEHIND_FOR_MS) return "past";
			return lacked.seen ? "inside" : "unread";
		},
	};
}
