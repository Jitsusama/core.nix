/**
 * A line of the person's that only answered what its session asked
 * takes nothing up, so it holds no close of its hypha.
 *
 * A hypha a cell asked for is held as the person's where a line of
 * their own stands in a log of its sessions: work they took up is not
 * closed without them (extensions/quest-workflow/verbs/seal-asked.ts).
 * But a session that asks them something gets a line back, and that
 * line is their answer and no more: on 17 December a close was held
 * on a row, and rang, for hyphae whose only line of theirs was one
 * (VV0WMB's ruling that day). So a log is read for a close without
 * the lines that only answered: an answer picked from their look
 * list, and a plain yes or a plain no said while an ask of the
 * session's stood. Any other words after an ask are their writing
 * and hold the close, since a close they never saw of work they took
 * up is the wrong nothing tells them of, and a row for nothing costs
 * one press: the close then says they wrote after the session asked,
 * so such rows can be counted. A plain yes no ask stood before is a
 * line like any other: after an offer of new work it is how they
 * take the work up.
 *
 * What a session asked is read from its replies as it marks them: a
 * reply marked `Needs you:` and a run ended `Blocked:` ask, and the
 * ask stands through replies that end unmarked until they write, or
 * until a reply says `Needs you: nothing` or a run ends `Done:` or
 * `Waiting:`. The mark is read from the reply's own words and more
 * loosely than what lists an ask for them
 * (extensions/away-workflow/asking.ts): any line that opens with it
 * counts, the last one deciding, so a reply that quotes such a line
 * reads as asking, and a plain yes or no after it is left out.
 */

import {
	saysPlainNo,
	saysPlainYes,
} from "../../../core/review/posting/plain-yes.ts";
import { RESUMED_TEXT } from "../../../mesh/steer.ts";
import { isRecord } from "../../record.ts";
import { isPersonsOwnText, userTextOf } from "../../session/driven.ts";
import { assistantSaid, endingOf } from "../../session/ending.ts";
import { ownLineOf, theirWordsIn } from "../../session/own-lines.ts";
import { writtenAt } from "../../session/person-said-since.ts";

/** A line that opens with the mark of an ask, and what follows the mark. */
const NEEDS_YOU =
	/^(?:[-*>]\s+)*(?:\*\*|__)?needs you(?:\*\*|__)?:(?:\*\*|__)?\s*(.*)$/iu;

/** What follows the mark where it says nothing waits on them. */
const NOTHING = /^nothing\b/iu;

/**
 * Whether an ask of the person stands once the reply `text` is said:
 * true where it asks them, false where it says nothing waits on them,
 * and nothing where it says neither, so what stood before stands.
 */
function asksAfter(text: string): boolean | undefined {
	const ending = endingOf(text);
	if (ending !== undefined) return ending === "blocked";
	const marked = text
		.split("\n")
		.flatMap((line) => NEEDS_YOU.exec(line.trim())?.[1] ?? [])
		.at(-1);
	return marked === undefined ? undefined : !NOTHING.test(marked);
}

/** What the log's entry `entry` said, where it is a reply that called no tool. */
function repliedIn(entry: unknown): string | undefined {
	return isRecord(entry) && entry.type === "message"
		? assistantSaid(entry)
		: undefined;
}

/**
 * The reply the log's entry `entry` holds, cut to the words
 * {@link readForClose} reads of it, where it says whether an ask
 * stands; nothing for any other entry. For a reader that keeps only
 * the entries it must of a long log.
 */
export function replyOnAsk(entry: unknown): unknown {
	const said = repliedIn(entry);
	if (said === undefined || asksAfter(said) === undefined) return undefined;
	return {
		type: "message",
		message: { role: "assistant", content: [{ type: "text", text: said }] },
	};
}

/** A line of the person's left out as an answer: when written, and as what. */
export interface LeftOut {
	/** When it was written, in milliseconds, where its log dates it. */
	readonly at?: number;
	/** A pick from their look list, or a plain yes or no to an ask. */
	readonly as: "pick" | "yes" | "no";
}

/** A log as a close reads it for the person's lines. */
export interface ReadForClose {
	/** The log without the lines that only answered, in its order. */
	readonly without: unknown[];
	/** Each line left out. */
	readonly leftOut: LeftOut[];
	/** The lines kept that are other words said while an ask stood. */
	readonly afterAsk: unknown[];
}

/** How the line `line` only answers, `asked` saying an ask stood, or nothing. */
function answersAs(line: string, asked: boolean): LeftOut["as"] | undefined {
	if (ownLineOf(line, []).how === "look") return "pick";
	if (!asked) return undefined;
	const words = theirWordsIn(line);
	if (saysPlainYes(words)) return "yes";
	return saysPlainNo(words) ? "no" : undefined;
}

/**
 * The log `log` as a close reads it: without the person's lines that
 * only answered its session, each said with when it was written, and
 * with the lines kept that are other words said while an ask stood.
 * Every other entry stays, in its order, so what reads whether they
 * wrote reads it as it reads a whole log.
 */
export function readForClose(log: readonly unknown[]): ReadForClose {
	const read: ReadForClose = { without: [], leftOut: [], afterAsk: [] };
	let asked = false;
	for (const entry of log) {
		const line = userTextOf(entry);
		if (line === undefined || !isPersonsOwnText(line)) {
			const said = repliedIn(entry);
			if (said !== undefined) asked = asksAfter(said) ?? asked;
			read.without.push(entry);
			continue;
		}
		if (line === RESUMED_TEXT) {
			read.without.push(entry);
			continue;
		}
		const as = answersAs(line, asked);
		if (as !== undefined) {
			const at = writtenAt(entry);
			read.leftOut.push(at === undefined ? { as } : { at, as });
		} else {
			read.without.push(entry);
			if (asked) read.afterAsk.push(entry);
		}
		asked = false;
	}
	return read;
}

/** That the person wrote only words after an ask, and when the newest was written. */
export interface AfterAsk {
	readonly afterAsk: number | undefined;
}

/** Of two readings that they wrote after an ask, the one whose line is the newer. */
export function newerAsk(one: AfterAsk | undefined, other: AfterAsk): AfterAsk {
	return (one?.afterAsk ?? 0) > (other.afterAsk ?? 0) && one ? one : other;
}

/**
 * How the person wrote in the log `read` is of, `wroteIn` saying
 * whether a log holds a line of theirs: `wrote`, where one stands
 * that followed no ask; that they wrote after an ask, where only
 * such words hold it; nothing where no line of theirs is left.
 */
export function wroteBy(
	read: ReadForClose,
	wroteIn: (log: readonly unknown[]) => boolean,
): "wrote" | AfterAsk | undefined {
	if (read.afterAsk.length === 0) {
		return wroteIn(read.without) ? "wrote" : undefined;
	}
	const after = new Set(read.afterAsk);
	if (wroteIn(read.without.filter((entry) => !after.has(entry)))) {
		return "wrote";
	}
	if (!wroteIn(read.without)) return undefined;
	const dated = read.afterAsk.flatMap((entry) => writtenAt(entry) ?? []);
	return { afterAsk: dated.length === 0 ? undefined : Math.max(...dated) };
}
