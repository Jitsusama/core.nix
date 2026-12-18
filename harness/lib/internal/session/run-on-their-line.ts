/**
 * Whether the run under way in a session is on a line of the
 * person's: one their line began, or one they typed into.
 *
 * What a session does in such a run it does on their word, and what
 * it does in any other it does by its own judgement: a turn the
 * harness began, for a peer's message, a job's report or a context
 * made smaller, is no ask of theirs, however many lines they typed
 * to the session before it. A hypha says who asked for it by this as
 * it is made (extensions/quest-workflow/sessions/asker-at-birth.ts).
 *
 * Read from the log, as their lines are read wherever they hold
 * something back for their word (person-behind.ts): a page's line
 * and an open's unvouched words are theirs here too, since unsure is
 * theirs. The run their newest line stands in is over once a message
 * of the session's ended it, however it ended, or once the harness
 * began a turn after it, which it does only from idle
 * (../automated.ts). A run no message ended and no such turn
 * followed is read as still going, so what can't be told is theirs.
 */

import { automatedReasonOf } from "../automated.ts";
import { isRecord } from "../record.ts";
import { userTextOf } from "./driven.ts";
import { commandLine, ownLines, startDoubted } from "./person-behind.ts";

/** Whether the log entry `entry` ends a run, or is a turn the harness began. */
function endsTheirRun(entry: unknown): boolean {
	const text = userTextOf(entry);
	if (text !== undefined) return automatedReasonOf(text) !== undefined;
	if (!isRecord(entry) || entry.type !== "message") return false;
	const message = entry.message;
	return (
		isRecord(message) &&
		message.role === "assistant" &&
		message.stopReason !== "toolUse"
	);
}

/**
 * Whether the run under way in the log `branch` is on a line of the
 * person's, a page's line and an open's unvouched words among
 * theirs: their newest line stands in it, and nothing after that
 * line ended the run or began another. False where the log holds no
 * line of theirs.
 */
export function runOnTheirLine(
	branch: readonly unknown[],
	args: readonly string[] = commandLine(),
	doubted: boolean = startDoubted(),
): boolean {
	const newest = ownLines(branch, args, doubted, true).at(-1);
	if (newest === undefined) return false;
	return !branch.slice(branch.lastIndexOf(newest.entry) + 1).some(endsTheirRun);
}
