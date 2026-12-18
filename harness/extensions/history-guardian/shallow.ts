/**
 * A shallow fetch, and the one place it runs.
 *
 * A fetch with a depth limit writes a boundary into the repository
 * it runs in, and every tree cut from that repository then reads a
 * history that ends there. A lone checkout can become a shared one,
 * so the history guard refuses the request in any repository the
 * machine may keep.
 *
 * A session's own scratch is the exception: a small copy of one
 * commit, for a run that can't reach the remote, is made by a
 * shallow fetch and no other way keeps the commit's name. So the
 * request runs as written where the repository it would cut is the
 * session's own: it lies under the session's temporary folder, its
 * git folder lies there too, and it keeps no linked trees. A folder
 * there in no repository yet counts, as one `git init` on the line
 * is about to make. A clone always makes a repository, so it runs
 * where the folder it lands in lies under the temporary folder.
 *
 * Where each command would run is read from the line as `places.ts`
 * reads it, and the temporary folder is `$TMPDIR` as a command of
 * the session starts with it. Where either is not known the request
 * is held: behind another program, in a group or a loop, after a
 * `cd` that may not have run, with the git folder named some other
 * way, in a sandbox, or with a clone option this does not read.
 */

import { realpathSync } from "node:fs";
import { isAbsolute, relative, sep } from "node:path";
import type { Word } from "../../lib/command/index.ts";
import {
	asksShallow,
	shallowAsk,
} from "../../lib/core/internal/guardian/history-gate.ts";
import {
	gitFolderAbove,
	reallyAt,
} from "../../lib/core/work/git-folder-above.ts";
import type { KeptRefusal } from "../../lib/guardian/apply.ts";
import {
	stripHeredocBodies,
	stripShellData,
	unquote,
} from "../../lib/shell/index.ts";
import {
	type Folders,
	foldersRead,
	gitRunsIn,
	goneTo,
	NAMES_ITS_STORE,
	type Place,
	stoodOn,
} from "./places.ts";
import { sharesStore } from "./upkeep.ts";

/** A request for shallow history that is held. */
export interface ShallowHeld {
	/** Whether the session's temporary folder is known for the line. */
	readonly scratch: boolean;
}

/** Variables that name git's folders for every command a session starts. */
const NAMES_GITS_FOLDERS = ["GIT_DIR", "GIT_COMMON_DIR", "GIT_WORK_TREE"];

/** An option of a clone that takes the next word as its value. */
const CLONE_TAKES_A_WORD = new Set([
	"-o",
	"--origin",
	"-b",
	"--branch",
	"-u",
	"--upload-pack",
	"--reference",
	"--reference-if-able",
	"--depth",
	"--shallow-since",
	"--shallow-exclude",
	"--template",
	"-c",
	"--config",
	"-j",
	"--jobs",
	"--filter",
	"--server-option",
	"--bundle-uri",
	"--ref-format",
	"--revision",
]);

/** An option of a clone that takes no word after it. */
const CLONE_TAKES_NONE = new Set([
	"-l",
	"--local",
	"--no-hardlinks",
	"-s",
	"--shared",
	"--dissociate",
	"-q",
	"--quiet",
	"-v",
	"--verbose",
	"--progress",
	"-n",
	"--no-checkout",
	"--bare",
	"--mirror",
	"--sparse",
	"--single-branch",
	"--no-single-branch",
	"--tags",
	"--no-tags",
	"--recurse-submodules",
	"--recursive",
	"--shallow-submodules",
	"--no-shallow-submodules",
	"--remote-submodules",
	"--no-remote-submodules",
	"--reject-shallow",
	"--no-reject-shallow",
	"--also-filter-submodules",
	"-4",
	"--ipv4",
	"-6",
	"--ipv6",
]);

/**
 * The request for shallow history on `command` that is held when the
 * line runs in `cwd`, started with `env`, or null where it holds
 * none or each would cut only a repository of the session's own.
 */
export function shallowHeld(
	command: string,
	cwd: string | undefined,
	env: NodeJS.ProcessEnv = {},
): ShallowHeld | null {
	if (!asksShallow(command)) return null;
	const folders = foldersRead(command, env);
	const scratch = reallyThere(folders.get("TMPDIR"));
	if (scratch === undefined) return { scratch: false };
	const skeleton = stripShellData(stripHeredocBodies(command));
	const elsewhere =
		NAMES_ITS_STORE.test(skeleton) || NAMES_GITS_FOLDERS.some((n) => env[n]);
	const line = elsewhere ? undefined : stoodOn(command, cwd, folders);
	// A line read command by command holds every command the request
	// was found in, so none is passed over here.
	const own = line?.every((stood) => {
		const ask = shallowAsk(stood.one);
		if (ask === null) return true;
		const places = gitRunsIn(stood, folders);
		if (ask.verb !== "clone")
			return places.every((place) => isOwnRepository(place, scratch));
		return places.every((place) =>
			isInside(cloneLandsIn(place, ask.args, folders), scratch),
		);
	});
	return own ? null : { scratch: true };
}

