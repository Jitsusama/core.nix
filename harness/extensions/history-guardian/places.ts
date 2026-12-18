/**
 * The folder each command on a line would run in.
 *
 * Whether git's upkeep or a shallow fetch does harm turns on the
 * repository it acts on, and that turns on the folder the command
 * would run in: the session's, then wherever a `cd` on the line
 * moves to, then what `git -C` names. That is read from the line
 * alone, with no git started.
 *
 * A line may leave the folder unsaid: named by a variable, moved to
 * by a `cd` that may not have run, inside a group or a loop, behind
 * another program, or with the git folder named some other way. Such
 * a command's place is not known, and what reads it here holds the
 * command as one that does the harm, since letting it by on a guess
 * is the loss a guard is there for.
 *
 * Two variables are read, since a session keeps its scratch under
 * one and is told to: `$TMPDIR` and `$HOME`, opening a path, for the
 * value a command of the session starts with. Only where that value
 * is the one the shell will hand git: the line itself names the
 * variable nowhere else, and no sandbox is asked, which hands its
 * commands folders of its own.
 */

import { isAbsolute } from "node:path";
import {
	type SimpleCommand,
	tokenize,
	type Word,
} from "../../lib/command/index.ts";
import { askedSandbox } from "../../lib/internal/fence/fence-stage.ts";
import { SANDBOX_NAMES } from "../../lib/internal/sandbox/sandbox.ts";
import { movedTo } from "../../lib/mesh/rewrite.ts";
import { joinedBy } from "./aside.ts";

/**
 * The git folder named some other way than by the folder git runs in.
 * Anywhere on the line, since one exported holds for what follows.
 */
export const NAMES_ITS_STORE =
	/\bGIT_(?:DIR|COMMON_DIR|OBJECT_DIRECTORY)\b|--git-dir\b/;

/** What moves the shell to another folder for the commands after it. */
const MOVES = new Set(["cd", "pushd", "popd"]);

/**
 * What joins a command to the one before it so that it runs only
 * where that one ended well, a pipe's two sides counted as one.
 */
const RUNS_ON = new Set(["&&", "|", "|&"]);

/** What puts a command in a shell of its own, which a move never leaves. */
const OWN_SHELL = new Set(["|", "|&", "&"]);

/** An option of git's own that takes the next word as its value. */
const TAKES_A_WORD = new Set([
	"-c",
	"--namespace",
	"--super-prefix",
	"--config-env",
	"--attr-source",
	"--work-tree",
]);

/** The variables read where one opens a path: where a session's scratch and home lie. */
const READ_FOR_A_FOLDER = ["TMPDIR", "HOME"] as const;

/** A variable opening a word, plain or in braces, with a path after it or nothing. */
const OPENS_WITH_A_VARIABLE = /^\$(?:(\w+)|\{(\w+)\})(?=\/|$)/;

