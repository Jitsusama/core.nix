/**
 * A cell at rest with work owed, read as a strain of the mycelium's
 * own: when a session resting on a `Waiting:` line is due a turn of
 * its own, how often, and the words that turn opens with.
 *
 * A run that ends `Waiting:` rests until something gives it a turn. A
 * background job of its own will, when it ends. A peer's word or a
 * time will not, of itself: on 16 December 2026 a cell sat from 02:50Z
 * to 06:25Z on such a line with work of its own queued, and only the
 * person saw it, who typed «why does it look like you have been idling
 * for hours?». A session's flow reading (own-flow.ts) leaves such a
 * session alone by design: it names a wait, so it is held, and is
 * never told it starves. This is the other half: a session held by
 * its own word alone, for hours.
 *
 * The look is the flow reading's own (extensions/standing-widget/
 * flow.ts), so one clock, one pace and one set of guards stand for
 * both, and no other cell watches. The turn costs what a turn costs,
 * so it is given an hour on and then after twice the rest for each
 * given in a row, three in a row at the most, until something else is
 * written to the session (a person's line, a peer's word put to it, a
 * job's result). Each is kept in the record of strains
 * (strain.ts) under {@link stillKey}.
 */

import { automatedReasonOf, automatedText } from "../internal/automated.ts";
import { isRecord } from "../internal/record.ts";
import { userTextOf } from "../internal/session/driven.ts";
import { broughtWork } from "./own-flow.ts";
import { type StrainLine, strainWhy } from "./strain.ts";

/** How long a session rests on a `Waiting:` line before its first turn. */
export const STILL_FROM_MS = 60 * 60_000;

/** The turns a session is given in a row, with nothing else written to it. */
export const MOST_WAKES = 3;

/**
 * The turns a cell may be given in a day, whatever its log says: a
 * log cut short by a rollover counts none in a row, and the record
 * still holds them.
 */
export const MOST_WAKES_A_DAY = 6;

/**
 * A day, in milliseconds: how far back the record's turns are counted,
 * and the longest rest a turn is given for. A session whose last word
 * is older is a hypha gone quiet, which its flow reading tells.
 */
export const STILL_UNTIL_MS = 24 * 60 * 60_000;

/** Why the harness started the turn, as its header says it. */
export const STILL_REASON =
	"this session's own harness, on its own clock: it rests on a line of its own with nothing out to wake it. Nobody wrote it";

/** The strain of the cell answering to `address` resting with work owed. */
export function stillKey(address: string): string {
	return `strain/still/${address}`;
}

/** Whether `text` is a turn given to a session at rest. */
export function isStillSaid(text: string): boolean {
	return automatedReasonOf(text) === STILL_REASON;
}

/**
 * How many turns the `entries` of a session's branch say it was given
 * in a row: those after the last thing written to it from outside,
 * which is a user's message that is none of them (a line of the
 * person's, or any other turn the harness started) and a custom
 * message that brings work, as a peer's word put to one of its `own`
 * addresses does (own-flow.ts `broughtWork`). News said to a group at
 * large is written to every member's log and is put to none of them:
 * counted, it began the count again for every cell in a repository's
 * group, which then had only its day's turns for a bound.
 */
export function stillInLog(
	entries: readonly unknown[],
	own?: readonly string[],
): number {
	let told = 0;
	for (let at = entries.length - 1; at >= 0; at--) {
		const entry = entries[at];
		if (!isRecord(entry)) continue;
		if (entry.type === "custom_message") {
			if (broughtWork(entry, own)) break;
			continue;
		}
		const text = userTextOf(entry);
		if (text === undefined) continue;
		if (!isStillSaid(text)) break;
		told += 1;
	}
	return told;
}

/**
 * When a session at rest since `since`, given `told` turns in a row,
 * is next due one: {@link STILL_FROM_MS} on, doubled for each. Nothing
 * once it was given {@link MOST_WAKES} in a row, and nothing for a
 * rest that began over {@link STILL_UNTIL_MS} before `now`.
 */
export function stillDue(
	since: number,
	told: number,
	now: number,
): number | undefined {
	if (told >= MOST_WAKES || since <= now - STILL_UNTIL_MS) return undefined;
	return since + STILL_FROM_MS * 2 ** told;
}

/**
 * How many turns the record `lines` holds were begun in the day
 * before `now` under any of `keys`: its `stands` lines, each kept
 * before its turn is asked, so a turn given is always counted.
 */
export function stillsInDay(
	lines: readonly StrainLine[],
	keys: readonly string[],
	now: number,
): number {
	return lines.filter((one) => {
		const at = Date.parse(one.at);
		return (
			one.moved === "stands" &&
			keys.includes(one.strain) &&
			at > now - STILL_UNTIL_MS &&
			at <= now
		);
	}).length;
}

/** What the turn of a session at rest says. */
export interface StillSaid {
	/** How long it has rested, in whole minutes. */
	readonly minutes: number;
	/** What its `Waiting:` line names, without the label. */
	readonly line: string;
}

/**
 * The session's own line as the turn quotes it: one line, cut to a
 * record's length, with no mark that would close the quote early.
 */
function quoted(line: string): string {
	return strainWhy(line).replace(/[«»]/gu, "'");
}

/**
 * The words a session at rest is given its turn with. They are fixed
 * but for the minutes and the session's own line, which is its own
 * words come back to it.
 */
export function stillSaid(said: StillSaid): string {
	return automatedText(
		STILL_REASON,
		[
			`This session has rested ${said.minutes} minutes on its last line, «Waiting: ${quoted(said.line)}», with no background job of its own out to wake it.`,
			"A peer's word or a time is not certain to come by itself, so read now whether what it waits on has happened.",
			"If it has, carry on.",
			"If it has not and will come by itself, start a background command that ends when it does (mesh_sense with wait is one), so its end wakes you, and rest on the same line.",
			"If it is stuck, take the next step that is yours, or put what you wait on as a need (mesh_send to need, about what it is) so a cell that can move it hears of it.",
			`This is said at most ${MOST_WAKES} times in a row, each after twice the rest of the last.`,
		].join(" "),
	);
}
