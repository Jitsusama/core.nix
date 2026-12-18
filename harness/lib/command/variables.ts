/**
 * What a word of a command line says without running anything: its
 * value as the shell would hand it on, where each variable it names
 * was set to plain words earlier in the same line.
 *
 * A reader that has to know which folder a command runs in, as one
 * that reads a commit before it is made, was stopped by
 * `T=/work/tree; cd "$T" && git commit`, though the line itself says
 * where `$T` leads. This follows such a variable, and only such a
 * one. Whatever it can't be sure of stays unread, so its caller
 * refuses or asks as it did before rather than judging a folder the
 * shell would never reach:
 *
 * - A variable counts where it is set by a command of its own,
 *   `NAME=value` or `export NAME=value`, that has surely run once the
 *   command asking does: at the line's start, after `;` or a newline,
 *   or after `&&` with nothing but `&&` from there on. One set after
 *   `||`, in a pipeline or in the background is forgotten.
 * - `NAME=value command` sets it for that command alone, and the
 *   shell fills the command's words before it does.
 * - Nothing is followed where what stands before the asking command
 *   holds a subshell, a substitution, a brace group, control flow or
 *   what may be a comment,
 *   or a command that sets variables some other way (`read`, `eval`,
 *   `source`, `declare`, `unset`, `printf -v` and their like), nor
 *   where the line sets `IFS`, `HOME` or `CDPATH`, which change how a
 *   word or a `cd` is read.
 * - A variable the line never sets, as `$HOME` or `$TMPDIR`, is not
 *   read from this process: the shell's may differ.
 */

import { homedir } from "node:os";
import { tokenize } from "./tokenize.ts";
import type { CommandLine, Connector, SimpleCommand } from "./types.ts";

/** The variables a line has set, by name. */
type Variables = ReadonlyMap<string, string>;

/** No variable at all. */
const NONE: Variables = new Map();

/** A variable's name. */
const NAME = /^[A-Za-z_][A-Za-z0-9_]*/;

/** A word that sets a variable: its name, then its value as written. */
const SETS = /^([A-Za-z_][A-Za-z0-9_]*)=(.*)$/s;

/** A word that adds to a variable or sets one part of an array. */
const SETS_PART = /^[A-Za-z_][A-Za-z0-9_]*(?:\[[^\]]*\])?\+?=/;

/** What the shell splits a bare word on, or reads as a pattern. */
const SPLITS_OR_MATCHES = /[\s*?[\]{}]/;

/** A character a bare word can't hold as itself. */
const NOT_PLAIN = /[*?[\]{}()`]/;

/**
 * A character what stands after `NAME=` can't hold as itself: a
 * substitution's, an array's, a redirect written against it, or a
 * tilde past its start.
 */
const NOT_A_VALUE = /[()`<>~]/;

/**
 * What may open a comment, which the command model reads as words:
 * a `#` where a word begins, quoted or not.
 */
const COMMENT = /(?:^|\s)#/;

/** The variables the shell keeps itself, which a `cd` moves. */
const SHELL_KEEPS = new Set(["PWD", "OLDPWD"]);

/** The variables that change how a word or a `cd` is read. */
const CHANGES_READING = new Set(["IFS", "HOME", "CDPATH"]);

/** The words in front of a command that run it as it stands. */
const RUNS_NEXT = new Set(["command", "builtin", "time", "!"]);

/** The commands that set variables in ways not read here. */
const SETS_UNSEEN = new Set([
	".",
	"declare",
	"eval",
	"getopts",
	"let",
	"local",
	"mapfile",
	"read",
	"readarray",
	"readonly",
	"source",
	"trap",
	"typeset",
	"unset",
]);

/**
 * The value of `text`, a word as written, with each variable of
 * `known` filled in; nothing where the shell would have to run
 * something, match a pattern or read a variable not known to say it.
 * As a `word` it is one argument of a command, so a bare variable
 * that would split or match makes it unread; as an `assignment` it is
 * what stands after `NAME=`, which the shell neither splits nor
 * matches.
 */
