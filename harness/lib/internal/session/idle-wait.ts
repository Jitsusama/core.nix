/**
 * How long the idle clock waits before it parks a session, over what
 * the switch and `PI_PARK` say of every session (park.ts's
 * `parkAfterMs`): what keeps one session awake where the rest park.
 *
 * A switch that says `on` parked every session alike, and the only
 * things that held one out were a command it kept out or a window in
 * sight. On a machine its person works at that is not enough: some
 * sessions there act in their name or watch the machine, and must
 * answer at once. On 17 December a laptop's switch still said `off`
 * for the clock, ten days after it was written, because nothing could
 * keep those out while it parked the rest.
 *
 * So a line of the switch, `awake` and the session's id, keeps that
 * one from the clock whatever else the switch says. It does not hold
 * its person's own Park, which is their choice at that moment.
 *
 * The clock also waits for a session that keeps its own cache warm
 * (lib/internal/cache/kept-warm.ts) where parking would end that: a
 * plain pi, whose parked carry no host warms on. Parked half an hour
 * idle, its next wake past the hour wrote its whole conversation to
 * the cache again, about three dollars where staying awake cost
 * cents. It parks once its warming is done and the entry has lapsed,
 * when holding the process buys nothing more. A session the switch
 * names still parks at its two minutes, and one its node asked to
 * ease parks at the usual wait: memory short outranks the cache.
 *
 * Nor does the clock wait where another live session here, on the
 * same budget, warms its parked neighbours (lib/internal/cache/neighbours.ts):
 * that one sends this session's warms once it is parked, so its
 * process holds nothing its cache needs.
 */

import { readFileSync } from "node:fs";
import { budgetDrawnOn } from "../../budget/record.ts";
import { hosted } from "../../core/session/index.ts";
import { keptWarmUntil } from "../cache/kept-warm.ts";
import { neighbourLooks } from "../cache/neighbours.ts";
import { isEased, PARK_AFTER_MS, parkAfterMs, parkSwitch } from "./park.ts";

/** The word that opens a line of the switch keeping one session awake. */
export const AWAKE = "awake";

/** Why the clock parks no session the switch keeps awake by name. */
export const KEPT_AWAKE = "the switch keeps it awake";

/** Why the clock parks no plain pi whose own warming keeps its cache. */
export const KEPT_WARM = "it keeps its prompt cache warm";

/** What an idle wait is read from; each is the machine's own unless given. */
export interface IdleWaitFrom {
	readonly env?: NodeJS.ProcessEnv;
	readonly switchPath?: string;
	/** The park workflow's folder, where an ask to ease lies. */
	readonly folder?: string;
	readonly now?: () => number;
	/** Until when the session keeps its cache warm, if it does. */
	readonly warmUntil?: (now: number) => number | undefined;
	/** Whether a pi host runs the session, and so warms its parked carry on. */
	readonly hosted?: () => boolean;
	/** Whether another live session here warms this one's carry once parked. */
	readonly neighbours?: () => boolean;
}

/**
 * Whether the switch at `path` keeps `session` awake: a line `awake`
 * and its id does. A line that opens `awake` and names no session, or
 * more than one, can't be read as keeping any one, so it keeps every
 * session: whoever wrote it meant one to stay awake, and parking that
 * one unasked is the wrong that can't be taken back. A switch that
 * isn't there or can't be read keeps none here; what it parks is
 * `parkAfterMs`'s to say.
 */
function keptAwake(session: string, path: string): boolean {
	let lines: string[][];
	try {
		lines = readFileSync(path, "utf8")
			.split("\n")
			.map((line) => line.trim().split(/\s+/));
	} catch {
		return false;
	}
	return lines.some(
		(words) =>
			words[0] === AWAKE && (words.length !== 2 || words[1] === session),
	);
}

/** A session's idle wait, as its switch and environment say it. */
export interface IdleWait {
	/**
	 * How long it waits idle before it parks, or nothing while parking is
	 * off for it. `asked` is its person's own Park, which only the switch
	 * and `PI_PARK` answer.
	 */
	due(asked?: boolean): number | undefined;
	/** Why the clock parks it not at all though its switch would, if it does. */
	kept(): string | undefined;
}

/**
 * The idle wait of `session`, whose switch and environment are
 * `from`'s, read whenever it is asked, so a line written in the switch
 * keeps a running session awake from its next look.
 */
export function idleWait(session: string, from: IdleWaitFrom): IdleWait {
	const usual = () => parkAfterMs(session, from.env, from.switchPath);
	const now = from.now ?? Date.now;
	const inHost = from.hosted ?? (() => hosted() !== undefined);
	const warmUntil = from.warmUntil ?? keptWarmUntil;
	const neighbours =
		from.neighbours ??
		(() => neighbourLooks(session, budgetDrawnOn(from.env ?? process.env)));
	// Only the clock's own wait is held for the cache: a session the
	// switch names parks at its two minutes, as whoever named it asked.
	const warm = () =>
		usual() === PARK_AFTER_MS &&
		!inHost() &&
		warmUntil(now()) !== undefined &&
		!isEased(session, from.folder, now()) &&
		!neighbours();
	const kept = () => {
		if (usual() === undefined) return undefined;
		if (keptAwake(session, from.switchPath ?? parkSwitch())) return KEPT_AWAKE;
		return warm() ? KEPT_WARM : undefined;
	};
	return {
		due: (asked = false) =>
			asked || kept() === undefined ? usual() : undefined,
		kept,
	};
}
