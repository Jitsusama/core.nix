/**
 * Whether a pi began by its own session starting itself again.
 *
 * A session takes a harness laid for it by having its holder start
 * its pi again on the same conversation, and writes an entry in its
 * log as it goes (extensions/reload-workflow/follow.ts and room.ts).
 * To what watches a session that start looks like any other, though
 * nobody opened anything: on 16 December 2026 a machine took a new
 * harness about every forty minutes, so a wait counted from a pi's
 * start, as the half hour a flow reading leaves a window somebody
 * just reopened, never ran out for a session at rest.
 */

import { isRecord } from "../record.ts";

/**
 * The entry a session writes as its holder is about to start it
 * again, as the reload workflow names it; a test holds the two names
 * together, since no extension reads another's code.
 */
export const RESTARTING = "reload-restarting";

/**
 * How long after a session wrote that entry a pi that begins on its
 * log is the start it asked for, and no opening of somebody's.
 */
export const OWN_START_WITHIN_MS = 10 * 60_000;

/**
 * Whether the pi that begins at `now` on `branch` is the start its
 * session asked for: the newest entry it wrote before a start names
 * a time within the bound before `now`, and doesn't say that the
 * seat stayed after all.
 */
export function startedItself(
	branch: readonly unknown[],
	now: number,
): boolean {
	for (let at = branch.length - 1; at >= 0; at--) {
		const entry = branch[at];
		if (
			!isRecord(entry) ||
			entry.type !== "custom" ||
			entry.customType !== RESTARTING
		) {
			continue;
		}
		const data = entry.data;
		if (!isRecord(data) || data.stayed === true) return false;
		const since = now - Date.parse(String(data.at));
		return since >= 0 && since < OWN_START_WITHIN_MS;
	}
	return false;
}
