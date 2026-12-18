/**
 * Putting a set-aside step before a git command that throws work away.
 *
 * A hard reset, a checkout of every path, a forced branch delete and
 * a forced clean were refused every time, which held work the person
 * asked for and handed it back to them to run by hand. They run now,
 * each behind a step (`aside.sh`) that keeps what it would lose, under
 * a ref or moved aside, and says the command that brings it back.
 *
 * A restore, a checkout of paths or a forced one, a forced switch and
 * a reset that merges throw away uncommitted work too, in the files
 * they name, and were never refused. The same step goes before each
 * where it can, and where it can't they run as written, as they did:
 * nothing is refused that ran before.
 *
 * The step goes before the command as a command of its own, joined by
 * `&&`, and the command is left exactly as written after it, so
 * whatever reads the line later reads the same git command. That holds
 * only where the command is a plain step of a chain: first on the
 * line, or after `;`, `&&` or a newline. After `||` or a pipe the join
 * would change which commands run, and inside a substitution, a group
 * or a loop there is no place for it, so none is given and the command
 * stays refused. One of those elsewhere on the line changes nothing
 * for a command outside it (`nested.ts`): a variable set from a
 * substitution, a subshell or a loop may stand before the command or
 * after it.
 *
 * The line is read here command by command, and every command on it
 * that can't be brought back must take the step, or none is given.
 * A count of steps against what the guard found is not enough: the
 * guard splits a line its own way, and a clean sent after a reset by
 * a lone `&` is one find to it and two commands to the shell.
 */

import { existsSync } from "node:fs";
import { fileURLToPath } from "node:url";
import {
	applyEdits,
	type CommandLine,
	type Connector,
	type Edit,
	type SimpleCommand,
	tokenize,
	type Word,
} from "../../lib/command/index.ts";
import {
	type DestructiveMatch,
	detectDestructiveCommand,
} from "../../lib/core/internal/guardian/history-gate.ts";
import { discardsWork, movedTo } from "../../lib/mesh/rewrite.ts";
import { stripShellData } from "../../lib/shell/index.ts";
import {
	commentSpans,
	type Nested,
	nestedSpans,
	overlaps,
	unpaired,
} from "./nested.ts";

/** The step itself, a script beside this file. */
const STEP = fileURLToPath(new URL("./aside.sh", import.meta.url));

/** What may join a command to the one before it and still take the step. */
const PLAIN_JOINS = new Set([";", "&&", "\n"]);

/**
 * What the shell reads anew each time it meets it: a substitution, or
 * a variable that moves between two reads. The step is handed the
 * command's words as written, so the shell reads them once for the
 * step and once for git, and such a word would name one thing to keep
 * and another to throw away.
 */
