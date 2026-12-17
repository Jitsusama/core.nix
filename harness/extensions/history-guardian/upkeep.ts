/**
 * Git upkeep in a store several trees share.
 *
 * A repository's linked trees all read one store of objects, and a
 * clone made to lean on that store reads from it objects no ref of
 * the store's own names. The machine's upkeep of such a store never
 * drops one. A `git gc`, `prune` or `repack` a session types acts on
 * the store itself, from whichever tree it is typed in, and can drop
 * what another tree or such a clone still reads. No copy can be kept
 * of that and nobody's yes makes it safe, so the history guard
 * refuses it there every time. In a clone that keeps no linked trees
 * the same words run as written.
 *
 * Which of the two a command meets turns on the folder it would run
 * in: the session's, then wherever a `cd` on the line moves to, then
 * what `git -C` names. That is read from the line and from the files
 * alone, with no git started. A folder is a shared store's where the
 * git folder above it holds a record under `worktrees/`, which is so
 * of the repository that keeps linked trees and of each of them.
 *
 * A line may leave the folder unsaid: named by a variable, moved to
 * by a `cd` that may not have run, inside a group or a loop, behind
 * another program, or with the git folder named some other way. Such
 * a command is held as one in a shared store, in any repository,
 * since letting it by on a guess is the loss the guard is there for.
 * Its way on is the plain form, `git -C PATH gc`, which is read.
 *
 * Not read, as with every command the history guards hold: the words
 * as quoted data (`bash -c 'git gc'`), in a script's file, or behind
 * an alias of git's. Nor the gc git starts itself after a fetch or a
 * commit, which its settings shut and no command names.
 */

import { readdirSync } from "node:fs";
import { join } from "node:path";
import {
	type SimpleCommand,
	tokenize,
	type Word,
} from "../../lib/command/index.ts";
import { detectStoreUpkeep } from "../../lib/core/internal/guardian/history-gate.ts";
import { gitFolderAbove } from "../../lib/core/work/git-folder-above.ts";
import type { KeptRefusal } from "../../lib/guardian/apply.ts";
import { errnoOf } from "../../lib/internal/files/errno.ts";
import { movedTo } from "../../lib/mesh/rewrite.ts";
import { stripHeredocBodies, stripShellData } from "../../lib/shell/index.ts";

/** Upkeep on a line that would act on a store several trees share. */
export interface StoreUpkeep {
	/** Each command refused, once, by the words git knows it by. */
	readonly words: readonly string[];
	/** Whether the folder one of them would run in is not said by the line. */
	readonly unread: boolean;
}

/** What ends one command in a line's skeleton, a lone `&` included. */
const COMMAND_END = /[;&|\n]/;

/**
 * The git folder named some other way than by the folder git runs in.
 * Anywhere on the line, since one exported holds for what follows.
 */
const NAMES_ITS_STORE =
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

/** Said as a list: one, two joined by and, more with commas before it. */
const SAID_TOGETHER = new Intl.ListFormat("en-GB", { type: "conjunction" });

/** A folder a command may run in, or undefined where the line doesn't say. */
type Place = string | undefined;

/** One upkeep command on a line, and each folder it may run in. */
interface Placed {
	readonly words: string;
	readonly places: readonly Place[];
}

/**
 * The upkeep words a line's skeleton names, each once, in the order
 * they come. The skeleton is the line with its quoted data and
 * heredoc bodies taken out, so words a message holds are not found.
 */
export function upkeepNamed(skeleton: string): string[] {
	const named = skeleton
		.split(COMMAND_END)
		.map(detectStoreUpkeep)
		.filter((words) => words !== null);
	return [...new Set(named)];
}

/**
 * The upkeep on `command` that would act on a shared store when the
 * line runs in `cwd`, or null where it holds none or each would run
 * in a clone that keeps no linked trees.
 */
export function storeUpkeep(
	command: string,
	cwd: string | undefined,
): StoreUpkeep | null {
	const skeleton = stripShellData(stripHeredocBodies(command));
	const named = upkeepNamed(skeleton);
	if (named.length === 0) return null;
	const read = NAMES_ITS_STORE.test(skeleton) ? [] : placed(command, cwd);
	// A word the skeleton names and no command read holds is written
	// where the folder can't be followed, so every one is held.
	if (!named.every((words) => read.some((one) => one.words === words))) {
		return { words: named, unread: true };
	}
	const held = read.filter(({ places }) =>
		places.some((place) => place === undefined || sharesStore(place)),
	);
	if (held.length === 0) return null;
	return {
		words: [...new Set(held.map(({ words }) => words))],
		unread: held.some(({ places }) => places.includes(undefined)),
	};
}

/**
 * Each upkeep command on the line with the folders it may run in, or
 * none where the line is in a shape that can't be read command by
 * command.
 *
 * The folders are kept as a set. A `cd` moves every one of them, and
 * holds for the commands joined after it by `&&`, which run only
 * where it moved. Past that run the line may be anywhere it has been,
 * since a `cd` that failed left it where it was and what follows a
 * `;` runs all the same.
 */
