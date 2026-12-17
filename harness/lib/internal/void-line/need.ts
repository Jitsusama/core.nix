/**
 * What a cell is sent of a line the person said into the void: his
 * words whole as a carried line (lib/mesh/line-need.ts), under one
 * sentence of the program's saying how it came, and what he had in
 * front of him after them.
 *
 * No model writes any of it. The void's session used to quote his
 * words into a message of its own; here the sentence is fixed, his
 * words go between the carried line's marks with their sum, and the
 * rows the launcher attached are said to be the launcher's, so a
 * reader never takes a window's title for something he typed.
 */

import { lineNeedText } from "../../mesh/line-need.ts";

/** A line as its cell is sent it. */
export interface Carried {
	/** His words, without what the launcher attached. */
	readonly words: string;
	/** When he pressed Return, in milliseconds. */
	readonly at: number;
	/** This machine, as its realm names it. */
	readonly machine: string;
	/** The `Attached:` rows the launcher sent with it, each a line. */
	readonly rows: readonly string[];
}

/** What every such message asks of the cell that reads it. */
const ANSWER_IT =
	"Answer this when you take it up, and again when it lands, is answered or is let go, saying in a line what it became. If it is not yours, answer «not mine» and whose you think it is.";

/** The heading the launcher's rows go under. */
const ROWS =
	"What they had in front of them as they said it, in the launcher's words and not theirs:";

/** His words as a carried line, then the launcher's rows where it sent any. */
function carried(line: Carried): string {
	const text = lineNeedText({
		at: new Date(line.at).toISOString(),
		machine: line.machine,
		how: "void",
		words: line.words,
	});
	return line.rows.length === 0 ? text : [text, ROWS, ...line.rows].join("\n");
}

/**
 * What the cell that claims a line is sent: that it came from the void
 * at `time` by a program, since `how`, then the line.
 */
export function claimedText(line: Carried, time: string, how: string): string {
	return [
		`The person said this into the void at ${time} and a program sent it straight to you (why you: your cell ${how}); no session read or reworded it. ${ANSWER_IT}`,
		carried(line),
	].join("\n");
}

/** What the cell that has a line is sent of his reply in its thread. */
export function replyText(line: Carried, thread: string): string {
	return [
		`The person replied in the thread of the line they said into the void at ${thread}, which you have; a program sent it and no session read or reworded it.`,
		carried(line),
	].join("\n");
}

/** What the cell that has a line is sent when he takes it back. */
export function takenText(thread: string): string {
	return `The person took back the line they said into the void at ${thread}: stop work on it, and answer in a line what you had done.`;
}
