/**
 * An idle session's rest, as the count of the cache warmer judges it.
 *
 * The condition: a session was still resting, the machine awake, when
 * a warm of its cache should have been sent. The firing: a warm sent
 * since its last request. Nothing else is weighed, on purpose.
 * Whatever kept a warm from being sent, the warmer switched off, a
 * machine whose pi asks for a cache no warmer keeps, a warmer that
 * stood down on a false alarm, the entry is then left to run out, and
 * a wake after that pays to write the whole conversation to the cache
 * again: that is what the count is for.
 *
 * When a warm should have been sent is the warmers' own rule
 * (`../cache/cache-warming.ts`, and pi's `core/cache-warmer.js`): at
 * nine tenths of the lifetime the session's last request asked for, so
 * the condition holds under either retention. A rest comes to hold a
 * little after that, {@link WARM_LANDS_WITHIN_MS} at most, so a warm
 * sent on time has landed in the log before a rest ending just then is
 * judged: 4 minutes 45 seconds after the request for a five-minute
 * entry, 54 minutes 30 seconds for an hour's, which is before idle
 * compaction falls due at 55 and ends the rest.
 *
 * Whoever counts sets a timer for that moment, as a warmer sets its
 * own, and the rest holds only where the timer ran on time by the wall
 * clock. A timer runs late where the machine slept or the process
 * stalled; a warmer whose timer ran that late gives up rather than pay
 * for a write, and rightly, so a laptop's night is no holding. No
 * clock is asked to stand still through a sleep, which a Mac's does
 * not. A run that settled after the last moment a warm could go out
 * left nothing a warmer could keep, so its rest is no holding either.
 *
 * A warm is read from the session's log, where both warmers write
 * theirs: pi a usage entry, the harness a custom one.
 */

import { warmDeadline, warmingDelayMs } from "../cache/cache-warming.ts";
import { isRecord } from "../record.ts";

/** The cache warmer's name in the machine's file of holdings. */
export const WARMER = "warmer";

/** The kind of the usage entry pi's warmer writes for a warm. */
export const PI_WARM = "cache_warm";

/** The custom entry the harness's idle warming writes for a warm. */
export const HARNESS_WARM = "compaction-cache-warm";

/** The longest a warm sent on time is given to land in the log. */
const WARM_LANDS_WITHIN_MS = 30_000;

/** When a warm of an entry is due after its last use, and how late it may go. */
function warmTimes(
	lifetimeMs: number,
): { delay: number; margin: number } | undefined {
	const delay = warmingDelayMs(lifetimeMs);
	if (delay === undefined) return undefined;
	return { delay, margin: warmDeadline(delay, lifetimeMs) - delay };
}

/**
 * How long after its request a rest comes to hold, or nothing for an
 * entry too short to warm.
 */
export function heldAfter(lifetimeMs: number): number | undefined {
	const times = warmTimes(lifetimeMs);
	if (times === undefined) return undefined;
	return times.delay + Math.min(times.margin, WARM_LANDS_WITHIN_MS);
}

/**
 * When a rest that began at `settledAt` comes to hold, its session's
 * last request having gone out at `requestAt` for an entry of
 * `lifetimeMs`, or nothing where no warm could be sent in it: the entry
 * is too short to warm, or the run settled after the last moment a
 * warm could go out. A run that settled once its warm was already due
 * has it sent at once, and is given the same time for it to land.
 */
export function restDueAt(
	requestAt: number,
	lifetimeMs: number,
	settledAt: number,
): number | undefined {
	const times = warmTimes(lifetimeMs);
	if (times === undefined) return undefined;
	if (settledAt > requestAt + times.delay + times.margin) return undefined;
	const sentAt = Math.max(requestAt + times.delay, settledAt);
	return sentAt + Math.min(times.margin, WARM_LANDS_WITHIN_MS);
}

/**
 * Whether a timer set for `dueAt` and running at `now`, both by the
 * wall clock, ran on time: no later than a warmer allows its own
 * before it gives up.
 */
export function ranOnTime(
	dueAt: number,
	lifetimeMs: number,
	now: number,
): boolean {
	const times = warmTimes(lifetimeMs);
	return times !== undefined && now - dueAt <= times.margin;
}

/**
 * How many warms `entries`, a session's log in the order written,
 * holds from `since` on.
 */
export function warmsSince(entries: readonly unknown[], since: number): number {
	let warms = 0;
	for (let index = entries.length - 1; index >= 0; index -= 1) {
		const entry = entries[index];
		if (!isRecord(entry) || typeof entry.timestamp !== "string") continue;
		if (Date.parse(entry.timestamp) < since) break;
		const pis = entry.type === "usage" && entry.kind === PI_WARM;
		const harness =
			entry.type === "custom" && entry.customType === HARNESS_WARM;
		if (pis || harness) warms += 1;
	}
	return warms;
}
