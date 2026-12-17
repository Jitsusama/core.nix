/**
 * Until when a plain pi's session keeps its own cache entry warm, for
 * whoever would end its process to ask.
 *
 * A session at rest sends its last request again before its hour's
 * entry lapses (extensions/compaction-workflow/warm.ts), so coming back
 * reads the conversation rather than writing all of it again. That
 * lives in the session's process. On 17 December the idle clock
 * parked sessions on a worker machine half an hour idle, which ended
 * their warming with them, and nothing warms a parked session no pi
 * host keeps: of 57 parked sessions woken after one to five hours'
 * rest none found its cache warm and their first calls cost $214.88,
 * where 60 of 71 left awake found it warm and paid $63.03.
 *
 * So the warming says here how long the entry lives by its doing, and
 * the idle clock reads it (lib/internal/session/idle-wait.ts). Pi loads
 * each extension as its own module instance, so what one says and
 * another reads is kept in a cell of the session's. A conversation a
 * pi host runs says and reads nothing: its host warms its parked
 * carry on, so ending its process costs its cache nothing. Nor does
 * the clock wait where a live neighbour warms the parked (neighbours.ts).
 */

import { hosted, sessionCell } from "../../core/session/index.ts";

const kept = () => sessionCell<number>("agentic-harness.pi/cache-kept-warm");

/**
 * Say this session keeps its cache entry warm until `until`, or, with
 * none, that it no longer keeps one.
 */
export function keepsWarm(until?: number): void {
	if (hosted()) return;
	if (until === undefined) kept().clear();
	else kept().set(until);
}

/**
 * Until when this session keeps its cache entry warm, or nothing where
 * it keeps none or what it kept has lapsed by `now`.
 */
export function keptWarmUntil(now: number = Date.now()): number | undefined {
	if (hosted()) return undefined;
	const until = kept().get();
	return until !== undefined && until > now ? until : undefined;
}
