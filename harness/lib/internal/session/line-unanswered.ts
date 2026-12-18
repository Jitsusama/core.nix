/**
 * Whether the newest line the person typed in a session has no
 * finished reply.
 *
 * A line of theirs in a session a cell asked for does not make that
 * cell's work their ask: what is theirs there is the line itself, and
 * it is delivered once the run it began ended on a finished reply. A
 * line whose run failed, was cut short or never began is not, and is
 * something they can act on, so a session's own end and the close of
 * its hypha hold for that alone (lib/mesh/whose-work.ts).
 *
 * Only the newest line is read: a later line of theirs that was
 * answered says they were there after an earlier one failed, and had
 * a reply.
 *
 * The same reading is a session's one word of their lines, which its
 * machine says beside its hypha's README for a close on a machine that
 * lacks its log (../quest/sessions/lines-said.ts).
 */

import { isRecord } from "../record.ts";
import { endedOnReply } from "./ended-on-reply.ts";
import { commandLine, nodeToAsk, ownLines } from "./person-behind.ts";

/**
 * What a session's log says of the newest line the person typed in it:
 * `never`, it holds no line of theirs; `answered`, the newest has a
 * finished reply; `unanswered`, it has none.
 */
export type LineWord = "never" | "answered" | "unanswered";

/** The message a log entry holds, where it holds one. */
function messageOf(entry: unknown): Record<string, unknown> | undefined {
	if (!isRecord(entry) || entry.type !== "message") return undefined;
	return isRecord(entry.message) ? entry.message : undefined;
}

/**
 * Whether the newest line of the person's in the log `branch`, a
 * page's line and an open's unvouched words among theirs, has no
 * finished reply: nothing of the session's follows it, or the run it
 * began ended failed, stopped, cut short or on no words. A run still
 * going, as the one that asks this is, has not ended, and its line is
 * not read as unanswered; a run no message ended is read on into the
 * next, since the log does not say where it stopped. False where the
 * log holds no line of theirs.
 */
export function newestLineUnanswered(
	branch: readonly unknown[],
	args: readonly string[] = commandLine(),
	doubted: boolean = nodeToAsk(process.env) !== undefined,
): boolean {
	const newest = ownLines(branch, args, doubted, true).at(-1);
	if (newest === undefined) return false;
	const replies = branch
		.slice(branch.lastIndexOf(newest.entry) + 1)
		.flatMap((entry): Record<string, unknown>[] => {
			const message = messageOf(entry);
			return message === undefined ? [] : [message];
		})
		.filter((message) => message.role === "assistant");
	if (replies.length === 0) return true;
	const ended = replies.find((message) => message.stopReason !== "toolUse");
	return ended !== undefined && !endedOnReply([ended]);
}

/**
 * The one word the log `branch` says of the person's lines, read as
 * {@link newestLineUnanswered} reads it: a run still going leaves its
 * line `answered`, so whoever says the word says `unanswered` from
 * the line until its run ends.
 */
export function lineWordOf(
	branch: readonly unknown[],
	args: readonly string[] = commandLine(),
	doubted: boolean = nodeToAsk(process.env) !== undefined,
): LineWord {
	if (newestLineUnanswered(branch, args, doubted)) return "unanswered";
	return ownLines(branch, args, doubted, true).length > 0
		? "answered"
		: "never";
}
