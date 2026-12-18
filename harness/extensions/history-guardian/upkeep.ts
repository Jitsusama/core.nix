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
 * Its way on is the plain form, `git -C` with the path written out.
 *
 * Two variables are read, since a session keeps its scratch under
 * one and is told to: `$TMPDIR` and `$HOME`, opening a path, for the
 * value a command of the session starts with. Only where that value
 * is the one the shell will hand git: the line itself names the
 * variable nowhere else, and no sandbox is asked, which hands its
 * commands folders of its own.
 *
 * Not read, as with every command the history guards hold: the words
 * as quoted data (`bash -c 'git gc'`), in a script's file, or behind
 * an alias of git's. Nor the gc git starts itself after a fetch or a
 * commit, which its settings shut and no command names.
 */

import { readdirSync } from "node:fs";
import { isAbsolute, join } from "node:path";
import {
	type SimpleCommand,
	tokenize,
	type Word,
} from "../../lib/command/index.ts";
import { detectStoreUpkeep } from "../../lib/core/internal/guardian/history-gate.ts";
import { type SessionRef, sessionEnv } from "../../lib/core/session/index.ts";
import { gitFolderAbove } from "../../lib/core/work/git-folder-above.ts";
import type { KeptRefusal } from "../../lib/guardian/apply.ts";
import { askedSandbox } from "../../lib/internal/fence/fence-stage.ts";
import { errnoOf } from "../../lib/internal/files/errno.ts";
import { SANDBOX_NAMES } from "../../lib/internal/sandbox/sandbox.ts";
import { offeredShellEnvironment } from "../../lib/internal/shell/environment.ts";
import { movedTo } from "../../lib/mesh/rewrite.ts";
import { stripHeredocBodies, stripShellData } from "../../lib/shell/index.ts";
import { joinedBy } from "./aside.ts";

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

/** The variables read where one opens a path: where a session's scratch and home lie. */
const READ_FOR_A_FOLDER = ["TMPDIR", "HOME"] as const;

/** A variable opening a word, plain or in braces, with a path after it or nothing. */
const OPENS_WITH_A_VARIABLE = /^\$(?:(\w+)|\{(\w+)\})(?=\/|$)/;

/** What the shell would split or work out in a value handed on unquoted. */
const SPLIT_BY_THE_SHELL = /[\s*?[\]{}~$`\\'"]/;

/** The variables a line's paths may open with, each with its folder. */
type Folders = ReadonlyMap<string, string>;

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
 * What a command of the session starts with: the session's own
 * environment with what the extensions offer its shell laid over it,
 * as the shell lays it. Nothing where no session is to be read.
 */
export function startsWith(session?: SessionRef): NodeJS.ProcessEnv {
	try {
		return {
			...sessionEnv(session).snapshot(),
			...offeredShellEnvironment(),
		};
	} catch {
		return {};
	}
}

/**
 * The upkeep on `command` that would act on a shared store when the
 * line runs in `cwd`, started with `env`, or null where it holds none
 * or each would run in a clone that keeps no linked trees.
 */
export function storeUpkeep(
	command: string,
	cwd: string | undefined,
	env: NodeJS.ProcessEnv = {},
): StoreUpkeep | null {
	const skeleton = stripShellData(stripHeredocBodies(command));
	const named = upkeepNamed(skeleton);
	if (named.length === 0) return null;
	const read = NAMES_ITS_STORE.test(skeleton)
		? []
		: placed(command, cwd, foldersRead(command, env));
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
function placed(
	command: string,
	cwd: string | undefined,
	folders: Folders,
): Placed[] {
	const line = tokenize(command);
	if (!line.supported) return [];
	const found: Placed[] = [];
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
		const words = detectStoreUpkeep(stripShellData(text));
		if (words === null) continue;
		found.push({
			words,
			places: isPlainGit(one, first)
				? pointedBy(rest, run, folders)
				: [undefined],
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
function goneTo(dir: Place, words: readonly Word[], folders: Folders): Place {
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
function foldersRead(command: string, env: NodeJS.ProcessEnv): Folders {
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
	const plain = (to: string) =>
		(words[0] ?? "git gc").replace(/^git /, `git -C ${to} `);
	const where = unread
		? "where this would run can't be read from the line, so it is held as one"
		: "the repository this would run in keeps linked trees or is one";
	const named = unread
		? `write its folder out to git on a step of its own, with no variable or substitution in the path (\`${plain("/its/folder")}\`), and it runs`
		: `name the folder to git on a step of its own (\`${plain("PATH")}\`) and it runs`;
	const way = `It waits on nobody's yes, the person's included. For a clone that keeps no linked trees, ${named}. Otherwise carry on without it: upkeep the machine's own does not meet goes to the network as a need about git upkeep (mesh_send to: need).`;
	return {
		title: "Upkeep of a Shared Store",
		reason: `History guard: nothing on this line ran, for its ${said}. The machine does the upkeep of a git store that several trees share, and ${where}: there it can drop objects another tree or a clone still reads, and nothing brings them back.`,
		gives: way,
		blocked: way,
	};
}
