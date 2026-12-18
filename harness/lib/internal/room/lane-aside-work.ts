/**
 * The git work of a folder set aside, kept whole before the folder
 * may go, and what goes unkept with it.
 *
 * A capture refuses a folder as holding more than it keeps before it
 * has bundled any repository in it, and also for a repository with
 * more commits than it bundles, a patch or a bundle past its bound,
 * or one deeper than it looks (`lane-capture.ts`). So the folders
 * set aside are the ones that may hold the most work no remote has,
 * and a build can be made again where a commit can't. Every
 * repository in the folder is found, with no bound on how deep or
 * how many. Each is held to the door before any git reads it
 * (`lane-aside-door.ts`), and then what it holds that no remote has
 * is kept in a folder of its own in the sweep's place for keeps, on
 * the same disk, and read back (`lane-aside-keep.ts`). The keep's
 * note, {@link KEEP_NOTE}, names each repository kept, its files by
 * their sums, how each comes back and the day before which nothing
 * takes the keep.
 *
 * Every repository is held to the door before any git reads one of
 * them, since a git reading an outer repository walks the folders an
 * inner one lies in. Only a folder whose every repository passed the
 * door and was kept whole, or holds nothing to keep, counts as
 * holding loose files alone. Where any part can't be kept or read back, what was written
 * of the keep is removed and the folder stays aside, said with why.
 * What lies outside any repository goes unkept, counted for the line
 * that says so.
 *
 * A keep is made afresh each time it is asked for, so it holds the
 * repositories as they are then. Where a keep made before of the
 * same folder, the one its note names or any other that holds a
 * note of its own, reads back by its sums and names the same
 * repositories at the same heads, commits, stashes, changes and
 * files moved aside, the fresh one is removed and the one before
 * stands: a folder is kept at the first pass that finds it unkept
 * and again before it goes, and holds one keep where nothing in it
 * moved. A keep with no note of its own is one a pass cut short
 * left: it is removed before the next is made.
 *
 * Two things keep a folder aside before any git is run: a name in
 * the sweeper's own environment that has a git read another
 * repository than the one it is run in, and a submodule's store
 * lying in a repository's git folder with its files nowhere in the
 * folder, which nothing found as a repository.
 *
 * Known wrong: a keep a pass cut short left that can't be removed
 * is tried again at every pass and said by none; a repository whose
 * only trace is a store under another's git folder keeps its folder
 * aside for good, where keeping it as a repository with no files
 * would let the folder go; a keep stands until a pass takes it past
 * its days (`lane-aside-keep-goes.ts`), and one made before 18
 * December 2026 names no record of its hypha, which that pass then
 * finds by the folder's name; a repository whose branches a tree
 * elsewhere shares is asked for all of them where the folder holds
 * the store itself; a keep before, left where the fresh one
 * differs, stands beside it; the fresh keep is written whole before
 * it is held to the one before, so a disk with no room for a second
 * copy keeps a folder aside whose keep already stands; and a keep
 * that can't be made is tried again whole at every pass.
 */

import {
	lstatSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	realpathSync,
	rmdirSync,
} from "node:fs";
import { basename, dirname, join, relative } from "node:path";
import type { Exec } from "../../core/exec/index.ts";
import { oneLine } from "../../mesh/one-line.ts";
import { messageOf } from "../carry/message.ts";
import { isRecord } from "../record.ts";
import { WRITING, writeWhole } from "../write-whole.ts";
import { liesAt } from "./lane.ts";
import { type DoorOpen, doorOf } from "./lane-aside-door.ts";
import {
	KEPT_FOR_MS,
	type KeptRepository,
	repositoryKept,
} from "./lane-aside-keep.ts";
import {
	fileUnlike,
	folderUnlike,
	type KeptFile,
	type KeptFolder,
	keepTidied,
} from "./lane-aside-sums.ts";
import { innerOf } from "./lane-capture.ts";

/** The note a keep holds of what it keeps, beside its files. */
export const KEEP_NOTE = "keep.json";

/** What goes unkept with a folder set aside whose repositories hold nothing no remote has. */
export interface AsideLoose {
	/** The files outside any repository, and the bytes they hold. */
	readonly files: number;
	readonly bytes: number;
	/** The repositories asked. */
	readonly repositories: number;
}

