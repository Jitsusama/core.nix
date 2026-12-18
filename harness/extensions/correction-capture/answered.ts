/**
 * Whether the person answered a reply that showed a rule's words, as
 * the session's own log says it.
 *
 * A learned rule rides every later session's prompt, and until 18
 * December 2026 one was filed or removed on the model's call alone:
 * a session that read a stranger's text (a pull request, a page, a
 * thread) could be talked into filing what that text asked for. So
 * the call is believed for nothing. A rule is the person's to file
 * where the log holds a reply of the session's with the rule's words
 * whole and, as the next thing said, a line of the person's own.
 *
 * Only a reply counts as shown. A tool's answer does not, the
 * drafting call's own least of all: its draft is distilled from the
 * transcript, a stranger's text in it included, and is on no screen
 * until the session says it. And the reply has to be the last thing
 * the session said before their line, with no tool's answer between:
 * a line typed into a run under way answers nothing that was shown.
 *
 * Their line is read as typed, never for what it says. Whether it was
 * a yes is the session's to read, as it reads everything else they
 * say, so a line about something else passes too; what is closed is
 * a rule nobody was shown and a session nobody typed in.
 *
 * Their lines are read by the readers that say who is behind a
 * session (lib/internal/session/person-behind.ts), which leave out a
 * start's words, a peer's steer, a page's line and all the harness
 * says under its header, and from what pi holds of the log for the
 * running session, never a second read of its file. A session begun
 * again from its log trusts what the file then holds.
 */

import { isRecord } from "../../lib/internal/record.ts";
import {
	commandLine,
	ownLines,
	startDoubted,
} from "../../lib/internal/session/person-behind.ts";
import { writtenAt } from "../../lib/internal/session/person-said-since.ts";

/** The person's line that answered a reply showing a rule. */
export interface Answered {
	/** When they typed it, in milliseconds, where the log dates it. */
	readonly at?: number;
}

/** `words` with each run of white space as one space. */
const folded = (words: string): string => words.replace(/\s+/g, " ").trim();

/** A log entry's message, where it is one. */
function messageOf(entry: unknown): Record<string, unknown> | undefined {
	if (!isRecord(entry) || entry.type !== "message") return undefined;
	return isRecord(entry.message) ? entry.message : undefined;
}

/** What a reply said in text, or nothing where `message` is no reply. */
function replyText(message: Record<string, unknown>): string | undefined {
	if (message.role !== "assistant") return undefined;
	const { content } = message;
	if (typeof content === "string") return content;
	if (!Array.isArray(content)) return undefined;
	return content
		.map((part) =>
			isRecord(part) && part.type === "text" && typeof part.text === "string"
				? part.text
				: "",
		)
		.join("\n");
}

/**
 * The last thing said in the log `branch` before its entry at
 * `place`, as a reply's text: nothing where that was no reply, as a
 * tool's answer or another line is none.
 */
function replyBefore(
	branch: readonly unknown[],
	place: number,
): string | undefined {
	for (let at = place - 1; at >= 0; at -= 1) {
		const message = messageOf(branch[at]);
		if (message !== undefined) return replyText(message);
	}
	return undefined;
}

/**
 * The newest line of the person's own in the log `branch` that
 * answered a reply holding `words` whole, white space apart; nothing
 * where no line of theirs did. `args` is pi's command line, whose
 * words are whoever started pi's, and `doubted` whether a node can be
 * asked of the start, as person-behind.ts reads both.
 */
export function answeredShown(
	branch: readonly unknown[],
	words: string,
	args: readonly string[] = commandLine(),
	doubted: boolean = startDoubted(),
): Answered | undefined {
	const wanted = folded(words);
	if (wanted === "") return undefined;
	const lines = ownLines(branch, args, doubted);
	for (const line of [...lines].reverse()) {
		const reply = replyBefore(branch, branch.indexOf(line.entry));
		if (reply === undefined || !folded(reply).includes(wanted)) continue;
		const at = writtenAt(line.entry);
		return at === undefined ? {} : { at };
	}
	return undefined;
}
