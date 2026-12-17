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
 * land: the link's time is then when the seat's code was left, and no
 * lay after it moves that, nor a look that finds nothing whole laid.
 * Only a look that finds the seat on the harness laid forgets it.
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
 *
 * A seat's rest counts its hour from the same first lay
 * (lib/internal/reload/rest.ts), and as it did before this was kept
 * apart: from the lay first seen since the last look that found
 * nothing laid elsewhere, whyever it found none.
 */

import { realpathSync } from "node:fs";
import { BEHIND_FOR_MS } from "../carry/current-code.ts";

/**
 * Whether `link` leads to the harness at `running`, so the seat runs
 * what its node laid; not so where there is no link, where it leads
 * nowhere, or where the folder the seat runs is gone.
 */
export function runsLaid(running: string, link: string): boolean {
	try {
		return realpathSync(link) === realpathSync(running);
	} catch {
		// Nothing whole is laid, or nothing is left to compare it with.
		return false;
	}
}

/** Where a seat stands against the bar: inside it, past it, or not read. */
export type Lag = "inside" | "past" | "unread";

/** A follower's record of the first lay its seat lacks. */
export interface Lacked {
	/**
	 * A look found no other harness laid for the seat to start on;
	 * `runsLaid` says the link led to the one it runs, and not nowhere
	 * or to less than a harness.
	 */
	noneElsewhere(runsLaid: boolean): void;
	/** A look at `now` found another laid; kept from the first such look. */
	lacksLaid(now: number): void;
	/**
	 * When the lay its rest counts from was laid, by the link's own
	 * time, or by the look that found it where the link says none or a
	 * later one. Nothing where the last look found none laid elsewhere.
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
	// The lay its rest counts from, which any look finding none forgets.
	let rest: number | undefined;
	// When its code was left: whether the link said a time, and whether
	// that is a reading of the leaving or only the latest it can have been.
	let left: { at: number; linked: boolean; seen: boolean } | undefined;
	return {
		noneElsewhere: (runsLaid) => {
			rest = undefined;
			if (!runsLaid) return;
			ranLaid = true;
			left = undefined;
		},
		lacksLaid: (now) => {
			if (rest !== undefined && left !== undefined) return;
			const laid = laidAt();
			const at = Math.min(laid ?? now, now);
			rest ??= at;
			left ??= { at, linked: laid !== undefined, seen: ranLaid };
		},
		since: () => rest,
		lag: (now) => {
			if (left === undefined) return "inside";
			if (!left.linked) return "unread";
			if (now - left.at > BEHIND_FOR_MS) return "past";
			return left.seen ? "inside" : "unread";
		},
	};
}