/** Where the work a folder's repositories held is kept. */
export interface KeepAt {
	/** The keep's folder. */
	readonly at: string;
	/** The repositories work was kept of, and the bytes the keep holds. */
	readonly held: number;
	readonly bytes: number;
	/** The day before which nothing takes it. */
	readonly noneBefore: string;
}

/** A folder set aside whose git work is kept: what goes unkept with it, and where the rest is. */
export interface AsideWork extends AsideLoose {
	/** Absent where no repository in it held work no remote has. */
	readonly keep?: KeepAt;
}

/** What a keep says of itself, in its note. */
export interface WorkKeep {
	/** The folder it was kept from, where it lay set aside, and where that stood. */
	readonly folder: string;
	readonly stood: string;
	readonly machine: string;
	/** The session the folder was made for. */
	readonly session: string;
	/** Where its machine kept the record of the hypha the folder's lines are written in. */
	readonly record?: string;
	readonly keptOn: string;
	/** The day before which nothing takes it. */
	readonly noneBefore: string;
	/** The repositories asked, and each that held work. */
	readonly asked: number;
	readonly repositories: readonly KeptRepository[];
	/** How it comes back, step by step. */
	readonly back: readonly string[];
}

/** What a keep reads of the note of the folder it is kept from. */
export interface KeptFor {
	readonly stood: string;
	readonly machine: string;
	readonly session: string;
	readonly record?: string | undefined;
	/** The keep a pass made before, where its note names one. */
	readonly kept?: { readonly at?: string | undefined } | undefined;
}

/** What keeping a folder's git work reads of its machine. */
export interface WorkAsking {
	/** Runs git in a repository, on a room with its own settings put aside. */
	readonly exec: Exec;
	/** Runs git in no repository. */
	readonly inNone: Exec;
	/** The place keeps are made in, on the disk the folders set aside lie on. */
	readonly kept: string;
	/** Why that disk has no room for `more` bytes of a keep now, or nothing. */
	readonly room?: (more: number) => string | undefined;
	readonly now?: () => number;
	/** The environment the gits are started with; this process's own where unsaid. */
	readonly env?: NodeJS.ProcessEnv;
}

/**
 * What in a git's environment has it read another repository than
 * the one it is run in, or another repository's files, index or
 * objects as its own: with one set where the sweeper was started, as
 * git sets them for a hook, each git of a keep would count and keep
 * that other repository's work for every repository in the folder.
 */
const NAMES_ANOTHER = [
	"GIT_DIR",
	"GIT_WORK_TREE",
	"GIT_COMMON_DIR",
	"GIT_INDEX_FILE",
	"GIT_OBJECT_DIRECTORY",
	"GIT_ALTERNATE_OBJECT_DIRECTORIES",
	"GIT_NAMESPACE",
	"GIT_CONFIG_PARAMETERS",
	"GIT_CONFIG_COUNT",
];

/** The shape of the name a keep's own folder has: the time it was made. */
export const STAMPED = /^\d{8}T\d{9}Z$/;

/**
 * Each store under `modules`, a repository's folder of its
 * submodules' stores, however deep: a submodule's own lie under its
 * store's `modules`, and a name with a slash in it is folders.
 */
function storesUnder(modules: string): string[] {
	const stores: string[] = [];
	const ahead = [modules];
	for (let at = ahead.pop(); at !== undefined; at = ahead.pop()) {
		if (!lstatSync(at, { throwIfNoEntry: false })?.isDirectory()) continue;
		const names = new Set(readdirSync(at));
		if (BARE.every((name) => names.has(name))) {
			stores.push(at);
			ahead.push(join(at, "modules"));
		} else {
			for (const name of names) ahead.push(join(at, name));
		}
	}
	return stores;
}

/**
 * The store of a submodule that lies in the git folder of one of
 * `doors` and is the git folder of none: its files were taken out
 * of the folder (a `submodule deinit`, a checkout of a commit
 * without it) and its store left, so nothing found it as a
 * repository and no git of the keep reads its commits or its stash.
 */
function storeAlone(doors: readonly DoorOpen[]): string | undefined {
	const read = new Set(doors.map((door) => realpathSync(door.gitDir)));
	return doors
		.filter((door) => !door.linked && !door.bare)
		.flatMap((door) => storesUnder(join(door.gitDir, "modules")))
		.find((store) => !read.has(realpathSync(store)));
}

