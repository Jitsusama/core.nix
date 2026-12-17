/**
 * When its person last wrote to a session, which keeps the idle clock
 * from parking it for a day.
 *
 * On 4 December Joel typed to a background conversation at 23:53 and
 * found it parked by 23:58, three times in half an hour: a line he
 * wrote counted as any message does, and no window viewed it once he
 * looked away, so it parked five minutes idle and its next wake began
 * a process afresh. He asked "why do you keep getting put to sleep?".
 * For an hour after his line such a conversation then waited its
 * usual half hour, and no other session kept anything of a line. On
 * 17 December the clock's `on` was still held off his laptop, until no
 * session he typed in within a day could be parked under him.
 *
 * So for a day after a line the person wrote, typed to it or sent
 * from the launcher, the idle clock parks the session not at all: a
 * plain pi, an attended host's conversation and a background one
 * alike, on a machine they work at and on a worker machine. Outside
 * the day its usual waits are as they are. This bounds the clock the
 * switch's `on` sets over every session, and nothing else: the
 * switch's `off`, a park they ask by hand, a rollover and a start
 * again are as they were, and so are the two minutes of a session
 * the switch names, which whoever wrote its id there chose for that
 * one session. The host's own tests prove parking so, naming a
 * conversation they then type to as its person.
 *
 * A reload or a wake starts its watch knowing the line from the
 * session's log, which holds it already: their own last line there
 * is read as whatever asks whether they are behind the session reads
 * it. A background host's conversation keeps an entry of its time as
 * well, as it did under the hour, and no other session does, since a
 * host shows its extensions the log plain pi does and the host's own
 * tests hold it to that, entry for entry. A park that judged the
 * line ends it, and the log says that in an entry, so a message that
 * wakes the session afterwards doesn't find their earlier line still
 * holding it awake. Two judges are left: their own Park, and an ask
 * to ease, which is the machine short of memory. The idle rule is one
 * no longer, since inside the day it parks nothing. A park the switch
 * naming it made weighed no line, so judged none, and one its host's
 * drain or roll made judged nothing either: each leaves the line
 * standing, as does a process that ended with no park at all.
 */

import { isRecord } from "../../lib/internal/record.ts";
import type { IdleWait } from "../../lib/internal/session/idle-wait.ts";
import { NAMED_PARK_AFTER_MS } from "../../lib/internal/session/park.ts";
import {
	personLastSpoke,
	startDoubted,
} from "../../lib/internal/session/person-behind.ts";
import { spokenBeforeRoll } from "../../lib/mesh/own-window.ts";

/** How long after its person's line the idle clock parks a session not at all. */
export const PERSON_HOLDS_MS = 24 * 60 * 60 * 1000;

/** Why the idle clock parks no session its person wrote to within the day. */
export const KEPT_BY_LINE = "its person wrote to it in the last day";

/**
 * How far a line must be past the last one logged to be logged itself,
 * where it is logged, in a background host's conversation: a person
 * typing for an hour leaves a dozen entries, not one a line,
 * since a roll carries every one into the fresh log. A watch started
 * from the log may so read their last line up to this much early.
 */
export const SPOKE_LOGGED_EVERY_MS = 5 * 60 * 1000;

/** The log entry that says its person wrote to the session, and when. */
export const PERSON_SPOKE = "park-person-spoke";

/** What a {@link PERSON_SPOKE} entry holds for a line: when, as an ISO time. */
export function spokeEntry(at: number): { readonly at: string } {
	return { at: new Date(at).toISOString() };
}

/**
 * What a {@link PERSON_SPOKE} entry holds once a park has judged the
 * lines before it, at `at`: they keep the session awake no longer.
 */
export function judgedEntry(at: number): { readonly ended: string } {
	return { ended: new Date(at).toISOString() };
}

