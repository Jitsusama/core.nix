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
 * in, read from the line as `places.ts` reads it, and from the files
 * alone, with no git started. A folder is a shared store's where the
 * git folder above it holds a record under `worktrees/`, which is so
 * of the repository that keeps linked trees and of each of them.
 *
 * A command whose folder the line leaves unsaid is held as one in a
 * shared store, in any repository, since letting it by on a guess is
 * the loss the guard is there for. Its way on is the plain form,
 * `git -C` with the path written out.
 *
 * Not read, as with every command the history guards hold: the words
 * as quoted data (`bash -c 'git gc'`), in a script's file, or behind
 * an alias of git's. Nor the gc git starts itself after a fetch or a
 * commit, which its settings shut and no command names.
 */

import { readdirSync } from "node:fs";
import { join } from "node:path";
import { detectStoreUpkeep } from "../../lib/core/internal/guardian/history-gate.ts";
import { type SessionRef, sessionEnv } from "../../lib/core/session/index.ts";
import { gitFolderAbove } from "../../lib/core/work/git-folder-above.ts";
import type { KeptRefusal } from "../../lib/guardian/apply.ts";
import { errnoOf } from "../../lib/internal/files/errno.ts";
import { offeredShellEnvironment } from "../../lib/internal/shell/environment.ts";
import { stripHeredocBodies, stripShellData } from "../../lib/shell/index.ts";
import {
	type Folders,
	foldersRead,
	gitRunsIn,
	NAMES_ITS_STORE,
	type Place,
	stoodOn,
} from "./places.ts";

/** Upkeep on a line that would act on a store several trees share. */
export interface StoreUpkeep {
	/** Each command refused, once, by the words git knows it by. */
	readonly words: readonly string[];
	/** Whether the folder one of them would run in is not said by the line. */
	readonly unread: boolean;
}

/** What ends one command in a line's skeleton, a lone `&` included. */
const COMMAND_END = /[;&|\n]/;

/** Said as a list: one, two joined by and, more with commas before it. */
const SAID_TOGETHER = new Intl.ListFormat("en-GB", { type: "conjunction" });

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
 */
function placed(
	command: string,
	cwd: string | undefined,
	folders: Folders,
): Placed[] {
	return (stoodOn(command, cwd, folders) ?? []).flatMap((stood) => {
		const words = detectStoreUpkeep(stripShellData(stood.text));
		return words === null ? [] : [{ words, places: gitRunsIn(stood, folders) }];
	});
}

/**
 * Whether the repository `dir` lies in keeps linked trees or is one:
 * the git folder its trees share holds a record under `worktrees/`.
 * A folder in no repository shares nothing, and git refuses there
 * itself. A record folder that can't be read is taken to hold one.
 */
export function sharesStore(dir: string): boolean {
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