export function staticValue(
	text: string,
	known: Variables = NONE,
	place: "word" | "assignment" = "word",
): string | undefined {
	let out = "";
	let at = 0;
	if (text.startsWith("~")) {
		// `~name`, `~+` and `~-` are another account's home or a folder
		// the shell remembers.
		if (text.length > 1 && text[1] !== "/") return undefined;
		out = homedir();
		at = 1;
	}
	while (at < text.length) {
		const ch = text[at] ?? "";
		if (ch === "'") {
			const close = text.indexOf("'", at + 1);
			if (close === -1) return undefined;
			out += text.slice(at + 1, close);
			at = close + 1;
		} else if (ch === '"') {
			const quoted = doubleQuoted(text, at + 1, known);
			if (quoted === undefined) return undefined;
			out += quoted.value;
			at = quoted.end;
		} else if (ch === "\\") {
			// The tokenizer ends a word at a space, escaped or not, so a
			// word ending in a backslash is one it cut short.
			const next = text[at + 1];
			if (next === undefined) return undefined;
			out += next;
			at += 2;
		} else if (ch === "$") {
			const filled = variableAt(text, at, known);
			if (filled === undefined) return undefined;
			if (
				place === "word" &&
				(filled.value === "" || SPLITS_OR_MATCHES.test(filled.value))
			) {
				return undefined;
			}
			out += filled.value;
			at = filled.end;
		} else {
			// After `NAME=` a tilde is filled past a colon too.
			if ((place === "word" ? NOT_PLAIN : NOT_A_VALUE).test(ch)) {
				return undefined;
			}
			out += ch;
			at++;
		}
	}
	return out;
}

/** A piece of a word once read: what it says, and where the next begins. */
interface Piece {
	readonly value: string;
	readonly end: number;
}

/** What stands in double quotes from `at`, the character after the opening quote. */
function doubleQuoted(
	text: string,
	from: number,
	known: Variables,
): Piece | undefined {
	let value = "";
	let at = from;
	for (;;) {
		const ch = text[at];
		if (ch === undefined || ch === "`") return undefined;
		if (ch === '"') return { value, end: at + 1 };
		if (ch === "\\") {
			// In double quotes a backslash escapes only these, and joins a
			// line; before anything else it is itself.
			const next = text[at + 1] ?? "";
			if (next === "\n") at += 2;
			else if ('$`"\\'.includes(next) && next !== "") {
				value += next;
				at += 2;
			} else {
				value += ch;
				at++;
			}
		} else if (ch === "$") {
			const filled = variableAt(text, at, known);
			if (filled === undefined) return undefined;
			value += filled.value;
			at = filled.end;
		} else {
			value += ch;
			at++;
		}
	}
}

/** The variable named at the `$` at `at`, as `$NAME` or `${NAME}` and nothing more. */
function variableAt(
	text: string,
	at: number,
	known: Variables,
): Piece | undefined {
	const braced = text[at + 1] === "{";
	const from = at + (braced ? 2 : 1);
	const name = NAME.exec(text.slice(from))?.[0];
	if (name === undefined) return undefined;
	const end = from + name.length;
	if (braced && text[end] !== "}") return undefined;
	const value = known.get(name);
	return value === undefined
		? undefined
		: { value, end: braced ? end + 1 : end };
}

/**
 * What joins the command at `index` to the one before it: the
 * operator between them, a newline counting only where no other
 * stands, since a line may break after `&&`. Nothing for the first.
 */
function joinBefore(
	line: CommandLine,
	index: number,
): Connector["op"] | undefined {
	const from = line.commands[index - 1]?.span.end ?? 0;
	const to = line.commands[index]?.span.start ?? line.source.length;
	const between = line.connectors
		.filter(({ span }) => span.start >= from && span.end <= to)
		.map(({ op }) => op);
	return between.find((op) => op !== "\n") ?? between[0];
}

