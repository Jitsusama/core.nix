/**
 * A command line unfolded: the line as written with each command
 * substitution cut out of it, then what each substitution holds, read
 * as a line of its own.
 *
 * The shell runs what stands in `$(...)` and in backticks, in a
 * double-quoted word as much as outside one, so a reader that takes a
 * quoted word for data never sees the commands in it. Unfolded, each
 * of them stands where a command starts on a line of its own.
 *
 * Not unfolded: a substitution in a heredoc's body, which is taken out
 * with the body; one that nothing closes, or nested deeper than any
 * line a person writes, which stays where it stood; and arithmetic, `$((...))`, which runs nothing but the substitutions
 * in it, which are unfolded. What was read is counted, so a reader can
 * hold the count against the line and tell that something is left. A
 * comment is left out of each line, since the shell reads none of it
 * and a quote in one would hide the words after it.
 *
 * Misread: a substitution holding a `case` whose pattern closes a
 * bracket it never opened is cut at that bracket. Bare, the rest then
 * stands on the line as words; in a double-quoted word it is read as
 * that word's data, and only what the rest names can tell.
 */

import { matchHeredocs } from "./parse.ts";

/** What stands in a line where a substitution was cut out of it. */
export const CUT = "$_";

/** A command line unfolded. */
export interface Unfolded {
	/**
	 * The line with its substitutions cut out, then each substitution's
	 * own line, cut the same way, a line's own before those within it.
	 */
	readonly lines: readonly string[];
	/**
	 * How many `$(` and backticks were read: one for each `$(...)` cut
	 * out and each arithmetic walked into, two for each backtick pair.
	 */
	readonly read: number;
}

/** Characters that end a word, so a `#` after one opens a comment. */
const ENDS_WORD = /[\s;&|()]/;

/** How deep substitutions may nest and still be read. */
const DEEPEST = 64;

/** The index just past the single-quoted span opening at `open`. */
function pastSingle(text: string, open: number): number {
	const close = text.indexOf("'", open + 1);
	return close < 0 ? text.length : close + 1;
}

/**
 * The index just past the backtick closing the one at `open`, or -1
 * when none does.
 */
function pastBackticks(text: string, open: number): number {
	for (let i = open + 1; i < text.length; i++) {
		if (text[i] === "\\") i++;
		else if (text[i] === "`") return i + 1;
	}
	return -1;
}

/**
 * The index just past the bracket closing the one at `open`, read as
 * the shell reads it: brackets in a quoted word or a comment are data,
 * and those of a substitution within are its own. -1 when none closes
 * it, or when substitutions nest past `DEEPEST` within it.
 */
function pastBracket(text: string, open: number, nested = 0): number {
	if (nested > DEEPEST) return -1;
	let depth = 0;
	let inDouble = false;
	for (let i = open; i < text.length; i++) {
		const ch = text[i];
		if (ch === "\\") {
			i++;
		} else if (ch === "`" || (ch === "$" && text[i + 1] === "(")) {
			const past =
				ch === "`"
					? pastBackticks(text, i)
					: pastBracket(text, i + 1, nested + 1);
			if (past < 0) return -1;
			i = past - 1;
		} else if (ch === '"') {
			inDouble = !inDouble;
		} else if (inDouble) {
			// A double-quoted word's other characters are data.
		} else if (ch === "'") {
			i = pastSingle(text, i) - 1;
		} else if (ch === "#" && ENDS_WORD.test(text[i - 1] ?? "")) {
			// A comment runs to its line's end, and nothing in it closes.
			const end = text.indexOf("\n", i);
			if (end < 0) return -1;
			i = end;
		} else if (ch === "(") {
			depth++;
		} else if (ch === ")") {
			depth--;
			if (depth === 0) return i + 1;
		}
	}
	return -1;
}

/** A substitution found in a line: what it holds and where it ends. */
interface Substitution {
	readonly holds: string;
	readonly past: number;
	readonly read: number;
}

/**
 * The substitution opening at `at`, or nothing when none is read
 * there. `inDouble` says it stands in a double-quoted word.
 */
function substitutionAt(
	text: string,
	at: number,
	inDouble: boolean,
): Substitution | undefined {
	if (text[at] === "`") {
		const past = pastBackticks(text, at);
		if (past < 0) return undefined;
		// Within backticks a backslash is dropped ahead of these three,
		// and in a double-quoted word ahead of a double quote as well.
		const dropped = inDouble ? /\\([`$\\"])/g : /\\([`$\\])/g;
		const holds = text.slice(at + 1, past - 1).replace(dropped, "$1");
		return { holds, past, read: 2 };
	}
	if (text[at] !== "$" || text[at + 1] !== "(") return undefined;
	const past = pastBracket(text, at + 1);
	if (past < 0) return undefined;
	return { holds: text.slice(at + 2, past - 1), past, read: 1 };
}

/** Whether what a `$(...)` holds is arithmetic: one bracket, closed last. */
const isArithmetic = (holds: string) =>
	holds.startsWith("(") && pastBracket(holds, 0) === holds.length;

/** One line with its substitutions cut out, and what each held. */
function cut(text: string): { line: string; held: string[]; read: number } {
	let line = "";
	let read = 0;
	const held: string[] = [];
	let inDouble = false;
	let wordStarts = true;
	let i = 0;
	while (i < text.length) {
		const ch = text[i] ?? "";
		const found = substitutionAt(text, i, inDouble);
		if (ch === "\\") {
			line += text.slice(i, i + 2);
			i += 2;
		} else if (found && isArithmetic(found.holds)) {
			// Walked into, so what it holds is cut where it stands.
			read += found.read;
			line += ch;
			i++;
		} else if (found) {
			read += found.read;
			held.push(found.holds);
			line += CUT;
			i = found.past;
		} else if (ch === '"') {
			inDouble = !inDouble;
			line += ch;
			i++;
		} else if (!inDouble && ch === "'") {
			const past = pastSingle(text, i);
			line += text.slice(i, past);
			i = past;
		} else if (!inDouble && ch === "#" && wordStarts) {
			// Left out of the line, up to the line end that closes it.
			const end = text.indexOf("\n", i);
			i = end < 0 ? text.length : end;
		} else {
			line += ch;
			i++;
		}
		wordStarts = !inDouble && ENDS_WORD.test(text[i - 1] ?? "");
	}
	return { line, held, read };
}

/**
 * `command` with each heredoc taken out: its operator, delimiter and
 * body, and nothing else. The rest of the line that opens it stays,
 * since the shell reads those words as it reads any others, with any
 * `<<` in it blanked, so that a reader after this one takes nothing
 * there for a heredoc of its own.
 */
export function withoutHeredocs(command: string): string {
	let result = command;
	for (const heredoc of matchHeredocs(command).reverse()) {
		result =
			result.slice(0, heredoc.index) +
			heredoc.openerRest.replaceAll("<<", "  ") +
			result.slice(heredoc.index + heredoc.length);
	}
	return result;
}

/**
 * Unfold a command line that holds no heredoc: the line with each
 * substitution cut down to `$_`, then each substitution's own line.
 */
export function unfold(command: string): Unfolded {
	const lines: string[] = [];
	let read = 0;
	const walk = (text: string) => {
		const one = cut(text);
		lines.push(one.line);
		read += one.read;
		for (const held of one.held) walk(held);
	};
	walk(command);
	return { lines, read };
}