/** How a keep comes back, as its note says it. */
const BACK = [
	"Each of repositories lay at its path within the folder; its origin, where it names one, is where a clone of it comes from.",
	"Its bundle holds every commit no remote's branch it viewed held, of every ref of its own: its branches, tags, head and stash, and whatever else lay under refs, as the copies a history guard keeps under refs/kept-aside and a branch that gave way under refs/pi-aside. It builds on each commit needs names, which a remote's branch held when the repository last fetched: a clone of its origin that holds every one takes it, as does a repository made anew where needs names none, and where the remote has since let one go the bundle comes back only into a repository that still holds it. There, `git fetch <bundle> 'refs/*:refs/kept/*'` brings each head it lists, and `git bundle unbundle <bundle>` brings every entry of its stash too, each by the commit stashes names, the newest first: `git stash apply <commit>` applies one.",
	"The folder its moved names holds the never-added files a history guard moved out of a forced clean's way, laid out as they lay in the repository's git folder under kept-aside, one folder a run: copy back what is wanted.",
	"Its patch holds its uncommitted changes, files never added included, against its head, or against nothing where it had no commit: `git apply --index <patch>` at that head.",
	"Not kept: the files git ignores, what lay outside any repository, what else lay in a repository's git folder beside its refs and objects (its hooks, its settings, a rebase halted in it), and of a tree linked to a store elsewhere the store's own branches, tags and stash, which stay in the store.",
];

/** What the line that a folder goes says of `work`. */
export const looseSaid = (work: AsideWork): string =>
	`${
		work.repositories === 0
			? "No repository lies in it."
			: `Every repository in it was asked, ${work.repositories} in all: ${
					work.keep === undefined
						? "each holds no commit that no remote's branch it views holds, no stash and no uncommitted change."
						: `${work.keep.held} held work no remote has, which is kept whole and read back at ${work.keep.at}, ${work.keep.bytes} bytes that nothing takes before ${work.keep.noneBefore}.`
				}`
	} Outside any repository it holds ${work.bytes} bytes in files numbering ${work.files}, which go unkept.`;

const BARE = ["HEAD", "objects", "refs"];

/** What a look through a folder set aside found. */
interface Looked extends AsideLoose {
	/** Each repository in it, by its path within it, in order. */
	readonly clones: readonly string[];
}

/** Every repository in `folder`, however deep, and the files outside any. It throws where a folder can't be listed. */
function looked(folder: string): Looked {
	const clones: string[] = [];
	let files = 0;
	let bytes = 0;
	const ahead = [{ at: folder, cloned: false }];
	for (let next = ahead.pop(); next !== undefined; next = ahead.pop()) {
		const entries = readdirSync(next.at, { withFileTypes: true });
		const names = new Set(entries.map((entry) => entry.name));
		const bare = BARE.every((name) => names.has(name));
		const clone = bare || names.has(".git");
		if (clone) clones.push(relative(folder, next.at) || ".");
		if (bare) continue;
		const within = next.cloned || clone;
		for (const entry of entries) {
			if (entry.name === ".git") continue;
			const at = join(next.at, entry.name);
			if (entry.isDirectory()) {
				ahead.push({ at, cloned: within });
			} else if (!within) {
				files += 1;
				bytes += lstatSync(at).size;
			}
		}
	}
	return { clones: clones.sort(), files, bytes, repositories: clones.length };
}

/** What tells two keeps of the same work apart from two of different work. */
function workOf(repositories: unknown): string | undefined {
	if (!Array.isArray(repositories) || !repositories.every(isRecord)) {
		return undefined;
	}
	return JSON.stringify(
		repositories.map((one) => [
			one.path,
			one.head,
			one.heads,
			// What the bundle holds turns on the remotes' branches as much
			// as on the heads: one let go since makes it hold more.
			one.commits,
			one.needs,

			isRecord(one.bundle),
			one.stashes,
			isRecord(one.patch) ? one.patch.sha256 : undefined,
			isRecord(one.moved) ? one.moved.sha256 : undefined,
		]),
	);
}

/** The files a keep's note names of its `repositories`, each by its name, sum and bytes. */
function filesOf(repositories: unknown): KeptFile[] {
	if (!Array.isArray(repositories)) return [];
	return repositories
		.filter(isRecord)
		.flatMap((one) =>
			[one.bundle, one.patch].flatMap((kept) =>
				isRecord(kept) &&
				typeof kept.file === "string" &&
				typeof kept.sha256 === "string" &&
				typeof kept.bytes === "number"
					? [{ file: kept.file, sha256: kept.sha256, bytes: kept.bytes }]
					: [],
			),
		);
}

