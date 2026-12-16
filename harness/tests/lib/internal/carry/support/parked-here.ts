/**
 * A session's park on this machine, as its pi's park leaves it, for the
 * tests of what is read of a park where a log's use is asked.
 */

import { writeParked } from "../../../../../lib/internal/session/park.ts";

/**
 * Writes `session`'s park marker among this machine's own, parked at
 * `at` and naming `boot` where one is given.
 */
export function parkedHere(session: string, at: Date, boot?: string): void {
	writeParked({
		session,
		sessionFile: "/store/its.jsonl",
		cwd: "/work",
		addresses: [],
		parkedAt: at.toISOString(),
		pid: 4242,
		wake: "/state/wake",
		...(boot === undefined ? {} : { boot }),
	});
}
