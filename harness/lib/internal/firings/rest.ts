/**
 * An idle session's rest, as the count of the cache warmer judges it.
 *
 * The condition: a session rested past the latest moment its first
 * warm could go out. The firing: a warm sent since its last request.
 * Nothing else is weighed, on purpose. Whatever kept a warm from being
 * sent, the warmer switched off, a machine whose pi asks for a cache
 * no warmer keeps, a warmer that stood down on a false alarm, the
 * entry is then left to run out, and a wake after that writes the
 * whole conversation to the cache again: that is what the count is
 * for.
 *
 * The lifetime is the one the session's last request asked for, so the
 * condition holds under either retention: 4 minutes 45 seconds after
 * the request for a five-minute entry, 57 minutes for an hour's. That
 * moment is the warmers' own (`../cache/cache-warming.ts`, and pi's
 * `core/cache-warmer.js`): nine tenths of the lifetime, plus half of
 * what is left, past which both give up rather than pay for a write.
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

/** A rest: a session idle since its run settled. */
export interface Rest {
	/** When its last request went out, by the wall clock. */
	readonly requestAt: number;
	/** How long the cache entry that request asked for lives. */
	readonly lifetimeMs: number;
	/** When the run settled, by the wall clock. */
	readonly settledWall: number;
	/** The same moment by a clock that stands still while the machine sleeps. */
	readonly settledSteady: number;
}

/** A moment by both clocks. */
export interface Clocks {
	readonly wall: number;
	readonly steady: number;
}

/**
 * How long after its request an entry's first warm can still go out,
 * or nothing for an entry too short to warm.
 */
export function firstWarmBy(lifetimeMs: number): number | undefined {
	const delay = warmingDelayMs(lifetimeMs);
	return delay === undefined ? undefined : warmDeadline(delay, lifetimeMs);
}

/**
 * Whether `rest`, ending at `now`, outlasted the moment its first warm
 * could go out. A rest the machine slept through did not: a warmer's
 * timer runs late then and it rightly gives up, so a laptop's night is
 * no holding. The wall clock runs through a sleep and the steady one
 * stands still, so the sleep is what the wall clock gained on it; less
 * than the warm's own margin for a late timer is a clock set right, not
 * a sleep.
 */
export function restHeld(rest: Rest, now: Clocks): boolean {
	const by = firstWarmBy(rest.lifetimeMs);
	const delay = warmingDelayMs(rest.lifetimeMs);
	if (by === undefined || delay === undefined) return false;
	if (now.wall < rest.requestAt + by) return false;
	const slept = now.wall - rest.settledWall - (now.steady - rest.settledSteady);
	return slept < by - delay;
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