const READ_ANEW =
	/\$\(|`|[<>]\(|\$\{?(?:RANDOM|SRANDOM|SECONDS|EPOCHSECONDS|EPOCHREALTIME|LINENO|\?|_(?![A-Za-z0-9_]))/;

/** What moves the shell to another folder for the commands after it. */
const MOVES = new Set(["cd", "pushd", "popd"]);

/**
 * A pattern the shell matches against the folder's files. The step
 * before a clean moves files, so the shell reads such a word once for
 * the step and, the matches gone, hands git the pattern itself the
 * second time, which reaches into folders the first reading never
 * did. In quotes git reads it both times.
 */
const SHELL_PATTERN = /[*?[]/;

/** Whether `text`, a command as written, holds a pattern the shell reads. */
const holdsPattern = (text: string) =>
	SHELL_PATTERN.test(stripShellData(text).replace(/\\./g, ""));

/** A line with the step before each command that can take it. */
export interface SetAside {
	/** The line as it runs. */
	readonly call: string;
	/**
	 * How many of its commands throw away uncommitted work and run as
	 * written, with no copy kept, being written where no step can go.
	 */
	readonly asWritten: number;
}

/**
 * A command that can't be brought back, written where no step can go
 * before it: why none can, and how to write it so that one does.
 */
export interface Misplaced {
	/** The command as written, or from its `git` on where it is inside something. */
	readonly text: string;
	/** What is so of it here, as the end of a sentence it opens. */
	readonly why: string;
	/** What to write in its place, as an instruction. */
	readonly way: string;
}

/** The way on for a command whose place on the line is what is wrong. */
const AS_A_STEP =
	"write it as a step of its own, first on the line or after `&&`, `;` or a newline";

/** `path` as one shell word, read as it is whatever it holds. */
const asWritten = (path: string) => `'${path.replaceAll("'", `'\\''`)}'`;

/**
 * `command` with the step before each of its commands that `matches`
 * says can be set aside for, or nothing where any of them is written
 * where the step can't go. `command` is the line with its force pushes
 * already leased, since a lease changes no other command.
 *
 * The step also goes before each command that throws away uncommitted
 * work without being one of `matches`, read in `cwd` and then where
 * a plain `cd` on the line moves to; one written where the step can't
 * go is left as it is, and counted.
 * Nothing is answered where no step was put anywhere.
 */
export function setAside(
	command: string,
	matches: readonly DestructiveMatch[],
	cwd?: string,
): SetAside | null {
	const wanted = matches.filter((match) => match.keeps !== undefined).length;
	const { edits, kept, unkept, misplaced, unkeepable } = stepsFor(command, cwd);
	if (unkeepable || misplaced.length > 0) return null;
	if (kept !== wanted || edits.length === 0) return null;
	return { call: applyEdits(command, edits), asWritten: unkept };
}

/**
 * The commands of `command` that can't be brought back and are
 * written where no step can go before them, in the line's order: what
 * a refusal of the line names, with the way each is written to run.
 */
export function misplacedOn(command: string, cwd?: string): Misplaced[] {
	return stepsFor(command, cwd).misplaced;
}

/** What a read of a line found: its steps, and what takes none. */
interface Steps {
	/** The step before each command that takes one. */
	readonly edits: Edit[];
	/** How many of those commands can't be brought back. */
	readonly kept: number;
	/** How many that only throw uncommitted work away take none. */
	readonly unkept: number;
	/** Each that can't be brought back and takes none. */
	readonly misplaced: Misplaced[];
	/** Whether one can't be brought back and no step keeps a copy of it. */
	readonly unkeepable: boolean;
}

/** `command` read command by command for the steps it takes. */
function stepsFor(command: string, cwd: string | undefined): Steps {
	const line = tokenize(command);
	const nested = nestedSpans(line);
	const comments = commentSpans(line);
	const commented = (span: SimpleCommand["span"]) =>
		comments.some((comment) => overlaps(comment, span));
	// A line whose brackets or keywords pair with nothing is read as
	// one part, and no way of writing a command on it is known to run.
	const unread = unpaired(line);
	const told = new Set<Nested>();
	const edits: Edit[] = [];
	const misplaced: Placed[] = [];
	let unkeepable = false;
	let kept = 0;
	let unkept = 0;
	let dir = cwd;
	let mayNotHaveMoved = false;
	let before = 0;
	for (const one of line.commands) {
		// A comment's words are no command, and what joins the command
		// before it to the one after it is read past it: an `||` with a
		// comment after it still joins the next line's command.
		const opens = { start: one.span.start, end: one.span.start + 1 };
		if (commented(opens)) continue;
		const joins = joinedBy(line, before, one.span.start).filter(
			({ span }) => !commented(span),
		);
		before = one.span.end;
		// A move after an and ran only where what came before it ended
		// well, so past that run of ands the folder is not known.
		if (mayNotHaveMoved && joins.some(({ op }) => op !== "&&")) {
			dir = undefined;
			mayNotHaveMoved = false;
		}
		const words = said(one);
		const [first] = words;
		const last = words.at(-1);
		if (first === undefined || last === undefined) continue;
		const around = [one.span, ...joins.map(({ span }) => span)];
		const inside = nested.filter((part) =>
			around.some((span) => overlaps(part, span)),
		);
		if (leavesFolderUnknown(one, first, inside)) {
			dir = undefined;
			mayNotHaveMoved = false;
		} else if (inside.length === 0 && MOVES.has(first.text)) {
			const next = line.connectors.find(
				({ span }) => span.start >= one.span.end,
			);
			dir = movedBy(words, next ? [...joins, next] : joins, dir);
			mayNotHaveMoved = joins.some(({ op }) => op === "&&");
		}
		const text = line.source.slice(first.span.start, last.span.end);
		const found = detectDestructiveCommand(stripShellData(text));
		const must = found?.severity === "irrecoverable";
		if (must && found.keeps === undefined) unkeepable = true;
		if (!must && !discards(words, dir)) continue;
		// Inside a part where its `git` stands within one, or it is
		// joined from within one. A part that only opens among its words
		// is a word of its own, and is said as that where it can be.
		const git = first.span.start + Math.max(0, text.search(/\bgit\b/));
		const enclosed = inside.some(
			(part) =>
				overlaps(part, { start: git, end: git + 1 }) ||
				joins.some(({ span }) => overlaps(part, span)),
		);
		const wrong = enclosed
			? ENCLOSED
			: (misjoined(joins) ??
				miswritten(one, first, last) ??
				misread(text, cleans(found, words)) ??
				(inside.length > 0 ? ENCLOSED : undefined));
		if (wrong !== undefined) {
			const shown = enclosed ? fromItsGit(text) : text;
			if (!must) unkept += 1;
			else if (unread) unkeepable = true;
			else {
				const at = first.span.start;
				misplaced.push({ at, text: atMost(shown), ...wrong });
				for (const part of inside) told.add(part);
			}
			continue;
		}
		if (must) kept += 1;
		edits.push({
			span: { start: first.span.start, end: first.span.start },
			text: `bash ${asWritten(STEP)} ${text} && `,
		});
	}
	// The shell may read a command inside a part that nothing above
	// read as one, as it does one that opens a substitution set to a
	// variable, so each part nothing was said of is read by itself.
	for (const part of unread ? [] : nested) {
		if (told.has(part)) continue;
		const hidden = hiddenIn(line.source.slice(part.start, part.end));
		if (hidden === undefined) continue;
		misplaced.push({ at: part.start, text: atMost(hidden), ...ENCLOSED });
	}
	misplaced.sort((a, b) => a.at - b.at);
	return {
		edits,
		kept,
		unkept,
		misplaced: misplaced.map(({ text, why, way }) => ({ text, why, way })),
		unkeepable,
	};
}

/** A misplaced command and where on the line it stands. */
interface Placed extends Misplaced {
	readonly at: number;
}

/**
 * A command within a part's `text` that can't be brought back, as a
 * refusal names it, if the part holds one.
 */
function hiddenIn(text: string): string | undefined {
	for (const piece of stripShellData(text).split(/&&|\|\||[;|&\n(){}`]/)) {
		const found = detectDestructiveCommand(piece);
		if (found?.severity === "irrecoverable") return fromItsGit(piece.trim());
	}
	return undefined;
}

/** What is wrong with a command inside a part that is not the line's own steps. */
const ENCLOSED = {
	why: "is inside a substitution, a group or a loop",
	way: AS_A_STEP,
};

/** The longest a command is said in a refusal. */
const SAID_AT_MOST = 80;

/** `text` cut to what a refusal says of a command. */
const atMost = (text: string) =>
	text.length > SAID_AT_MOST ? `${text.slice(0, SAID_AT_MOST)}...` : text;

/**
 * A command's words from its `git` to whatever ends it, for a refusal
 * to name: one read inside a substitution or a loop has that part's
 * own words about it.
 */
function fromItsGit(text: string): string {
	return /\bgit\b[^;&|()`\n]*/.exec(text)?.[0].trim() ?? text;
}

/**
 * Whether a command that is not a plain step may have moved the line
 * to a folder nothing here reads: one that touches a group or a block
 * of control flow, which run in the line's own shell, or a move with
 * a substitution among its words. One wholly inside a substitution or
 * a subshell moves a shell of its own, and leaves the line where it
 * was.
 */
function leavesFolderUnknown(
	one: SimpleCommand,
	first: Word,
	inside: readonly Nested[],
): boolean {
	if (inside.length === 0) return false;
	if (inside.some(({ shell }) => shell === "same")) return true;
	const apart = inside.some(
		({ start, end }) => start <= one.span.start && one.span.end <= end,
	);
	return !apart && MOVES.has(first.text);
}

/** What is wrong with what joins a command to the one before it, if anything. */
function misjoined(
	joins: readonly Connector[],
): Pick<Misplaced, "why" | "way"> | undefined {
	const odd = joins.find(({ op }) => !PLAIN_JOINS.has(op));
	if (odd === undefined) return undefined;
	return { why: `comes after \`${odd.op}\``, way: AS_A_STEP };
}

/**
 * What is wrong with how a command whose words run from `first` to
 * `last` is written, if anything. The step goes before a plain `git`
 * with nothing set for it alone and no heredoc, its redirects all
 * after its last word, which the step is not given, so what it says
 * is never sent where the command's own output goes.
 */
function miswritten(
	one: SimpleCommand,
	first: Word,
	last: Word,
): Pick<Misplaced, "why" | "way"> | undefined {
	const [set] = one.assignments;
	if (set !== undefined) {
		const name = set.text.slice(0, set.text.indexOf("="));
		return {
			why: `has \`${name}\` set for it alone`,
			way: `set \`${name}\` in a step before it, with \`export\`, or leave it out`,
		};
	}
	if (first.text !== "git") {
		return {
			why: "is run by another command",
			way: "write it with `git` as its first word",
		};
	}
	if (one.heredoc !== undefined) {
		return { why: "is fed a heredoc", way: "write it with none" };
	}
	if (one.redirects.some(({ span }) => span.start < last.span.end)) {
		return {
			why: "has a redirect among its words",
			way: "put the redirect after its last word",
		};
	}
	return undefined;
}

/**
 * What is wrong with a command's words, read twice as they are, once
 * for the step and once for git, if anything.
 */
function misread(
	text: string,
	movesFiles: boolean,
): Pick<Misplaced, "why" | "way"> | undefined {
	if (READ_ANEW.test(text)) {
		return {
			why: "holds a word the shell works out anew each time it reads it, a substitution or one like `$RANDOM`",
			way: "set a variable to that word in a step before it, and name the variable",
		};
	}
	if (movesFiles && holdsPattern(text)) {
		return {
			why: "holds a pattern the shell reads",
			way: "put the pattern in quotes, so git reads it",
		};
	}
	return undefined;
}

/**
 * What joins a command of `line` to the one before it: the connectors
 * written from `from`, where that one ends, to `to`, where this starts.
 */
export function joinedBy(
	line: CommandLine,
	from: number,
	to: number,
): Connector[] {
	return line.connectors.filter(
		({ span }) => span.start >= from && span.end <= to,
	);
}

/** Whether a command is a clean, forced or not: the step moves files for either. */
function cleans(
	found: DestructiveMatch | null,
	words: readonly Word[],
): boolean {
	return found?.keeps === "untracked" || words[1]?.text === "clean";
}

/**
 * The folder the line is in after a command that moves it, or unknown.
 * Known only for a `cd` to one plain path that is a folder now, run
 * where the shell itself moves: joined on both sides by what runs one
 * command after another, since in a pipeline or the background it
 * moves a shell of its own. A path in quotes is unknown too, since a
 * word is read here with its quotes on it: a `~` inside them would
 * be read as home though the shell leaves it as written.
 */
function movedBy(
	words: readonly Word[],
	joins: readonly { readonly op: string }[],
	dir: string | undefined,
): string | undefined {
	const [program, ...args] = words;
	if (program?.text !== "cd") return undefined;
	if (!joins.every(({ op }) => PLAIN_JOINS.has(op))) return undefined;
	const to = movedTo(
		dir,
		args.map(({ text }) => text),
	);
	return to !== undefined && existsSync(to) ? to : undefined;
}

/**
 * Whether a command's words are a plain `git` and a verb that throws
 * away uncommitted work. One given an option of git's own before its
 * verb is not read: the step reads the verb in the same place.
 */
function discards(words: readonly Word[], dir: string | undefined): boolean {
	const [program, verb, ...args] = words.map(({ text }) => text);
	if (program !== "git" || verb === undefined) return false;
	return discardsWork(verb, args, dir);
}

/**
 * A command's words as the shell runs them: those before a comment,
 * which would otherwise be handed to the step and comment out the
 * command after it.
 */
function said(one: SimpleCommand): readonly Word[] {
	const comment = one.argv.findIndex(({ text }) => text.startsWith("#"));
	return comment < 0 ? one.argv : one.argv.slice(0, comment);
}
