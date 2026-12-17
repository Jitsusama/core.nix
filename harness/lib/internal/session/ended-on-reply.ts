/**
 * Whether a run ended on a reply of the session's: words it
 * finished, which told the person something. A run they stopped, one
 * that failed, one cut short and one that ended on no words told
 * them nothing, so a line they type after it answers nothing it said.
 */

import { isRecord } from "../record.ts";

/**
 * Whether the run whose `messages` these are, as pi gives them when
 * it ends, ended on a reply: its last message the session's own,
 * finished, with words in it.
 */
export function endedOnReply(messages: readonly unknown[]): boolean {
	const last = messages.at(-1);
	if (!isRecord(last)) return false;
	if (last.role !== "assistant" || last.stopReason !== "stop") return false;
	const { content } = last;
	return (
		Array.isArray(content) &&
		content.some(
			(part) =>
				isRecord(part) &&
				part.type === "text" &&
				typeof part.text === "string" &&
				part.text.trim() !== "",
		)
	);
}
