/**
 * Which code this session is running, said plainly.
 *
 * A reload is only useful when everybody knows what it loaded. The
 * agent once fired a gate before its owner had reloaded, and assumed a
 * new session when he had; a month of merged fixes reached almost no
 * session because nothing said the running code was old. So every
 * reload ends by saying where the code came from, at which commit, and
 * whether that is the install pi's settings name.
 */

import { execFile } from "node:child_process";
import { existsSync, realpathSync } from "node:fs";
import { homedir } from "node:os";
import { basename, dirname, join, relative, sep } from "node:path";
import { readPlain } from "../../core/work/plain-file.ts";
import { COMMIT, headFromFiles, repositoryOf } from "./head.ts";

/**
 * The custom message a reload nobody asked the agent for is said in,
 * which the spend ledger reads as a reload between two turns.
 */
export const LOADED_MESSAGE = "harness-loaded";

/** How long one git call may take before it is given up on. */
const GIT_TIMEOUT_MS = 2_000;

/** How many characters of a commit to show. */
const SHORT_SHA = 12;

/** What runs, and against what the settings name. */
export interface Loaded {
	/** The package root this code was loaded from. */
	readonly root: string;
	/** Its HEAD, when it is a checkout. */
	readonly head?: string;
	/** How many files differ from HEAD, when it is a checkout. */
	readonly uncommitted?: number;
	/**
	 * The commit its build says it was made from, when it is no checkout
	 * and its build says one ({@link builtFrom}).
	 */
	readonly built?: string;
	/** Where the settings' entry for this package is installed, if they name one. */
	readonly install?: string;
}

/**
 * The folders an installed version sits in: `versions/`, and `releases/`,
 * where core.nix's pi-packages kept them until that word was left to
 * giving a tree back. A session started before the move runs from the
 * second until it reloads.
 */
const VERSION_FOLDERS: ReadonlySet<string> = new Set(["versions", "releases"]);

/**
 * The install a version folder belongs to: a package installed whole
 * into `<install>/versions/<commit>` and named by a `current` link
 * beside them (core.nix's pi-packages), or nothing for any other folder.
 */
export function installOfVersion(root: string): string | undefined {
	const parent = dirname(root);
	return VERSION_FOLDERS.has(basename(parent)) ? dirname(parent) : undefined;
}

/** What an install's builder adds to a commit to name a rebuild of it. */
const REBUILT = "+";

/**
 * The commit a version's folder is named by, less what a rebuild adds,
 * or nothing where its name is no commit's.
 */
export function commitNamed(version: string): string | undefined {
	const named = basename(version).split(REBUILT)[0] ?? "";
	return COMMIT.test(named) ? named : undefined;
}

/**
 * The mirror an install keeps of its package's repository, for the
 * version at `root`, or nothing where `root` is no version or its
 * install keeps none. A version built as that folder's files alone
 * holds no history of its own, and the mirror is where its install's
 * is.
 */
export function mirrorOf(root: string): string | undefined {
	const install = installOfVersion(root);
	if (install === undefined) return undefined;
	const mirror = join(install, "mirror.git");
	return existsSync(join(mirror, "HEAD")) ? mirror : undefined;
}

/**
 * The file a build of the package says its commit in. A machine that
 * lays the package as a build of its own names the folder for the
 * build, not for a commit, and has the build say here the commit of
 * the repository it was made from; the node that lays such a build
 * reads the same file (mycelium's `starts_under`).
 */
const BUILT_FROM = join("share", "agentic-harness", "commit");

/** A commit as a build says it: forty letters, which is all the node takes. */
const BUILT_COMMIT = /^[0-9a-f]{40}$/;

/**
 * The commit the build at `root` says it was made from, held as the
 * node holds it: a commit of forty letters with no more than a line's
 * end after it, in a file that lies in the build itself once every
 * link on its way is followed, since what another may lay at the end
 * of a link is not the build's own word. Nothing where the build holds
 * no such file, or one that says less or more.
 *
 * Not as the node in one thing: a file that stands and says no commit
 * is passed over here like no file, and the folder's name speaks
 * ({@link runsOf}), where the node says none. A session must say some
 * version, and the node's log says why the file was refused.
 */
function builtFrom(root: string): string | undefined {
	let build: string;
	let file: string;
	try {
		build = realpathSync(root);
		file = realpathSync(join(build, BUILT_FROM));
	} catch {
		// No folder there, no such file in it, or a link on the way that
		// leads nowhere: it says no commit.
		return undefined;
	}
	if (!file.startsWith(`${build}${sep}`)) return undefined;
	const said = readPlain(file);
	if (said === undefined) return undefined;
	const commit = said.endsWith("\n") ? said.slice(0, -1) : said;
	return BUILT_COMMIT.test(commit) ? commit : undefined;
}

/**
 * The version `loaded` is, in one word: its commit where it is a
 * checkout; else the commit its build says it was made from; else the
 * commit its folder is named by, as an install names a version, less
 * what a rebuild adds, so one code has one name. Where none of those
 * says a commit it is the name of the folder it was loaded from,
 * whole: that is no commit, and none is made of a part of it.
 */
