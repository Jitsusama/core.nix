/**
 * The clones programs keep in the home folder's own state and data
 * folders, found by a walk each time a fence is laid, so the agent
 * fence (`fence.ts`) can keep what in each makes git run code
 * read-only, as it does in a clone the home folder holds itself. A
 * unit of the person's runs git in such a clone later, outside every
 * fence, and git obeys the settings and hooks it finds there: a fenced
 * command that could write them had its program run as the person at
 * that unit's next run.
 *
 * A walk rather than a list of names, since which programs keep a clone
 * there differs by machine and by day, and a name of one person's own
 * is none this package may hold. It lists each folder down to the
 * second level and asks three things of each folder in them: on a
 * laptop holding 2,281 folders there in 832, ten of them clones, among
 * 49,000 entries. A level deeper found no more clones there for 42,575
 * more folders. Read whole, that is tens of milliseconds, so a process
 * keeps what it read of each folder and reads it again only once the
 * folder's own mark moves (`Disk.changed`), which an entry made,
 * removed or renamed in it moves: one question of each folder then, a
 * few milliseconds. A process that lays one fence, as `pi-fence` does,
 * reads it whole.
 *
 * One more is kept by its name, where no walk goes (`NAMED_CLONES`):
 * Nix's store of the flake sources it fetched, a bare repository in the
 * home folder's cache that Nix writes a pack into at each fetch. The
 * job that folds a machine's repositories each night runs git only
 * where a fenced command can't write a clone's settings, so it could
 * not fold this one, which held 1,050 packs on a laptop. Its packs,
 * objects and refs stay writable, since a fenced nix command fetches
 * into it as any other does.
 *
 * Not closed by the walk. A clone a fourth level down or deeper, one
 * reached through a hidden folder or a link, and one whose `.git` is a
 * file are not found. A clone made after a command's fence is laid is
 * not kept from that command, only from the next one; and where a
 * program has yet to make its clone, a command can make one there
 * first, with settings of its own. A name of the four not yet in a
 * clone (its `hooks`, most likely) can be made by a command, since
 * nothing can be bound where nothing is. And a command can still write
 * a `commondir` file in the git folder, which sends git to another
 * folder's settings and hooks: no bind closes a name not yet there
 * while a commit must make files beside it, so a unit closes that
 * itself, by naming its clone's git folder in `GIT_COMMON_DIR`. A
 * clone's `worktrees` is left writable too, unlike one in the home
 * folder itself: the net that follows main cuts trees from its clone
 * there (core's `tools/merge-net/src/world.rs`), which a fence it ran
 * in would then refuse, and what `worktrees` holds a `commondir`
 * reaches already.
 */

import { join } from "node:path";
import { gitFolderAt } from "../sandbox/git-under.ts";
import { DISK, type Disk } from "./fence-disk.ts";
import { readOnlyPaths } from "./fence-home.ts";

/**
 * The home folder's entries programs keep clones in: its state and its
 * data, by their names in the home folder alone, wherever
 * `XDG_STATE_HOME` and `XDG_DATA_HOME` point.
 */
const CLONE_HOMES = [".local/state", ".local/share"] as const;

/** How many levels below each of `CLONE_HOMES` a clone is looked for. */
export const CLONE_DEPTH = 3;

/**
 * The clones kept by name, each by where it lies in the home folder:
 * Nix's store of fetched flake sources, in the cache no walk goes into.
 */
const NAMED_CLONES = [".cache/nix/tarball-cache-v2"] as const;

/** Every place in the home folder a kept clone lies in or at. */
export const CLONE_PLACES = [...CLONE_HOMES, ...NAMED_CLONES] as const;

/** What a walk read of one folder, each part once it was asked for. */
interface Read {
	/** The folder's mark as the read began, or nothing on a disk with none. */
	readonly mark: string | undefined;
	/** Its clone's git folder, or that it is none, and whether a walk goes on into it. */
	clone?: { readonly git: string | undefined; readonly plain: boolean };
	/** The folders in it, never a link to one. */
	folders?: readonly string[];
}