/** The folders of files moved aside a keep's note names of its `repositories`. */
function movedOf(repositories: unknown): KeptFolder[] {
	if (!Array.isArray(repositories)) return [];
	return repositories.filter(isRecord).flatMap(({ moved }) =>
		isRecord(moved) &&
		typeof moved.folder === "string" &&
		typeof moved.sha256 === "string" &&
		typeof moved.files === "number" &&
		typeof moved.bytes === "number"
			? [
					{
						folder: moved.folder,
						sha256: moved.sha256,
						files: moved.files,
						bytes: moved.bytes,
					},
				]
			: [],
	);
}

/** The bytes a keep holds of its `repositories`, in its files and its folders. */
const heldBytes = (repositories: unknown): number =>
	[...filesOf(repositories), ...movedOf(repositories)].reduce(
		(sum, one) => sum + one.bytes,
		0,
	);

/**
 * The keeps made before `made` in `place`, the folder's own among
 * the keeps, newest first: each that holds a note of its own. One
 * that holds none is what a pass cut short left, and is removed.
 *
 * That removing is right only because of who calls it: a pass that
 * keeps holds the pass's lock over the room's work folder
 * (`lanes-swept.ts`), so no other pass is part way through writing
 * the folder it removes, and a pass that only lists stands down
 * before any keep is asked for. A caller that holds no such lock
 * must not call it. Only a folder named as a keep's own is removed,
 * by the time it was made: anything else lying there is a person's,
 * as a clone made beside a keep to bring it back into, and stays.
 */
function keepsBefore(place: string, made: string): string[] {
	if (!liesAt(place)) return [];
	const before: string[] = [];
	for (const entry of readdirSync(place, { withFileTypes: true })) {
		const at = join(place, entry.name);
		if (at === made || !entry.isDirectory()) continue;
		if (!STAMPED.test(entry.name)) continue;
		if (liesAt(join(at, KEEP_NOTE))) {
			before.push(at);
		} else {
			keepTidied(at);
		}
	}
	return before.sort().reverse();
}

/**
 * The keep at `before`, where it reads back by its sums and keeps
 * the same work as `fresh` does: where it lies and what it holds;
 * nothing where it doesn't, or names no such work.
 */
function sameBefore(
	before: string | undefined,
	fresh: WorkKeep,
): KeepAt | undefined {
	if (before === undefined) return undefined;
	try {
		const kept: unknown = JSON.parse(
			readFileSync(join(before, KEEP_NOTE), "utf8"),
		);
		if (!isRecord(kept) || typeof kept.noneBefore !== "string") {
			return undefined;
		}
		const work = workOf(kept.repositories);
		if (work === undefined || work !== workOf(fresh.repositories)) {
			return undefined;
		}
		const unlike =
			filesOf(kept.repositories).some(
				(file) => fileUnlike(before, file) !== undefined,
			) ||
			movedOf(kept.repositories).some(
				(moved) => folderUnlike(before, moved) !== undefined,
			);
		if (unlike) return undefined;
		return {
			at: before,
			held: fresh.repositories.length,
			bytes: heldBytes(kept.repositories),
			noneBefore: kept.noneBefore,
		};
	} catch {
		// No keep reads there: the fresh one stands.
		return undefined;
	}
}

/**
 * Keeps the work of each repository among `clones` of `folder` into
 * `into` and writes the keep's note; answers the note, nothing where
 * none held work, or why the keep isn't whole.
 */