/**
 * Whether the command at `index` has surely run, and in this shell,
 * once a command that begins at `before` does.
 */
function surelyRan(line: CommandLine, index: number, before: number): boolean {
	const after: (Connector["op"] | undefined)[] = [];
	for (let next = index + 1; next < line.commands.length; next++) {
		if ((line.commands[next]?.span.start ?? before) > before) break;
		after.push(joinBefore(line, next));
	}
	// A part of a pipeline runs in a shell of its own, and so does a
	// whole list of commands joined by `&&` and `||` that ends in `&`.
	const [next] = after;
	if (next === "|" || next === "|&") return false;
	const ends = after.find((op) => op === ";" || op === "\n" || op === "&");
	if (ends === "&") return false;
	if (index === 0) return true;
	const led = joinBefore(line, index);
	if (led === ";" || led === "\n" || led === "&") return true;
	return led === "&&" && after.every((op) => op === "&&");
}

/** The words of `command` that set a variable, where it does nothing else; nothing where it isn't such a command. */
function settings(command: SimpleCommand): readonly string[] | undefined {
	const words = command.argv.map(({ text }) => text);
	if (words.length === 0) return command.assignments.map(({ text }) => text);
	// `export NAME=value`, and `export NAME`, which sets nothing. One
	// with a flag does something else.
	if (words[0] !== "export" || command.assignments.length > 0) return undefined;
	const named = words.slice(1);
	return named.every((word) => /^[A-Za-z_]/.test(word)) ? named : undefined;
}

/**
 * Whether a word of `command` ends in a backslash: the command model
 * ends a word, and a command, at a space or an operator the shell
 * would take as escaped, so what it reads there is not what runs.
 */
function cutShort(command: SimpleCommand): boolean {
	return [
		...command.assignments,
		...command.argv,
		...command.redirects.flatMap(({ target }) => (target ? [target] : [])),
	].some(({ text }) => text.endsWith("\\"));
}

/** Whether `command` may set a variable in a way not read here. */
function setsUnseen(command: SimpleCommand): boolean {
	const words = command.argv.map(({ text }) => text);
	const name = words.find((word) => !RUNS_NEXT.has(word)) ?? "";
	return (
		SETS_UNSEEN.has(name) ||
		SETS_PART.test(name) ||
		name === "export" ||
		(name === "printf" && words.some((word) => word.startsWith("-v")))
	);
}

/**
 * The variables `line` has surely set to plain words once the command
 * that begins at `before` runs. None where what stands before it
 * can't be read for certain, as the file's opening says.
 */
export function variablesBefore(line: CommandLine, before: number): Variables {
	const ahead = line.source.slice(0, before);
	if (COMMENT.test(ahead) || !tokenize(ahead).supported) return NONE;
	const known = new Map<string, string>();
	for (const [index, command] of line.commands.entries()) {
		if (command.span.start >= before) break;
		if (cutShort(command)) return NONE;
		const sets = settings(command);
		// `export` has all its words filled before it sets any of them.
		const filled = command.argv.length > 0 ? new Map(known) : known;
		if (sets === undefined) {
			if (setsUnseen(command)) return NONE;
			continue;
		}
		const ran = surelyRan(line, index, before);
		for (const word of sets) {
			const [, name, written] = SETS.exec(word) ?? [];
			if (name === undefined || written === undefined) {
				// `export NAME` sets nothing; any other word is one not read.
				if (NAME.exec(word)?.[0] !== word) return NONE;
				continue;
			}
			if (CHANGES_READING.has(name)) return NONE;
			const value =
				ran && !SHELL_KEEPS.has(name)
					? staticValue(written, filled, "assignment")
					: undefined;
			if (value === undefined) known.delete(name);
			else known.set(name, value);
		}
	}
	return known;
}