/**
 * What this process last read of each folder a walk passed, by home
 * folder: kept only for a folder whose mark was settled as the read
 * began, and taken only while the mark is the same.
 */
const READS = new Map<string, Map<string, Read>>();

/**
 * The read of `path` to fill: the one kept where its mark hasn't moved,
 * else a fresh one. The mark is taken before anything is read, so a
 * change that lands during a read moves the mark a kept read is held
 * to, and the next walk reads again.
 */
function readOf(
	path: string,
	disk: Disk,
	kept: Map<string, Read> | undefined,
	next: Map<string, Read>,
): Read {
	const changed = disk.changed?.(path);
	const known = kept?.get(path);
	const read =
		changed?.settled && known?.mark === changed.mark
			? known
			: { mark: changed?.mark };
	if (changed?.settled) next.set(path, read);
	return read;
}

/** Whether `path` is a clone, working or bare, or a plain folder a walk goes on into. */
function cloneAt(
	path: string,
	disk: Disk,
	read: Read,
): Required<Read>["clone"] {
	if (read.clone) return read.clone;
	const dotGit = disk.kind(join(path, ".git"));
	// A `.git` that is a file is a tree whose git folder lies elsewhere:
	// no clone here, and nothing below it is another's.
	const tree = dotGit !== undefined && dotGit !== "folder";
	const git = tree ? undefined : gitFolderAt(path, disk);
	read.clone = { git, plain: !tree && git === undefined };
	return read.clone;
}

/** The folders in `folder`, never a link to one. */
function foldersIn(folder: string, disk: Disk, read: Read): readonly string[] {
	read.folders ??=
		disk.folders?.(folder) ??
		disk
			.entries(folder)
			.filter((entry) => disk.kind(join(folder, entry)) === "folder");
	return read.folders;
}

/**
 * The git folder of the clone at `named` in `home`, where each folder
 * down to it is a folder itself and never a link.
 */
function namedClone(
	home: string,
	named: string,
	disk: Disk,
): string | undefined {
	let path = home;
	for (const part of named.split("/")) {
		path = join(path, part);
		if (disk.kind(path) !== "folder") return undefined;
	}
	return gitFolderAt(path, disk);
}

/**
 * The git folders of the clones, working and bare, up to `CLONE_DEPTH`
 * levels below each of `CLONE_HOMES` in the home folder `home`, and of
 * each of `NAMED_CLONES` that is a repository there. The
 * walk stops at a repository, goes only into plain folders, never a
 * hidden one or a link, and passes by what the fence keeps read-only
 * whole already (`READ_ONLY`). A home whose state or data folder is a
 * link has none found there.
 */
export function homeClones(home: string, disk: Disk = DISK): string[] {
	const passed = new Set(readOnlyPaths(home));
	const kept = READS.get(home);
	const next = new Map<string, Read>();
	const found: string[] = [];
	const walk = (folder: string, depth: number, within: Read) => {
		for (const entry of foldersIn(folder, disk, within)) {
			const path = join(folder, entry);
			if (passed.has(path)) continue;
			const read = readOf(path, disk, kept, next);
			const { git, plain } = cloneAt(path, disk, read);
			if (git) found.push(git);
			else if (plain && depth > 1 && !entry.startsWith(".")) {
				walk(path, depth - 1, read);
			}
		}
	};
	for (const top of CLONE_HOMES) {
		const path = join(home, top);
		if (disk.kind(path) === "folder") {
			walk(path, CLONE_DEPTH, readOf(path, disk, kept, next));
		}
	}
	for (const named of NAMED_CLONES) {
		const git = namedClone(home, named, disk);
		if (git) found.push(git);
	}
	// Only what this walk passed is kept, so a folder gone leaves nothing.
	READS.set(home, next);
	return found.sort();
}
