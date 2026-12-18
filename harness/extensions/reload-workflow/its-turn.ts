/**
 * A seat's turn under a newly laid harness (`room.ts`): what it makes
 * of its node's refusal to start it again, and when it asks next.
 *
 * A node paces a machine's seats under a harness it has just laid: the
 * first to ask is started again, and the rest are refused until that
 * one presents from a new program. Such a refusal carries a mark
 * (lib/internal/reload/lay-mark.ts), and the seat goes by the mark,
 * never by the sentence beside it:
 *
 * - Told to wait, it asks again in a minute ({@link TURN_WAITS_MS}),
 *   in no place of a spread: it had its place, or a run's end, when it
 *   first asked.
 * - Told the lay has stopped, since the first to go didn't come back,
 *   it asks no more for that harness until its node's link names
 *   another, whoever would have it ask: a look, a run's end, a job's
 *   result, or an ask from outside to begin again.
 * - Any other refusal, one whose mark's value isn't known here among
 *   them, holds it ten minutes as it always did. A node from before the
 *   mark says none, so nothing changes under one.
 *
 * While it holds off, the seat keeps no job's result back: one is kept
 * only while its node is being asked.
 */

import {
	LAY_STOPPED,
	LAY_WAITING,
	type LayMark,
} from "../../lib/internal/reload/lay-mark.ts";
import type { Refused } from "./asked-again.ts";
import { type Keeps, REFUSED } from "./kept-said.ts";

/**
 * How long a seat its node told to wait its turn holds off its next
 * ask. A start made again takes about half a minute to present from
 * its new program, and a seat reads its node's link each half minute,
 * so a minute on is the first look by which the seat that went first
 * has most likely come back. Sooner would ask a node again for a
 * verdict it can't have yet; the ten minutes any other refusal holds
 * would bring every lay to all but one seat of a machine ten minutes
 * late.
 */
export const TURN_WAITS_MS = 60_000;

/** Why a seat stays under a lay its node has stopped. */
const STOPPED =
	"its node starts no seat of this machine on the harness laid, since the first it started on it didn't come back";

/** How that stay ends, told to the seat's own session. */
const STOPPED_ROADS =
	"It follows by itself once its node lays another harness, and nothing this session does brings that sooner, so carry on with the work on the code it runs";

/** What would satisfy it, told to whoever asked from outside. */
const STOPPED_MENDS =
	"What would satisfy it: its node laying another harness, which it then starts this session on as any other; another ask changes nothing until then";

/** A seat's turn under the harness laid, as its node's refusals leave it. */
export interface Turn {
	/**
	 * Take the node's refusal of an ask made for `laid`, with the mark
	 * its pacing put on it where it put one: what the seat's session is
	 * told keeps it.
	 */
	refused(laid: string, lay?: LayMark): Keeps;
	/** Hold the next ask off as a refusal with no mark does. */
	hold(): void;
	/** The harness its node's link names now, which ends a stop for another. */
	names(laid: string): void;
	/** What keeps the seat where its node stopped the lay of `laid`. */
	stopped(laid: string): Keeps | undefined;
	/** That stop, as an ask from outside to begin again is refused with it. */
	refuses(laid: string): Refused | undefined;
	/** Why no ask is made yet, where the last refusal has not had its time. */
	heldOff(): string | undefined;
	/**
	 * Whether its node last told it to wait its turn for `laid`: its
	 * next ask then waits no place in a spread.
	 */
	waited(laid: string): boolean;
}

/**
 * A seat's turn, held off `heldMs` by a refusal with no mark and a
 * minute by one told to wait.
 */
export function turnUnder(now: () => number, heldMs: number): Turn {
	// Not asked again before this, and how long that hold was.
	let retryAt = 0;
	let heldFor = heldMs;
	// The harness whose lay its node stopped, and the one it waits a
	// turn under.
	let stoppedFor: string | undefined;
	let waitsFor: string | undefined;
	const holdFor = (ms: number) => {
		heldFor = ms;
		retryAt = now() + ms;
	};
	const hold = () => {
		waitsFor = undefined;
		holdFor(heldMs);
	};
	const stopped = (laid: string): Keeps | undefined =>
		stoppedFor === laid ? { why: STOPPED, roads: STOPPED_ROADS } : undefined;
	return {
		refused(laid, lay) {
			if (lay === LAY_STOPPED) {
				stoppedFor = laid;
				waitsFor = undefined;
				return { why: STOPPED, roads: STOPPED_ROADS };
			}
			if (lay !== LAY_WAITING) {
				hold();
				return { why: REFUSED, passing: true };
			}
			waitsFor = laid;
			holdFor(TURN_WAITS_MS);
			return {
				why: `its node starts another seat of this machine on the harness laid first, so it asks again in ${TURN_WAITS_MS / 1000} s`,
				passing: true,
			};
		},
		hold,
		names(laid) {
			if (stoppedFor !== laid) stoppedFor = undefined;
		},
		stopped,
		refuses: (laid) =>
			stopped(laid) === undefined
				? undefined
				: { why: STOPPED, mends: STOPPED_MENDS },
		heldOff: () =>
			now() < retryAt
				? `it was kept from starting again less than ${heldFor / 1000} s ago`
				: undefined,
		waited: (laid) => waitsFor === laid,
	};
}
