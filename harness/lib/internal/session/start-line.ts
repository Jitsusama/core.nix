/**
 * Whether a line a plain pi read is a prompt its command line started
 * it with, which pi sends on through the door a typed line takes.
 *
 * A plain pi sends each prompt of its command line once, idle, from
 * its terminal side, before it reads a line from the person. The
 * first is whatever idle line comes first, since pi joins a file's
 * text to it and no argument then holds its words; each one after is
 * a line in the very words of a message not yet sent, and none is
 * looked for once an idle line in other words has come. A line queued
 * under a run is the person's, typed while a start's prompt ran, and
 * leaves the rest still to come. The command line is read as pi reads
 * it (first-prompt.ts), so a flag's value is no prompt.
 *
 * Each reader asks of every line it is handed and keeps what is left
 * to come under a name of its own, for the process: pi hands each of
 * its hooks a line in turn, so two readers asked of one line each
 * count it, and a reload loads a reader anew with the same command
 * line. One first asked once a run has started, as by a reload onto
 * it, looks for none, the start's prompt having had its run.
 *
 * Two are left wrong. Where pi refused its first prompt, the first
 * idle line typed after is read in its place; and what was piped in
 * with no prompt on the command line is read as typed.
 */

import type { InputEvent } from "@earendil-works/pi-coding-agent";
import { sessionSlot } from "../../core/session/index.ts";
import { startPrompts } from "./first-prompt.ts";
import { firstPromptSlot } from "./first-prompt-slot.ts";

/** What a plain pi's command line gave it that a reader has yet to see sent on. */
interface StartLeft {
	/** Its first prompt: a message, a file's text, or both joined. */
	first: boolean;
	/** The messages after the first, each sent on whole. */
	later: string[];
}

/**
 * Whether the line `event` says is one the command line `argv` started
 * this plain pi with, as `reader` has counted them: the name it keeps
 * what is left under. Asked once of each line pi reads, in order.
 */
export function startsLine(
	reader: string,
	event: Pick<InputEvent, "source" | "text" | "streamingBehavior">,
	argv: readonly string[],
): boolean {
	if (event.source !== "interactive" || event.streamingBehavior) return false;
	const left = sessionSlot<StartLeft>(reader, undefined, () => {
		if (firstPromptSlot().ran) return { first: false, later: [] };
		const given = startPrompts(argv);
		return { first: given.first, later: [...given.later] };
	});
	if (left.first) {
		left.first = false;
		return true;
	}
	const at = left.later.indexOf(event.text);
	if (at < 0) {
		left.later = [];
		return false;
	}
	left.later.splice(at, 1);
	return true;
}