export function runsOf(
	loaded: Pick<Loaded, "root" | "head" | "built">,
): string {
	return (
		loaded.head ??
		loaded.built ??
		commitNamed(loaded.root) ??
		basename(loaded.root)
	);
}

/**
 * A path to `file` that outlives the version it sits in: the same file
 * through the install's `current` link, for a file in an installed
 * version that the link's version also holds; `file` itself otherwise.
 * Words a window keeps for days name this, since an install keeps only
 * the versions a live pi loaded, and on 19 November three windows closed
 * as a host died because their words named a version since removed.
 */
export function lastingPath(
	file: string,
	exists: (path: string) => boolean = existsSync,
): string {
	for (let root = dirname(file); root !== dirname(root); root = dirname(root)) {
		const install = installOfVersion(root);
		if (install === undefined) continue;
		const lasting = join(install, "current", relative(root, file));
		return exists(lasting) ? lasting : file;
	}
	return file;
}

/**
 * Whether the session runs something other than the install its settings
 * name. A version the install's link has since left is still the install,
 * only behind it: the session follows it, rather than being held as one
 * running a tree on purpose.
 */
export function isSwapped(loaded: Pick<Loaded, "root" | "install">): boolean {
	if (loaded.install === loaded.root) return false;
	if (loaded.install === undefined) return true;
	const install = installOfVersion(loaded.root);
	return install === undefined || install !== installOfVersion(loaded.install);
}

function git(
	root: string,
	args: readonly string[],
): Promise<string | undefined> {
	return new Promise((resolve) => {
		execFile(
			"git",
			["-C", root, ...args],
			{ timeout: GIT_TIMEOUT_MS },
			(error, stdout) => resolve(error ? undefined : stdout),
		);
	});
}

/**
 * What a root says of itself: a checkout its commit and how many files
 * differ from it, a build the commit it was made from.
 */
type Reading = Pick<Loaded, "head" | "uncommitted" | "built">;

/** Each root's reading, by its root, once per load of this code. */
const readings = new Map<string, Promise<Reading>>();

/**
 * Read what `root` is, from git, beside where the settings install it.
 *
 * A checkout is read once per load of this code, since the reading
 * says what this load runs, and what changes on disk after it runs in
 * none of it until a reload, which loads this module afresh. Every
 * conversation a host starts or wakes asks, and each git it started was
 * forked from the loop the others wait on: 459 ms of one turn in a soak
 * of twelve (13 November). HEAD is read from git's files; only the
 * count of what differs asks git, that once.
 *
 * What is no checkout is asked what its build says it was made from,
 * and a commit it says is kept for the load likewise: a build's folder
 * may go under a running session, as a store's trim takes one, and the
 * session would then be counted as another code than it said. A build
 * that says none is asked again at each ask, since a read that failed
 * as many sessions started at once would else leave the folder's name
 * for good: two looks at the disk where it holds no such file, as a
 * version of an install holds none, and no git.
 */
export async function readLoaded(
	root: string,
	install: string | undefined,
): Promise<Loaded> {
	const base = install === undefined ? { root } : { root, install };
	let reading = readings.get(root);
	if (reading === undefined) {
		const kept = repositoryOf(root);
		if (kept === undefined) {
			const built = builtFrom(root);
			if (built === undefined) return base;
			reading = Promise.resolve({ built });
		} else {
			reading = readCheckout(root, kept.within !== "");
		}
		readings.set(root, reading);
	}
	return { ...base, ...(await reading) };
}

/**
 * A checkout's reading; of a package that is one folder of a larger
 * repository, only what differs in that folder is counted.
 */
async function readCheckout(root: string, folder: boolean): Promise<Reading> {
	const [head, status] = await Promise.all([
		headFromFiles(root) ?? git(root, ["rev-parse", "HEAD"]),
		git(root, ["status", "--porcelain", ...(folder ? ["--", "."] : [])]),
	]);
	return {
		...(head?.trim() ? { head: head.trim() } : {}),
		...(status === undefined
			? {}
			: { uncommitted: status.split("\n").filter(Boolean).length }),
	};
}

/** A path with the home directory written as `~`. */
export function homely(path: string, home = homedir()): string {
	return path === home || path.startsWith(`${home}/`)
		? `~${path.slice(home.length)}`
		: path;
}

/**
 * "at <sha>, with N uncommitted changes", or as much of it as is known:
 * a checkout's commit, or the one a build says it was made from.
 */
function revision(loaded: Loaded): string {
	const at = loaded.head ?? loaded.built;
	if (at === undefined) return "";
	const changes =
		loaded.uncommitted === undefined || loaded.uncommitted === 0
			? ""
			: `, with ${loaded.uncommitted} uncommitted ${loaded.uncommitted === 1 ? "change" : "changes"}`;
	return ` at ${at.slice(0, SHORT_SHA)}${changes}`;
}

/** One sentence saying what runs, for the model and for the person. */
export function describeLoaded(name: string, loaded: Loaded): string {
	const where = homely(loaded.root);
	if (!isSwapped(loaded)) {
		return `${name} runs its install, ${where}${revision(loaded)}.`;
	}
	const install =
		loaded.install === undefined
			? "pi's settings name no install of it"
			: `the install is ${homely(loaded.install)}`;
	return `${name} runs ${where}${revision(loaded)}, not its install: ${install}.`;
}
