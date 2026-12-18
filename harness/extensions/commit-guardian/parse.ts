/**
 * Commit command parsing: re-exports shared utilities from
 * lib/core/internal/guardian/commit-shell.ts and adds the
 * commit-guardian-specific detect function and where a commit lands.
 */

import { resolve } from "node:path";
import { effectiveCwd } from "../../lib/command/cwd.ts";
import { tokenize } from "../../lib/command/tokenize.ts";
import type { SimpleCommand } from "../../lib/command/types.ts";
import { staticValue, variablesBefore } from "../../lib/command/variables.ts";
import {
	commitCwd,
	findGitCommand,
	gitSubcommandWord,
	isGitCommitCommand,
} from "../../lib/core/internal/guardian/commit-shell.ts";
import { unquote } from "../../lib/shell/index.ts";

export { extractMessage } from "../../lib/core/internal/guardian/commit-shell.ts";

/**
 * Detect whether a bash command contains a git commit. Routes
 * through the command model so a commit reached past leading git
 * global options (git -C dir commit) is still detected.
 */
export function isCommitCommand(command: string): boolean {
	return isGitCommitCommand(command);
}

/**
 * A call once for each commit it makes, in their order: the call as
 * written, then the call with each commit before the one meant turned
 * to `git status`, a word of the same length, so every reader here,
 * which reads a call's first commit, reads that one with each word
 * where it stood.
 */
export function eachCommit(command: string): string[] {
	const each: string[] = [];
	let rest = command;
	for (;;) {
		const commit = findGitCommand(tokenize(rest), "commit");
		const word = commit && gitSubcommandWord(commit);
		if (!word) return each;
		each.push(rest);
		rest = `${rest.slice(0, word.span.start)}status${rest.slice(word.span.end)}`;
	}
}

/** A commit's flag whose next word is its value: a message or its file. */
const TAKES_NEXT = /^(?:--message|--file|-[A-Za-z]*[mF])$/;

/** A commit's short flags that hold `a`, which stages every tracked change. */
const STAGES_ALL = /^-[A-Za-z]*a[A-Za-z]*$/;

/** What a word that runs a command holds: a substitution's opening, of either kind. */
const RUNS_SOMETHING = /[`(]/;

/**
 * Whether `command` can stage nothing: a `cd`, or one that only sets
 * variables to words that run nothing.
 */
function stagesNothing(command: SimpleCommand): boolean {
	if (command.argv.length > 0) return command.argv[0]?.text === "cd";
	return command.assignments.every(({ text }) => !RUNS_SOMETHING.test(text));
}

/**
 * The pathspecs whose every change a commit stages as it is made: none,
 * naming the whole tree, where it stages all, names a path of its own
 * or follows another command in its call, which may have staged
 * anything. A `cd` before it stages nothing, nor does a variable set
 * to plain words. Undefined for a commit of what is staged before the call,
 * which a reader reads from the index alone. A word it can't place
 * counts as a path, so the reading errs toward the whole tree.
 */
export function commitStages(command: string): readonly string[] | undefined {
	const line = tokenize(command);
	const commit = findGitCommand(line, "commit");
	if (!commit) return undefined;
	const before = line.commands.slice(0, line.commands.indexOf(commit));
	if (!before.every(stagesNothing)) return [];
	const argv = commit.argv.map((word) => word.text);
	for (let i = argv.indexOf("commit") + 1; i < argv.length; i++) {
		const word = argv[i] ?? "";
		if (!word.startsWith("-") || word === "--") return [];
		if (word === "--all" || STAGES_ALL.test(word)) return [];
		// Paths named in a file are paths named: which, this doesn't read.
		if (word.startsWith("--pathspec-from-file")) return [];
		if (TAKES_NEXT.test(word)) i++;
	}
	return undefined;
}

/**
 * The directory a commit runs in: the session's directory moved by
 * any `cd` before it, then by each `git -C` it carries, as git applies
 * them. A folder written with a variable the call set to plain words
 * before the commit, or with a tilde, is read as the shell fills it
 * (`lib/command/variables.ts`). Undefined when a `cd` cannot be
 * resolved, so a reader judges every tree rather than guessing one.
 * A `-C` that can't be is kept as it is written, which names no
 * folder, so a reader can say which word stopped it.
 */
export function commitDirectory(
	command: string,
	base: string = commitCwd(),
): string | undefined {
	const line = tokenize(command);
	const commit = findGitCommand(line, "commit");
	if (!commit) return undefined;
	const cwd = effectiveCwd(line, base, commit.span.start);
	if (!("dir" in cwd)) return undefined;
	let dir = cwd.dir;
	const known = variablesBefore(line, commit.span.start);
	const named = (word: string): string =>
		staticValue(word, known) ?? unquote(word);
	const argv = commit.argv.map((word) => word.text);
	for (let i = 1; i < argv.length; i++) {
		const token = argv[i] ?? "";
		if (!token.startsWith("-")) break;
		if (token === "-C" && argv[i + 1] !== undefined) {
			dir = resolve(dir, named(argv[i + 1] ?? ""));
			i++;
		} else if (token.startsWith("-C")) {
			dir = resolve(dir, named(token.slice(2)));
		} else if (token === "-c") {
			i++;
		}
	}
	return dir;
}
