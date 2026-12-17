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
 * the lines that only answered: one that follows a reply which asked
 * them, an answer picked from their look list, and a plain yes, which
 * is their word for an act held and says nothing else.
 *
 * What a session asked is read from its replies as it marks them: a
 * reply marked `Needs you:` and a run ended `Blocked:` ask, and the
 * ask stands through replies that end unmarked until they write, or
 * until a reply says `Needs you: nothing` or a run ends `Done:` or
 * `Waiting:`. The mark is read from the reply's own words and more
 * loosely than what lists an ask for them
 * (extensions/away-workflow/asking.ts): any line that opens with it
 * counts, the last one deciding. What they wrote is not read beyond
 * a plain yes, so a line that answers and asks for more in one
 * breath reads as an answer alone.
 */

import { saysPlainYes } from "../../../core/review/posting/plain-yes.ts";
import { RESUMED_TEXT } from "../../../mesh/steer.ts";
import { isRecord } from "../../record.ts";
import { isPersonsOwnText, userTextOf } from "../../session/driven.ts";
import { assistantSaid, endingOf } from "../../session/ending.ts";
import { ownLineOf, theirWordsIn } from "../../session/own-lines.ts";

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
 * {@link withoutAnswers} reads of it, where it says whether an ask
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

/**
 * The log `log` without the person's lines that only answered its
 * session: each that came while an ask of the session's stood, each
 * answer picked from their look list and each plain yes. Every other
 * entry stays, in its order, so what reads whether they wrote reads
 * it as it reads a whole log.
 */
export function withoutAnswers(log: readonly unknown[]): unknown[] {
	let asked = false;
	return log.filter((entry) => {
		const line = userTextOf(entry);
		if (line === undefined || !isPersonsOwnText(line)) {
			const said = repliedIn(entry);
			if (said !== undefined) asked = asksAfter(said) ?? asked;
			return true;
		}
		if (line === RESUMED_TEXT) return true;
		const answers =
			asked ||
			ownLineOf(line, []).how === "look" ||
			saysPlainYes(theirWordsIn(line));
		asked = false;
		return !answers;
	});
}