/** What the shell would split or work out in a value handed on unquoted. */
const SPLIT_BY_THE_SHELL = /[\s*?[\]{}~$`\\'"]/;

/** The variables a line's paths may open with, each with its folder. */
export type Folders = ReadonlyMap<string, string>;

/** A folder a command may run in, or undefined where the line doesn't say. */
export type Place = string | undefined;

/** One command on a line that moves the shell nowhere. */
export interface Stood {
	/** The command as the line's words give it. */
	readonly one: SimpleCommand;
	/** Its own text, from its first word to its last. */
	readonly text: string;
	/** Each folder the shell may be in as it starts. */
	readonly run: readonly Place[];
}

/**
 * Each command on the line that is no move, with the folders the
 * shell may be in as it starts, or nothing where the line is in a
 * shape that can't be read command by command.
 *
 * The folders are kept as a set. A `cd` moves every one of them, and
 * holds for the commands joined after it by `&&`, which run only
 * where it moved. Past that run the line may be anywhere it has been,
 * since a `cd` that failed left it where it was and what follows a
 * `;` runs all the same.
 */
export function stoodOn(
	command: string,
	cwd: string | undefined,
	folders: Folders,
): Stood[] | undefined {
	const line = tokenize(command);
	if (!line.supported) return undefined;
	const found: Stood[] = [];
	let run: readonly Place[] = [cwd];
	const been = new Set(run);
	let before = 0;
	for (const one of line.commands) {
		const joins = joinedBy(line, before, one.span.start);
		before = one.span.end;
		if (joins.some(({ op }) => !RUNS_ON.has(op))) run = [...been];
		const [first, ...rest] = one.argv;
		const last = one.argv.at(-1);
		if (first === undefined || last === undefined) continue;
		if (MOVES.has(first.text)) {
			const moved = run.map((dir) =>
				first.text === "cd" ? goneTo(dir, rest, folders) : undefined,
			);
			const after = line.connectors.find(
				({ span }) => span.start >= one.span.end,
			);
			const own = [...joins, ...(after ? [after] : [])].some(({ op }) =>
				OWN_SHELL.has(op),
			);
			run = own ? [...run, ...moved] : moved;
			for (const place of moved) been.add(place);
			continue;
		}
		const text = line.source.slice(first.span.start, last.span.end);
		found.push({ one, text, run });
	}
	return found;
}

/**
 * Each folder git may act from for a command that stood in `run`:
 * where its own `-C` options send it, or not known where the command
 * is not git itself, started in the line's own folder. One behind
 * another program, or with a variable of git's set for it alone, may
 * be started anywhere.
 */
export function gitRunsIn(
	{ one, run }: Stood,
	folders: Folders,
): readonly Place[] {
	const [first, ...rest] = one.argv;
	const plain =
		first !== undefined &&
		/^(?:\S*\/)?git$/.test(first.text) &&
		!one.assignments.some(({ text }) => text.startsWith("GIT_"));
	return plain ? pointedBy(rest, run, folders) : [undefined];
}

/**
 * Where git's own `-C` options send it from each of `run`: the words
 * between `git` and its verb, each `-C` moving on from the last.
 */
function pointedBy(
	args: readonly Word[],
	run: readonly Place[],
	folders: Folders,
): Place[] {
	let places = [...run];
	for (let at = 0; at < args.length; at += 1) {
		const option = args[at]?.text ?? "";
		if (!option.startsWith("-")) break;
		if (TAKES_A_WORD.has(option)) at += 1;
		if (option !== "-C") continue;
		at += 1;
		const to = args.slice(at, at + 1);
		places = places.map((dir) => goneTo(dir, to, folders));
	}
	return places;
}

/**
 * The folder a `cd` or a `-C` with these words moves to from `dir`,
 * or undefined where the shell works it out or `dir` is not known
 * and the path leans on it.
 */
export function goneTo(
	dir: Place,
	words: readonly Word[],
	folders: Folders,
): Place {
	const paths = words.map((word) => asWritten(word, folders));
	return paths.every((path) => path !== undefined)
		? movedTo(dir, paths)
		: undefined;
}

/**
 * A word as the shell hands it on where that is what is written, its
 * quotes taken off, or undefined where the shell works it out. A
 * tilde in quotes is left as it is by the shell and read as home
 * once they are off, so that word is not read. A variable of
 * `folders` opening the word is written out as its folder, bare or
 * in double quotes; what follows it is read as the rest is.
 */
function asWritten(word: Word, folders: Folders): string | undefined {
	if (word.quoting === "none") return opened(word.text, folders);
	if (word.quoting === "mixed") return undefined;
	const inner = word.text.slice(1, -1);
	if (inner.startsWith("~")) return undefined;
	if (word.quoting === "single") return inner;
	const path = opened(inner, folders);
	const rest =
		path === inner ? inner : inner.replace(OPENS_WITH_A_VARIABLE, "");
	return /[$`\\]/.test(rest) ? undefined : path;
}

/** `text` with a variable of `folders` that opens it written out as its folder. */
function opened(text: string, folders: Folders): string {
	const [whole, plain, braced] = OPENS_WITH_A_VARIABLE.exec(text) ?? [];
	const folder = folders.get(plain ?? braced ?? "");
	return whole === undefined || folder === undefined
		? text
		: `${folder}${text.slice(whole.length)}`;
}

/**
 * The variables a path on `command` may open with, each with the
 * folder the shell will write it out as. None in a sandbox, whose
 * commands are handed a temporary folder of its own and only the
 * variables it keeps. Not one the line names anywhere but to read it,
 * since a line that sets, exports or unsets it hands git another. Not
 * one whose value the shell would split or work out, or that is no
 * whole path.
 */
export function foldersRead(command: string, env: NodeJS.ProcessEnv): Folders {
	const folders = new Map<string, string>();
	if (askedSandbox(env, SANDBOX_NAMES).name !== undefined) return folders;
	for (const name of READ_FOR_A_FOLDER) {
		const folder = env[name];
		if (!folder || !isAbsolute(folder) || SPLIT_BY_THE_SHELL.test(folder))
			continue;
		if (new RegExp(`(?<!\\$|\\$\\{)\\b${name}\\b`).test(command)) continue;
		folders.set(name, folder);
	}
	return folders;
}
