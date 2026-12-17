/**
 * When a hypha last had a living session, as one machine reads it
 * alone, for the rule that a hypha a week with none keeps no clean
 * snapshot from the work sweep (XL4N3E, 16 December).
 *
 * A README names each session with when it started and whether it is
 * attached, never when it closed, and a copy on another machine may
 * read `active` for good once the hypha was sealed elsewhere. Only this
 * machine's own session records say when a session left a hypha or
 * closed, and each is touched every minute its session runs. So:
 *
 * - A session this machine holds a record of counts by that record:
 *   when it left the hypha, when it closed, a park among those, or
 *   its last heartbeat where the record still stands open, so one a
 *   crash left open ages out by itself.
 * - A session a README says is attached counts by its record however
 *   the record names its hypha: one attached by hand beside the hypha
 *   it has loaded, or back on one it once left, lives as long as it
 *   is open.
 * - A session it holds no record of, another machine's or one
 *   forgotten here, counts by its `started` alone, whatever its status
 *   reads. A snapshot on this disk serves only sessions on this
 *   machine, and what the rule lets go is a clean pin cut again from
 *   its commit.
 * - A hypha counts from the end of the day it began too, so one made
 *   today with no session yet is not read as left.
 *
 * Where it is wrong: another machine's session that ran past a week
 * and stopped inside it reads as gone the whole week, since nothing
 * here says when it stopped. A date nothing can be counted from reads
 * as now, which keeps. The days are the clock's, so a machine off for
 * a week reads every hypha as left at its first sweep after. And a
 * session with no window and no host gets no record on its own machine
 * either (`extensions/quest-workflow/wiring/session.ts`), so it counts
 * by its `started` as another machine's does: asking after its process
 * was tried and left out, since a README keeps no pid namespace and a
 * session inside a fence's read as gone. What such a session uses is
 * kept by the sweep's own guards, a process standing in a tree and a
 * use within the window, which stay ahead of this rule.
 */

import type { QuestSession } from "../../../quest/types.ts";
import type { SessionRecord } from "./session-registry.ts";

/** A session record this machine holds, with when it was last touched. */
export interface RecordSeen {
	readonly record: SessionRecord;
	/** Its file's last change, the session's heartbeat, as an ISO time. */
	readonly heartbeatAt?: string;
}

/** What of a hypha's README the reading goes by. */
export interface HyphaSessions {
	readonly id: string;
	/** The day it began, as its README says it. */
	readonly started?: string;
	readonly sessions?: readonly QuestSession[];
}

/** A day, in milliseconds. */
const DAY_MS = 24 * 60 * 60 * 1000;

/** An ISO time in milliseconds, or now and ever after where it won't read. */
function at(time: string | undefined): number {
	const ms = time === undefined ? Number.NaN : Date.parse(time);
	return Number.isNaN(ms) ? Number.POSITIVE_INFINITY : ms;
}

/**
 * When `record` says its session was last on the hypha `id`: its close
 * or last heartbeat while it is on it, its leaving once it has moved
 * on, and nothing where the record never names the hypha.
 */
function lastOn(seen: RecordSeen, id: string): number | undefined {
	const { record } = seen;
	if (record.quest === id) return lastOpen(seen);
	const left = record.previousQuests?.[id];
	return left === undefined ? undefined : at(left);
}

/**
 * When a record's session was last open: its close, which outranks a
 * heartbeat a reader's repair may have moved, else its last heartbeat,
 * else its opening.
 */
function lastOpen({ record, heartbeatAt }: RecordSeen): number {
	return at(record.closedAt ?? heartbeatAt ?? record.openedAt);
}

/**
 * When `hypha` last had a living session, in milliseconds since the
 * epoch, as its listed sessions and the records in `seen` say it, by
 * the rules this file opens with: the latest any of them shows.
 * Infinite where a date can't be read, so a caller comparing it with a
 * bound keeps what it would have let go.
 */
export function lastLivingSession(
	hypha: HyphaSessions,
	seen: readonly RecordSeen[],
): number {
	const began = at(hypha.started);
	let last = began + DAY_MS;
	// Two registries may each hold a record of one session: the one last
	// open speaks for it.
	const recorded = new Map<string, RecordSeen>();
	for (const one of seen) {
		const held = recorded.get(one.record.sessionId);
		if (held === undefined || lastOpen(one) > lastOpen(held)) {
			recorded.set(one.record.sessionId, one);
		}
	}
	// Every record that names the hypha, listed in its README or not: a
	// machine that keeps its sessions beside the README lists none there.
	for (const one of seen) {
		last = Math.max(last, lastOn(one, hypha.id) ?? Number.NEGATIVE_INFINITY);
	}
	for (const session of hypha.sessions ?? []) {
		const record = recorded.get(session.id);
		if (record === undefined) {
			last = Math.max(last, at(session.started));
		} else if (session.status !== "detached") {
			// Attached, by hand or by loading: it lives as its record says,
			// though the record names another hypha or says it left this one.
			last = Math.max(last, lastOpen(record));
		} else if (lastOn(record, hypha.id) === undefined) {
			// Detached, and its record never names the hypha.
			last = Math.max(last, at(session.started));
		}
	}
	return last;
}
