/**
 * What a machine's owner keeps read-only to every fenced command, though
 * it lies where commands write: a git store shared outside the home,
 * a settings file beside its trees, and a folder whose every entry a
 * program outside the fence trusts.
 *
 * Git runs outside every fence in such a store, as the machine's own
 * units and as root, and reads its settings, its hooks and the files
 * its settings name. A command that could write one would have its
 * words run there: a credential helper, an ssh command, a hook. The
 * fence keeps the home's repositories itself (`fence.ts`), and a bare
 * one the machine's grants name; only the machine knows what else it
 * shares, so the machine says it, in a file only root can write,
 * `/etc/pi-sandbox/fence-keeps.json`, as
 * `{"gitFolders": [FOLDER, ...], "files": [FILE, ...], "folders":
 * [FOLDER, ...]}`, any list left out where it names none:
 *
 * - **`gitFolders`** names git folders, a bare repository's own folder
 *   or a clone's `.git`. Of each, what makes git run code is kept
 *   (`GIT_CODE`: `config`, `config.worktree`, `hooks`, `info`), and at
 *   the agent fence its top and what sends each of its worktrees' git
 *   elsewhere (`fence-kept-git.ts`); its objects, refs, logs and
 *   `worktrees` stay as they were.
 * - **`files`** names single files, each kept as it is.
 * - **`folders`** names folders, each kept whole: nothing in one is
 *   made, changed, moved or taken away, however deep. For a folder
 *   whose names themselves are trusted, as one of links to the programs
 *   an account runs: a link can't be named under `files`, and a file
 *   that isn't there yet binds nothing.
 *
 * A file of its own beside the machine's grants and doors, for the
 * doors' reason (`fence-machine-doors.ts`), and honoured under the same
 * check (`rootOnlyJson`): a plain file, root's and writable by root
 * alone, in a folder that is the same. A missing file keeps nothing and
 * says nothing; one another account could have written is not read, and
 * says so. A file of another shape keeps nothing. A key this harness
 * doesn't know is no other shape: it is passed over and said, and what
 * the keys it knows name is kept, since a machine that names a newer
 * key meant every older one too. An entry, though, is
 * judged alone: one the fence can't keep is left out and said, and the
 * rest stand. A grant or a door opens something, so one wrong entry
 * refuses its file whole; a keep only closes, so refusing the file for
 * one entry would open every other.
 *
 * An entry is held to the bar of a grant to read (`entryRefusal`):
 * absolute, in its plainest form, through no link, in no home and in
 * nothing the system or the fence needs whole. Nor may it lie among the
 * devices or anywhere in `/run`, where the fence lays or covers folders
 * itself (a runtime folder, a lender's folder) after its grants, and a
 * bind laid last would bring back what it emptied. A git folder must
 * be a folder and a file a plain file where they are there, and a
 * folder kept whole a folder. One that isn't on this machine's disk is taken, and
 * a git folder or a file then binds nothing. A git folder one of whose
 * code names is a link is kept in the others, and the link said:
 * bubblewrap can't bind over a link, and leaving the folder out for it
 * would open its settings to whoever laid the link.
 *
 * The agent fence binds each kept path read-only over itself, last of
 * what it binds, and pins the folders above it (`fenceArgs`). A kept
 * git folder's top is bound read-only too, with what git writes bound
 * back, so no command makes a `commondir` there, and what that costs a
 * fenced git is said in `fence-kept-git.ts`. bubblewrap
 * binds only what is there, so a store's missing code is made first,
 * empty, as this account (`madeFirst`): a command can't then make a
 * `hooks` folder of its own where the store had none. A folder kept
 * whole that isn't there is made first too, empty, where the folder
 * that holds it stands: left to a command, it would be made filled as
 * the command likes, and every later fence would keep that. The folder
 * above it is never made, being the machine's to make, so such a folder
 * binds nothing until it stands: name the folder that holds it where
 * no command may make it first. A folder that holds the folder a
 * session works in keeps that too, and its commands then write nothing
 * there. The strict
 * profile is Landlock's, which only grants, so a folder it writes that
 * holds a kept path is written only beside the way to it
 * (`../sandbox/strict-rules.ts`): a strict command makes no new entry
 * in a folder on that way, though it writes a worktree's own git
 * folder whole where the machine grants it `worktrees`, and nothing at
 * all in a folder kept whole, which it reads and runs. pi's own file
 * tools are refused what the agent fence keeps and all a kept folder
 * holds, there yet or not.
 *
 * The machine changes a kept folder in place. One swapped whole for
 * another, as by a rename over it, loses its bind in every fence laid
 * before, whose commands then meet the new folder through the pin above
 * it, written where that is. And a harness from before 18 December
 * 2026 reads a file that names a key it doesn't know as of another
 * shape, keeps nothing and says so: name `folders`, or a key newer
 * still, only once every pi on the machine is from that day or later,
 * to which a key it doesn't know costs that key alone.
 *
 * Tried on Linux only. A Mac's profile is read from the same mounts
 * (`fence-seatbelt.ts`), so a keeps file read there closes the same
 * paths to its commands, which no test here runs.
 *
 * A place that hands no keeps of its own is read the machine's, so no
 * caller laying a fence can forget them. With the file's go the stores
 * of scratches the sandbox reads as no root of its own, each a folder
 * kept whole (`../sandbox/scratches-root.ts`): on a cloud room every
 * hypha's scratch lies in the node's cache, and a command whose caller
 * named another store, or none, writes nothing there for it.
 */

import { lstatSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import {
	entryRefusal,
	GRANT_DISK,
	type GrantDisk,
	type GrantPlace,
	grantPlace,
	rootOnlyJson,
} from "../sandbox/machine-grants.ts";
import { scratchesKeptWhole } from "../sandbox/scratches-root.ts";
import type { Disk } from "./fence-disk.ts";
import { GIT_CODE } from "./fence-git-code.ts";
import {
	keptGitArgs,
	keptGitRefusesWrite,
	worktreesMadeFirst,
} from "./fence-kept-git.ts";
import { plainRuntimeDir } from "./fence-runtime-dir.ts";

/** Where a machine's owner writes what its fence keeps read-only. */
export const MACHINE_KEEPS = "/etc/pi-sandbox/fence-keeps.json";

/** What a machine keeps read-only to every fenced command. */
export interface MachineKeeps {
	/** Git folders whose code (`GIT_CODE`) is kept, the rest left as it is. */
	readonly gitFolders: readonly string[];
	/** Single files, each kept as it is. */
	readonly files: readonly string[];
	/** Folders, each kept whole: all it holds, and all it comes to hold. */
	readonly folders: readonly string[];
}

/** No keep at all: what a machine without a keeps file has. */
export const NO_KEEPS: MachineKeeps = {
	gitFolders: [],
	files: [],
	folders: [],
};

/** What reads a machine's keeps for a session's place, unless `machineKeeps`. */
type KeepsReader = (place: GrantPlace) => MachineKeeps;

/** Where a command runs, as its keeps are read: a fence's place or strict's. */
interface KeepsPlace {
	readonly home: string;
	readonly runtimeDir?: string | undefined;
	/** The keeps handed with the place, read from the machine's file where left out. */
	readonly keeps?: MachineKeeps;
}

/** The keys a keeps file may have. */
const KEYS = ["gitFolders", "files", "folders"] as const;

/** The shape of a keeps file, as its refusal says it. */
const SHAPE =
	'{"gitFolders": [FOLDER, ...], "files": [FILE, ...], "folders": [FOLDER, ...]}';

/** The folder the fence lays its own devices in. */
const DEVICES = "/dev";

/** The folder every account's runtime folder lies in. */
const RUNTIME_FOLDERS = "/run/user";

/**
 * The folder the system's running state lies in, only root's to make
 * names in. The fence covers folders there after its grants, as each
 * lender's (`fence-builders.ts`), so a keep, bound later still, would
 * lay the machine's own copy back over the cover.
 */
const RUNNING = "/run";

/** Whether `path` is `folder`, holds it or lies in it. */
function meets(path: string, folder: string): boolean {
	return (
		path === folder ||
		path.startsWith(`${folder}/`) ||
		folder.startsWith(`${path}/`)
	);
}

/** What every word about the file ends on: who can mend it, and whom to tell. */
const MENDED_BY = "Only root writes that file, so tell the person.";

/**
 * What the machine keeps for the session at `place`, read from `path`:
 * nothing unless only root could have written it, and each entry of it
 * the fence can keep.
 */
export function machineKeeps(
	place: GrantPlace,
	path: string = MACHINE_KEEPS,
	disk: GrantDisk = GRANT_DISK,
): MachineKeeps {
	const taken = rootOnlyJson(path, disk);
	// A machine with no keeps file is most machines, and says nothing.
	if (taken === undefined) return NO_KEEPS;
	const refused = (why: string): MachineKeeps => {
		disk.say(
			`this machine's ${path} keeps nothing from a command: ${why}. ${MENDED_BY}`,
		);
		return NO_KEEPS;
	};
	if ("refused" in taken) return refused(taken.refused);
	const named = keepsNamed(taken.given);
	if (named === undefined) return refused(`it isn't ${SHAPE}`);
	for (const key of named.unread) {
		disk.say(
			`this machine's ${path} names ${JSON.stringify(key)}, a key this pi's harness doesn't read, so nothing is kept under it here, though what gitFolders, files and folders name is. A harness that reads it is newer than this session's: tell the person.`,
		);
	}
	const kept = (key: (typeof KEYS)[number]) =>
		named[key].filter((entry) => {
			const why =
				placeRefusal(entry, place, disk) ?? kindRefusal(entry, key, disk);
			if (why === undefined) return true;
			disk.say(
				`this machine's ${path} names ${JSON.stringify(entry)} under ${key}, which ${why}, so no fence keeps it from a command. ${MENDED_BY}`,
			);
			return false;
		});
	const gitFolders = kept("gitFolders");
	for (const git of gitFolders) {
		for (const name of GIT_CODE) {
			if (disk.lstat(join(git, name))?.kind !== "link") continue;
			disk.say(
				`this machine's ${path} names ${JSON.stringify(git)} under gitFolders, which holds ${name} as a link, so no ordinary fence keeps ${name} there from a command, though it keeps the rest. ${MENDED_BY}`,
			);
		}
	}
	return { gitFolders, files: kept("files"), folders: kept("folders") };
}

/** A file's three lists, and the keys it has that this harness doesn't read. */
interface Named extends MachineKeeps {
	readonly unread: readonly string[];
}

/**
 * What a file names, or none where it is of another shape; a key that
 * is none of the three is no part of its shape.
 */
function keepsNamed(given: unknown): Named | undefined {
	if (typeof given !== "object" || given === null || Array.isArray(given)) {
		return undefined;
	}
	const known: readonly string[] = KEYS;
	const unread = Object.keys(given).filter((key) => !known.includes(key));
	const gitFolders = Reflect.get(given, "gitFolders") ?? [];
	const files = Reflect.get(given, "files") ?? [];
	const folders = Reflect.get(given, "folders") ?? [];
	return isList(gitFolders) && isList(files) && isList(folders)
		? { gitFolders, files, folders, unread }
		: undefined;
}

/** Whether `listed` is a list of strings. */
function isList(listed: unknown): listed is string[] {
	return (
		Array.isArray(listed) && listed.every((entry) => typeof entry === "string")
	);
}

/**
 * Why the fence can't keep `entry` where it lies, for the session at
 * `place`, or none where it can: among the devices or in a runtime
 * folder, both of which the fence lays itself, elsewhere in `/run`,
 * where it covers folders, or anywhere a grant to read is refused.
 */
function placeRefusal(
	entry: string,
	place: GrantPlace,
	disk: GrantDisk,
): string | undefined {
	if (meets(entry, DEVICES)) {
		return `is, holds or lies in ${DEVICES}, which the fence lays itself`;
	}
	const runtime = plainRuntimeDir(place.runtimeDir);
	if (
		meets(entry, RUNTIME_FOLDERS) ||
		(runtime !== undefined && meets(entry, runtime))
	) {
		return "is, holds or lies in a runtime folder, which the fence empties";
	}
	if (meets(entry, RUNNING)) {
		return `is or lies in ${RUNNING}, where the fence covers folders a keep would bring back`;
	}
	return entryRefusal(entry, "read", place, [], disk);
}

/**
 * Why `entry`, as this disk holds it, is nothing `key` names, or none
 * where it is or isn't there: a git folder or a folder kept whole that
 * is no folder, or a file that isn't a plain one.
 */
function kindRefusal(
	entry: string,
	key: (typeof KEYS)[number],
	disk: GrantDisk,
): string | undefined {
	const found = disk.lstat(entry);
	if (found === undefined) return undefined;
	if (key === "files") {
		if (found.kind === "folder") {
			return "is a folder, where files names a single file, folders a folder kept whole and gitFolders a git folder";
		}
		return found.kind === "file" ? undefined : "is no plain file";
	}
	if (found.kind === "folder") return undefined;
	return key === "folders" ? "is no folder" : "is no folder, so no git folder";
}

/**
 * Every path `keeps` closes: each git folder's code, each file, and
 * each folder kept whole by its own path, which closes all in it.
 */
export function keptPaths(keeps: MachineKeeps): string[] {
	return [
		...keeps.gitFolders.flatMap((git) =>
			GIT_CODE.map((name) => join(git, name)),
		),
		...keeps.files,
		...keeps.folders,
	];
}

/** What is at `path`, without following it, or nothing where nothing is. */
function kindAt(path: string): "file" | "folder" | "other" | undefined {
	try {
		const found = lstatSync(path, { throwIfNoEntry: false });
		if (!found) return undefined;
		if (found.isFile()) return "file";
		return found.isDirectory() ? "folder" : "other";
	} catch {
		// Past a file or a folder this account can't search: nothing to make in.
		return "other";
	}
}

/**
 * `keeps`, with each kept git folder's missing code made empty first: a
 * `hooks` and an `info` folder and a `config.worktree`, which read to
 * git as none. bubblewrap binds only what is there, so a store with no
 * hooks folder would leave a command free to make one. Only in a folder
 * that holds git's settings already, so nothing is made where a store
 * is still to be cloned, and never a named file, whose text is the
 * machine's to write. Its `worktrees` is made the same way, and each
 * worktree's missing `config.worktree` (`worktreesMadeFirst`). A folder
 * kept whole that isn't there is made too, where the folder that holds
 * it stands and nothing stands at its name: a command would else make
 * it first, filled as it likes. What can't be made is left: a store or
 * a folder this account can't write, no command of its can either.
 */
export function madeFirst(keeps: MachineKeeps): MachineKeeps {
	for (const git of keeps.gitFolders) {
		if (kindAt(join(git, "config")) !== "file") continue;
		for (const name of GIT_CODE) {
			const path = join(git, name);
			if (kindAt(path) !== undefined) continue;
			try {
				if (name === "hooks" || name === "info") mkdirSync(path);
				// Never through a link laid since, nor over a file made since.
				else writeFileSync(path, "", { flag: "wx" });
			} catch {
				// Made by another session meanwhile, or not this account's to
				// write, where no command of its can make it either.
			}
		}
		worktreesMadeFirst(git);
	}
	for (const folder of keeps.folders) {
		if (kindAt(folder) !== undefined) continue;
		// Never the folders above it, which are the machine's to make.
		if (kindAt(dirname(folder)) !== "folder") continue;
		try {
			mkdirSync(folder);
		} catch {
			// Made meanwhile, or held by a folder this account can't write,
			// where no command of its can make it either.
		}
	}
	return keeps;
}

/**
 * What is kept for a command at `place`: the keeps handed with it, or
 * the machine's file's as `read` reads it, their missing code made
 * first, and with them, kept whole, each store of scratches the
 * sandbox reads as no root of its own (`scratches`).
 */
export function keepsFor(
	place: KeepsPlace,
	read: KeepsReader = machineKeeps,
	scratches: () => readonly string[] = scratchesKeptWhole,
): MachineKeeps {
	if (place.keeps) return place.keeps;
	const keeps = madeFirst(read(grantPlace(place.home, place.runtimeDir)));
	const stores = scratches();
	return stores.length === 0
		? keeps
		: { ...keeps, folders: [...keeps.folders, ...stores] };
}

/** Every path kept from a command at `place`, there yet or not. */
export function keptPathsFor(
	place: KeepsPlace,
	read: KeepsReader = machineKeeps,
): string[] {
	return keptPaths(keepsFor(place, read));
}

/**
 * bubblewrap's arguments for what is kept from a command at `place`,
 * laid after `laid`: each kept git folder's top and its worktrees'
 * links (`keptGitArgs`), then each kept path `disk` holds as a file or
 * a folder read-only over itself, which are all bubblewrap can bind: it
 * refuses a path that isn't there, and would follow a link.
 */
export function keptArgsFor(
	place: KeepsPlace,
	disk: Disk,
	laid: readonly string[],
): string[] {
	const keeps = keepsFor(place);
	const there = keptPaths(keeps).filter((path) => {
		const kind = disk.kind(path);
		return kind === "file" || kind === "folder";
	});
	return [
		...keptGitArgs(keeps.gitFolders, disk, laid),
		...there.flatMap((path) => ["--ro-bind", path, path]),
	];
}

/**
 * Whether pi's own file tools are refused a write to `path` by what is
 * kept from a command at `place`, there yet or not: a kept path or
 * what lies in one, and what the agent fence closes in a kept git
 * folder besides (`keptGitRefusesWrite`).
 */
export function keptRefusesWrite(path: string, place: KeepsPlace): boolean {
	const keeps = keepsFor(place);
	const inside = (kept: string) => path === kept || path.startsWith(`${kept}/`);
	return (
		keptPaths(keeps).some(inside) ||
		keeps.gitFolders.some((git) => keptGitRefusesWrite(path, git))
	);
}