/**
 * When the session's log last says its person wrote to it: the latest
 * time among its entries of the last day that no park has judged
 * since, none later than when its entry was logged or than `now`;
 * nothing when it says none. An entry whose own time can't be read
 * says nothing, since nothing bounds how old it is. `wrote`, when
 * their own last line in the log is dated, counts as an entry does
 * where no park judged it since: only a background host's
 * conversation keeps an entry, so any other log holds only the line.
 */
export function spokeAtIn(
	entries: readonly unknown[],
	now: number,
	wrote?: number,
): number | undefined {
	let latest: number | undefined;
	let judged = Number.NEGATIVE_INFINITY;
	for (let at = entries.length - 1; at >= 0; at -= 1) {
		const entry = entries[at];
		if (!isRecord(entry)) continue;
		const logged =
			typeof entry.timestamp === "string"
				? Date.parse(entry.timestamp)
				: Number.NaN;
		if (Number.isNaN(logged)) continue;
		if (now - logged >= PERSON_HOLDS_MS) break;
		if (entry.type !== "custom" || entry.customType !== PERSON_SPOKE) continue;
		if (!isRecord(entry.data)) continue;
		// A park judged every line before this entry.
		if (typeof entry.data.ended === "string") {
			judged = logged;
			break;
		}
		if (typeof entry.data.at !== "string") continue;
		const spoke = Date.parse(entry.data.at);
		if (Number.isNaN(spoke)) continue;
		const said = Math.min(spoke, logged, now);
		latest = Math.max(latest ?? said, said);
	}
	// A time that can't be read compares as neither, and says nothing.
	if (wrote !== undefined && wrote > judged && wroteLately(wrote, now)) {
		const said = Math.min(wrote, now);
		latest = Math.max(latest ?? said, said);
	}
	return latest;
}

/**
 * When the log `branch` last says its person wrote to the session,
 * for the watch a start makes: {@link spokeAtIn} over their own last
 * line too, read as whatever asks whether they are behind the session
 * reads it (person-behind.ts), so words a start handed it are none of
 * theirs, or as the roll said of the log it left. `env` is the
 * session's, which says whether a node can be asked of its start.
 */
export function lineIn(
	branch: readonly unknown[],
	now: number,
	env?: NodeJS.ProcessEnv,
): number | undefined {
	const wrote =
		personLastSpoke(branch, undefined, startDoubted(env))?.at ??
		spokenBeforeRoll(branch);
	return spokeAtIn(branch, now, wrote);
}

/** Whether its person wrote to it within the day their line counts for. */
export function wroteLately(spokeAt: number | undefined, now: number): boolean {
	return spokeAt !== undefined && now - spokeAt < PERSON_HOLDS_MS;
}

/**
 * Whether `wait` is that of a session the switch names, which alone
 * waits {@link NAMED_PARK_AFTER_MS} (park.ts): whoever named it chose
 * its two minutes for that one session, so their line is not weighed
 * against them, neither to keep it nor for its park to judge.
 */
export function namedWait(wait: IdleWait): boolean {
	return wait.due(true) === NAMED_PARK_AFTER_MS;
}

/**
 * `wait` for a session whose person last wrote to it at `line()`, as
 * `now` reads the time: within the day their line counts for the idle
 * clock parks it not at all, and says so, after whatever else keeps it
 * from the clock. Their own Park is answered as `wait` answers it, and
 * where parking is off nothing keeps it. Nor does their line keep one
 * the switch names ({@link namedWait}). `line` is asked each time, so
 * a line written since, or one a park judged, is read at the next
 * look.
 */
export function keptByLine(
	wait: IdleWait,
	line: () => number | undefined,
	now: () => number,
): IdleWait {
	const held = () =>
		wait.due(true) !== undefined &&
		!namedWait(wait) &&
		wroteLately(line(), now());
	const kept = () => wait.kept() ?? (held() ? KEPT_BY_LINE : undefined);
	return {
		due: (asked = false) =>
			asked || kept() === undefined ? wait.due(asked) : undefined,
		kept,
	};
}