async function keepInto(
	asking: WorkAsking,
	folder: string,
	note: KeptFor,
	clones: readonly string[],
	into: string,
): Promise<WorkKeep | undefined | string> {
	const repositories: KeptRepository[] = [];
	const doors: DoorOpen[] = [];
	for (const rel of clones) {
		const lies = rel === "." ? folder : join(folder, rel);
		const door = await doorOf(
			asking.inNone,
			lies,
			[join(note.stood, rel, ".git"), join(lies, ".git")],
			note.stood,
		);
		if ("shut" in door) {
			return `no git of the sweep reads the repository at ${lies}: ${door.shut}`;
		}
		doors.push(door);
	}
	const alone = storeAlone(doors);
	if (alone !== undefined) {
		const within = doors.find((door) => alone.startsWith(`${door.gitDir}/`));
		return `the repository at ${dirname(within?.gitDir ?? alone)} holds a submodule's store at ${alone} whose files lie nowhere in the folder, so no git of the sweep keeps what it holds`;
	}
	for (const [at, rel] of clones.entries()) {
		const door = doors[at];
		if (door === undefined) continue;
		const kept = await repositoryKept(
			{
				exec: asking.exec,
				inNone: asking.inNone,
				folder,
				into,
				room: asking.room,
			},
			rel,
			door,
			`repository-${at + 1}`,
			innerOf(rel, clones),
		);
		if (kept === undefined) continue;
		if ("why" in kept) return kept.why;
		repositories.push(kept);
		// What was written may itself have filled the disk past its line.
		const full = asking.room?.(0);
		if (full !== undefined) return full;
	}
	if (repositories.length === 0) return undefined;
	const now = (asking.now ?? Date.now)();
	const keep: WorkKeep = {
		folder,
		stood: note.stood,
		machine: note.machine,
		session: note.session,
		...(note.record === undefined ? {} : { record: note.record }),
		keptOn: new Date(now).toISOString(),
		noneBefore: new Date(now + KEPT_FOR_MS).toISOString(),
		asked: clones.length,
		repositories,
		back: BACK,
	};
	const text = `${JSON.stringify(keep, null, 2)}\n`;
	writeWhole(join(into, KEEP_NOTE), text, { durable: true });
	try {
		// The folder a patch and the note are written through, empty once each is in place.
		rmdirSync(join(into, WRITING));
	} catch {
		// Something of another write lies in it still: it stays, and harms nothing.
	}
	return readFileSync(join(into, KEEP_NOTE), "utf8") === text
		? keep
		: "the keep's note didn't read back as it was written";
}

/**
 * Keeps the git work of the folder set aside at `folder`, whose note
 * says `note`, and answers what goes unkept with it and where the
 * rest is kept; or why it stays aside: a repository the door is shut
 * to, one whose work couldn't be kept or read back, no room on the
 * disk, or a folder that couldn't be looked through whole. Then
 * nothing is left of the keep it began. It never throws.
 */
export async function workKept(
	asking: WorkAsking,
	folder: string,
	note: KeptFor,
): Promise<AsideWork | string> {
	let into: string | undefined;
	const unkept = (why: string): string => {
		const left = into === undefined ? undefined : keepTidied(into);
		return left === undefined
			? why
			: `${why}; and what was written of its keep at ${into} couldn't be removed (${oneLine(left)})`;
	};
	try {
		const { clones, ...loose } = looked(folder);
		if (clones.length === 0) return loose;
		const env = asking.env ?? process.env;
		const names = NAMES_ANOTHER.find((name) => env[name] !== undefined);
		if (names !== undefined) {
			return `the sweeper's own environment sets ${names}, under which a git reads another repository than the one it is run in`;
		}
		const stamp = new Date((asking.now ?? Date.now)())
			.toISOString()
			.replace(/[-:.]/g, "");
		const made = join(asking.kept, basename(folder), stamp);
		if (liesAt(made))
			return `something lies already at ${made}, where its keep is made`;
		const earlier = keepsBefore(dirname(made), made);
		mkdirSync(made, { recursive: true });
		into = made;
		const keep = await keepInto(asking, folder, note, clones, made);
		if (typeof keep === "string") return unkept(keep);
		if (keep === undefined) {
			keepTidied(made);
			try {
				// The folder's own place among the keeps, where it holds no other.
				rmdirSync(dirname(made));
			} catch {
				// A keep made before lies in it: it stays.
			}
			return loose;
		}
		// The one the note names first, then any other, the newest first.
		for (const one of new Set([note.kept?.at, ...earlier])) {
			const before = sameBefore(one, keep);
			if (before === undefined) continue;
			keepTidied(made);
			return { ...loose, keep: before };
		}
		return {
			...loose,
			keep: {
				at: made,
				held: keep.repositories.length,
				bytes: heldBytes(keep.repositories),
				noneBefore: keep.noneBefore,
			},
		};
	} catch (error) {
		return unkept(
			`its git work couldn't be kept whole (${oneLine(messageOf(error))})`,
		);
	}
}