/** Where a folder really is, or nothing where it is not there to be read. */
function reallyThere(folder: string | undefined): string | undefined {
	if (folder === undefined) return undefined;
	try {
		return realpathSync(folder);
	} catch {
		// A temporary folder not made holds no repository of anyone's.
		return undefined;
	}
}

/** Whether `place` is known and really lies in `scratch`, or is it. */
function isInside(place: Place, scratch: string): boolean {
	if (place === undefined) return false;
	const from = relative(scratch, reallyAt(place));
	return from !== ".." && !from.startsWith(`..${sep}`) && !isAbsolute(from);
}

/**
 * Whether git started in `place` would cut only a repository of the
 * session's own: the folder and the git folder above it both lie in
 * `scratch`, and that git folder keeps no linked trees. A folder in
 * no repository counts: git refuses there itself, or the line makes
 * one there first.
 */
function isOwnRepository(place: Place, scratch: string): boolean {
	if (place === undefined || !isInside(place, scratch)) return false;
	const store = gitFolderAbove(place);
	return (
		store === undefined || (isInside(store, scratch) && !sharesStore(place))
	);
}

/**
 * The folder a clone started in `place` makes its repository in or
 * under: the folder its words name, or `place` where they name only
 * what to clone. Not known where an option is one this does not
 * read, since its value would be taken for a folder.
 */
function cloneLandsIn(
	place: Place,
	args: readonly Word[],
	folders: Folders,
): Place {
	const named: Word[] = [];
	let options = true;
	for (let at = 0; at < args.length; at += 1) {
		const word = args[at];
		if (word === undefined) continue;
		const text = unquote(word.text);
		if (options && text.startsWith("#")) break;
		if (options && text === "--") {
			options = false;
		} else if (!options || !text.startsWith("-")) {
			named.push(word);
		} else if (CLONE_TAKES_A_WORD.has(text)) {
			at += 1;
		} else if (!readsAlone(text)) {
			return undefined;
		}
	}
	const [, into, more] = named;
	if (named.length === 0 || more !== undefined) return undefined;
	return into === undefined ? place : goneTo(place, [into], folders);
}

/** Whether a clone's option is one that is whole in its own word. */
function readsAlone(option: string): boolean {
	const at = option.indexOf("=");
	if (at < 0) return CLONE_TAKES_NONE.has(option);
	const name = option.slice(0, at);
	return (
		name === "--recurse-submodules" ||
		(name.startsWith("--") && CLONE_TAKES_A_WORD.has(name))
	);
}

/** What every refusal of a shallow request opens with. */
const CUTS_EVERY_TREE =
	"History guard: nothing on this line ran. A shallow fetch hides older commits from every worktree of the repository.";

const FULL_HISTORY =
	"Drop the shallow options and name the ref you need, for example `git fetch origin main`. To limit the output, use `git log -n 10` after fetching.";

/** The way to a small copy, said where the temporary folder is known. */
const SMALL_COPY =
	'For a small copy of one commit, fetch it into a repository of its own under the session\'s temporary folder, each git a plain step with its folder written out: `git init -q "$TMPDIR/copy" && git -C "$TMPDIR/copy" fetch --depth 1 file:///path/to/repository COMMIT`. A shallow fetch or clone runs as written there, in a repository that keeps no linked trees.';

/** What is said in its place where that folder is not known. */
const NO_SCRATCH =
	"A small copy of one commit runs only in a repository of its own under the session's temporary folder, and that folder can't be read for this line: `TMPDIR` is unset, set on the line itself, or a sandbox's own.";

/**
 * The refusal of a line for the shallow history it asks for: the
 * cause, then the way on, which ends on the road to a small copy.
 * It ends the same whatever the guard's mode.
 */
export function shallowRefused({ scratch }: ShallowHeld): KeptRefusal {
	const way = `${FULL_HISTORY} ${scratch ? SMALL_COPY : NO_SCRATCH}`;
	return {
		title: "Shallow Git History",
		reason: CUTS_EVERY_TREE,
		gives: way,
		blocked: way,
	};
}