function placed(command: string, cwd: string | undefined): Placed[] {
	const line = tokenize(command);
	if (!line.supported) return [];
	const found: Placed[] = [];
	let run: readonly Place[] = [cwd];
	const been = new Set(run);
	let before = 0;
	for (const one of line.commands) {
		const joins = line.connectors.filter(
			({ span }) => span.start >= before && span.end <= one.span.start,
		);
		before = one.span.end;
		if (joins.some(({ op }) => !RUNS_ON.has(op))) run = [...been];
		const [first, ...rest] = one.argv;
		const last = one.argv.at(-1);
		if (first === undefined || last === undefined) continue;
		if (MOVES.has(first.text)) {
			const moved = run.map((dir) =>
				first.text === "cd" ? goneTo(dir, rest) : undefined,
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
		const words = detectStoreUpkeep(stripShellData(text));
		if (words === null) continue;
		found.push({
			words,
			places: isPlainGit(one, first) ? pointedBy(rest, run) : [undefined],
		});
	}
	return found;
}

/**
 * Whether a command is git itself, started in the line's own folder:
 * first of its words, with no variable of git's set for it alone. One
 * behind another program may be started anywhere.
 */
function isPlainGit(one: SimpleCommand, first: Word): boolean {
	if (!/^(?:\S*\/)?git$/.test(first.text)) return false;
	return !one.assignments.some(({ text }) => text.startsWith("GIT_"));
}

/**
 * Where git's own `-C` options send it from each of `run`: the words
 * between `git` and its verb, each `-C` moving on from the last.
 */
function pointedBy(args: readonly Word[], run: readonly Place[]): Place[] {
	let places = [...run];
	for (let at = 0; at < args.length; at += 1) {
		const option = args[at]?.text ?? "";
		if (!option.startsWith("-")) break;
		if (TAKES_A_WORD.has(option)) at += 1;
		if (option !== "-C") continue;
		at += 1;
		const to = args.slice(at, at + 1);
		places = places.map((dir) => goneTo(dir, to));
	}
	return places;
}

/**
 * The folder a `cd` or a `-C` with these words moves to from `dir`,
 * or undefined where the shell works it out or `dir` is not known
 * and the path leans on it.
 */
function goneTo(dir: Place, words: readonly Word[]): Place {
	const paths = words.map(asWritten);
	return paths.every((path) => path !== undefined)
		? movedTo(dir, paths)
		: undefined;
}

/**
 * A word as the shell hands it on where that is what is written, its
 * quotes taken off, or undefined where the shell works it out. A
 * tilde in quotes is left as it is by the shell and read as home
 * once they are off, so that word is not read.
 */
function asWritten(word: Word): string | undefined {
	if (word.quoting === "none") return word.text;
	if (word.quoting === "mixed") return undefined;
	const inner = word.text.slice(1, -1);
	if (inner.startsWith("~")) return undefined;
	return word.quoting === "double" && /[$`\\]/.test(inner) ? undefined : inner;
}

/**
 * Whether the repository `dir` lies in keeps linked trees or is one:
 * the git folder its trees share holds a record under `worktrees/`.
 * A folder in no repository shares nothing, and git refuses there
 * itself. A record folder that can't be read is taken to hold one.
 */
function sharesStore(dir: string): boolean {
	const store = gitFolderAbove(dir);
	if (store === undefined) return false;
	try {
		return readdirSync(join(store, "worktrees")).length > 0;
	} catch (error) {
		const code = errnoOf(error);
		return code !== "ENOENT" && code !== "ENOTDIR";
	}
}

/**
 * The refusal of a line for the upkeep it holds: the machine first,
 * then the cause, ending on a way a session can take. It ends the
 * same whatever the guard's mode, since no switch of it is the way.
 */
export function upkeepRefused({ words, unread }: StoreUpkeep): KeptRefusal {
	const said = SAID_TOGETHER.format(words.map((one) => `\`${one}\``));
	const plain = (words[0] ?? "git gc").replace(/^git /, "git -C PATH ");
	const where = unread
		? "where this would run can't be read from the line, so it is held as one"
		: "the repository this would run in keeps linked trees or is one";
	const way = `It waits on nobody's yes, the person's included. For a clone that keeps no linked trees, name the folder to git on a step of its own (\`${plain}\`) and it runs. Otherwise carry on without it: upkeep the machine's own does not meet goes to the network as a need about git upkeep (mesh_send to: need).`;
	return {
		title: "Upkeep of a Shared Store",
		reason: `History guard: nothing on this line ran, for its ${said}. The machine does the upkeep of a git store that several trees share, and ${where}: there it can drop objects another tree or a clone still reads, and nothing brings them back.`,
		gives: way,
		blocked: way,
	};
}
