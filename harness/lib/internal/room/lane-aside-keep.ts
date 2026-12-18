/**
 * The work one repository of a folder set aside holds that no remote
 * has, kept whole in a folder of the sweep's own and read back,
 * before the folder may go.
 *
 * A folder is set aside because a capture refused it, and a capture
 * refuses for the very repositories that hold the most: more commits
 * than it bundles, a patch or a bundle past its bound. Until 18
 * December 2026 nothing kept that work, so a folder holding any
 * stood aside for good with the disk it held. Here it is kept with
 * no bound on its commits, on the disk the folder lies on, where
 * nothing takes it for {@link KEPT_FOR_MS}:
 *
 * - every commit no remote's branch it views holds, of every ref of
 *   its own (`--all`: its branches and tags, its head and its stash,
 *   and whatever else lies under `refs`, as the copies a history
 *   guard keeps under `refs/kept-aside`, a branch that gave way
 *   under `refs/pi-aside`, its notes, and the head of each tree
 *   linked to it) and of each older entry of its stash, as one
 *   bundle. Its heads are listed and held to the repository's own,
 *   those heads must reach every such commit, and its pack is read
 *   whole by git, into a folder of the keep's that is removed
 *   after: `git bundle verify` reads a bundle's heading alone and
 *   passes one cut in half or written over (run on git 2.56, 18
 *   December 2026), where `git bundle unbundle` reads every object.
 *   That git is run through `env`, given only the two settings of
 *   where it writes and reads objects: on a room the repository's
 *   own settings are put aside for it as for any other git of the
 *   keep, since the room's git reads past an `env` given settings
 *   alone (`../carry/room-git.ts`);
 * - its uncommitted changes, files never added included, as a patch
 *   against its head (`../carry/changes.ts`), or against the empty
 *   tree where it has no commit: git reads the patch back in no
 *   repository, and the file is kept by its sum;
 * - the never-added files a history guard moved out of a forced
 *   clean's way, into {@link MOVED_ASIDE} in its git folder where no
 *   status reads them, copied as they lay and read back by one sum
 *   (`lane-aside-sums.ts`).
 *
 * A tree linked to a store that lies elsewhere holds only its head,
 * the refs git keeps for the one tree (`refs/worktree`,
 * `refs/bisect`, `refs/rewritten`) and its files: the store's
 * branches, tags and stash stay in the store, so those are bundled
 * and nothing else of the store's. A head on no branch is kept the
 * same way, since the entry that names it goes when the store next
 * prunes its gone trees.
 *
 * A repository holding a file that stands though its index says to
 * skip it keeps its folder aside: no status shows what was written
 * to such a file and no patch takes it (`../carry/changes.ts`).
 * What can refuse a keep cheaply is asked before anything is
 * written: the bytes of its changed files, and of its files moved
 * aside by their sizes as they lie, none of them opened.
 *
 * Each git answers before its word is read: one that ends other than
 * well, or other than a plain no where it is asked yes or no, fails
 * the keep and says why, and the folder stays aside.
 *
 * Known wrong: the files git ignores are not kept; a file its index
 * says to skip keeps the folder aside though nothing was written to
 * it, since nothing reads whether it changed; the gits of a keep
 * are bound by a stall and not by the run, and the sums by no clock
 * at all, so one large keep holds the pass's lock for as long as it
 * takes, and the pass reads its own time only between folders; a
 * bundle builds
 * on the commits a remote's branch held when the repository last
 * fetched, which the note names, so where the remote has let one go
 * since, the bundle comes back only into a repository that still
 * holds it; the bound on a patch is held to the sizes of the files
 * as they lie, so one line changed in a tracked file past it keeps
 * the folder aside; the entries of a
 * stash older than its newest are in the bundle by their commits,
 * which the note names, and are listed by no head, so only the
 * read of the bundle's pack reads them back; a repository whose
 * changed and never-added files hold more than {@link PATCH_MOST}
 * bytes is not kept, since a patch of them is read whole into
 * memory, and its folder stays aside, as does one whose files moved
 * aside hold more; a rebase halted in it is not kept, nor the refs
 * git keeps for one tree alone of a tree linked to a store in the
 * same folder, whose head the store's own bundle holds; taking the
 * changes writes their files into the repository's own object
 * store, a linked tree's store included; and on a cloud room the
 * room's git reads no
 * repository that has no files of its own (`../carry/room-git.ts`),
 * so a folder holding one stays aside there.
 */

import { closeSync, lstatSync, mkdirSync, openSync, readSync } from "node:fs";
import { join } from "node:path";
import type { Exec, ExecResult } from "../../core/exec/index.ts";
import { oneLine } from "../../mesh/one-line.ts";
import { passedOver, patchChanges } from "../carry/changes.ts";
import { messageOf } from "../carry/message.ts";
import type { DoorOpen } from "./lane-aside-door.ts";
import {
	folderBytes,
	folderKept,
	type KeptFile,
	type KeptFolder,
	keepTidied,
	keptFile,
} from "./lane-aside-sums.ts";
import { gitSaid } from "./lane-capture.ts";

/** How long nothing takes a keep, from the later of its making and its folder's going. */
export const KEPT_FOR_MS = 30 * 24 * 60 * 60 * 1000;

/**
 * The most bytes a repository's changed and never-added files may
 * hold to be kept as a patch, and the most its files moved aside may
 * hold to be kept as files.
 */
export const PATCH_MOST = 256 * 1024 * 1024;

/** The folder of a repository's git folder a history guard moves never-added files into. */
export const MOVED_ASIDE = "kept-aside";

/** The refs git keeps for one tree alone, which a tree linked to a store elsewhere holds itself. */
const ONE_TREES = [
	"--glob=refs/worktree/",
	"--glob=refs/bisect/",
	"--glob=refs/rewritten/",
];

/** The tree git knows with nothing in it, which a repository with no commit is told against. */
const EMPTY_TREE = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

/** What a keep holds of one repository, as its note says it. */
export interface KeptRepository {
	/** Where it lay, within the folder; `.` for the folder itself. */
	readonly path: string;
	/** The store a tree linked to one elsewhere reads; absent for a repository of its own. */
	readonly store?: string;
	/** The commit it stood at; absent where it had none. */
	readonly head?: string;
	/** The branch it was on; absent where it was on none. */
	readonly branch?: string;
	/** Where its origin is; absent where it had none. */
	readonly origin?: string;
	/** How many commits no remote's branch it viewed held, all in the bundle. */
	readonly commits: number;
	/** Each head its bundle lists, as git says it: the commit, then the name. */
	readonly heads: readonly string[];
	/**
	 * Each commit its bundle builds on and doesn't hold: one a remote's
	 * branch held when the repository last fetched. A repository takes
	 * the bundle only where it holds every one.
	 */
	readonly needs: readonly string[];
	/** Each entry of its stash by its commit, the newest first, all in the bundle. */
	readonly stashes: readonly string[];
	readonly bundle?: KeptFile;
	/** Its uncommitted changes, the paths git reads in them and what they are told against. */
	readonly patch?: KeptFile & {
		readonly paths: number;
		readonly against: string;
	};
	/** The never-added files a history guard moved aside in its git folder, copied as they lay. */
	readonly moved?: KeptFolder;
}

/** Why a repository's work couldn't be kept whole. */
export interface Unkept {
	readonly why: string;
}

/** What keeping a folder's repositories is asked with. */
export interface Keeping {
	/** Runs git in a repository, on a room with its own settings put aside. */
	readonly exec: Exec;
	/** Runs git in no repository. */
	readonly inNone: Exec;
	/** The folder set aside. */
	readonly folder: string;
	/** The folder the keep is written into. */
	readonly into: string;
	/** Why the disk the keep lies on has no room for `more` bytes now, or nothing. */
	readonly room?: ((more: number) => string | undefined) | undefined;
}

/** The most of a bundle that is read for its heading: a line for each ref and each commit it needs. */
const HEADING_MOST = 64 * 1024 * 1024;

/**
 * The commits the bundle at `file` builds on and doesn't hold, as
 * its heading names them: each line that opens with `-`, before the
 * empty line its pack follows. It throws where no heading ends.
 */
function needsOf(file: string): string[] {
	const fd = openSync(file, "r");
	try {
		const part = Buffer.alloc(64 * 1024);
		let heading = "";
		for (let read = readSync(fd, part); read > 0; read = readSync(fd, part)) {
			heading += part.subarray(0, read).toString("latin1");
			const end = heading.indexOf("\n\n");
			if (end >= 0) {
				return heading
					.slice(0, end)
					.split("\n")
					.filter((line) => line.startsWith("-"))
					.map((line) => line.slice(1).split(" ")[0] ?? "");
			}
			if (heading.length > HEADING_MOST) break;
		}
		throw new Error(`the bundle at ${file} has no heading that ends`);
	} finally {
		closeSync(fd);
	}
}

/**
 * The bytes the files hold that `listed` names, a status of the
 * repository at `at` with each path ended by a null: what a patch of
 * its changes would have to carry.
 */
function changedBytes(at: string, listed: string): number {
	const entries = listed.split("\0");
	let bytes = 0;
	for (let next = 0; next < entries.length; next++) {
		const entry = entries[next] ?? "";
		if (entry.length < 4) continue;
		// A rename or a copy is followed by the path it came from.
		if (/[RC]/.test(entry.slice(0, 2))) next += 1;
		const seen = lstatSync(join(at, entry.slice(3)), { throwIfNoEntry: false });
		bytes += seen?.isFile() ? seen.size : 0;
	}
	return bytes;
}

/**
 * Keeps what the repository at `rel` of the folder holds that no
 * remote has, as `name` in the keep's folder: its commits as a
 * bundle, its changes as a patch, leaving out each repository
 * `inner` names within it, and its files moved aside as files, each
 * read back. Answers what was kept,
 * nothing where it holds no such work, or why it couldn't be kept
 * whole. `door` is how git reads it, asked first
 * (`lane-aside-door.ts`).
 */
export async function repositoryKept(
	asked: Keeping,
	rel: string,
	door: DoorOpen,
	name: string,
	inner: readonly string[],
): Promise<KeptRepository | undefined | Unkept> {
	const { exec, inNone, into, room } = asked;
	const at = rel === "." ? asked.folder : join(asked.folder, rel);
	const git = (...args: string[]) => exec("git", ["-C", at, ...args]);
	const failed = (what: string, ran: ExecResult): Unkept => ({
		why: `the repository at ${at} ${what} (${gitSaid(ran)})`,
	});
	/**
	 * What a git asked yes or no said: its word where it ended well,
	 * nothing where it ended 1 saying nothing, which is its no, and
	 * why it couldn't be asked on any other end.
	 */
	const asks = async (
		what: string,
		...args: string[]
	): Promise<string | undefined | Unkept> => {
		const ran = await git(...args);
		if (ran.code === 0) return ran.stdout.trim();
		const no = ran.code === 1 && `${ran.stdout}${ran.stderr}`.trim() === "";
		return no ? undefined : failed(`couldn't be asked for ${what}`, ran);
	};
	const head = await asks("its head", "rev-parse", "-q", "--verify", "HEAD");
	if (typeof head === "object") return head;
	const branch = await asks(
		"its branch",
		"symbolic-ref",
		"--short",
		"-q",
		"HEAD",
	);
	if (typeof branch === "object") return branch;
	const origin = await asks(
		"its origin",
		"config",
		"--get",
		"remote.origin.url",
	);
	if (typeof origin === "object") return origin;
	const stash = door.linked
		? undefined
		: await asks("a stash", "rev-parse", "-q", "--verify", "refs/stash");
	if (typeof stash === "object") return stash;
	let stashes: string[] = [];
	if (stash !== undefined) {
		const entries = await git("rev-list", "-g", "refs/stash");
		if (entries.code !== 0) {
			return failed("couldn't have its stash's entries listed", entries);
		}
		stashes = [...new Set([stash, ...entries.stdout.split("\n")])].filter(
			(entry) => entry !== "",
		);
	}
	const tips = [
		...(door.linked ? ONE_TREES : ["--all"]),
		...(head === undefined ? [] : ["HEAD"]),
	];
	const unheld = [...tips, ...stashes.slice(1), "--not", "--remotes"];
	const counted = await git("rev-list", "--count", ...unheld);
	if (counted.code !== 0 || !/^\d+$/.test(counted.stdout.trim())) {
		return failed("couldn't have its commits no remote holds counted", counted);
	}
	const commits = Number(counted.stdout);
	// What can refuse the keep cheaply is asked before anything is written.
	const changed = door.bare
		? undefined
		: await git("status", "--porcelain", "-z", "--untracked-files=all");
	if (changed !== undefined && changed.code !== 0) {
		return failed("couldn't be asked for its uncommitted changes", changed);
	}
	const changedHold =
		changed === undefined ? 0 : changedBytes(at, changed.stdout);
	if (changedHold > PATCH_MOST) {
		return {
			why: `the repository at ${at} holds ${changedHold} bytes in files changed or never added, more than the ${PATCH_MOST} a keep takes as a patch`,
		};
	}
	// A file that stands though its index says to skip it is in no
	// status and no patch (`../carry/changes.ts`).
	const unseen = door.bare ? undefined : await passedOver(exec, at);
	if (unseen !== undefined) {
		return {
			why: `the repository at ${at} holds a file no patch of its changes takes (${oneLine(unseen)})`,
		};
	}
	const aside = join(door.gitDir, MOVED_ASIDE);
	let movedHold: number | undefined;
	try {
		movedHold =
			lstatSync(aside, { throwIfNoEntry: false }) === undefined
				? undefined
				: folderBytes(aside);
	} catch (error) {
		return {
			why: `the repository at ${at} holds files a history guard moved aside that couldn't be kept: ${oneLine(messageOf(error))}`,
		};
	}
	if (movedHold !== undefined && movedHold > PATCH_MOST) {
		return {
			why: `the repository at ${at} holds ${movedHold} bytes in files a history guard moved aside, more than the ${PATCH_MOST} a keep takes of them`,
		};
	}
	let bundle: KeptFile | undefined;
	let heads: string[] = [];
	let needs: string[] = [];
	if (commits > 0) {
		const file = `${name}.bundle`;
		// Its commits with their files, as they lie in the store: a
		// bundle of them is about as large.
		const weighed = await git(
			"rev-list",
			"--objects",
			"--disk-usage",
			...unheld,
		);
		if (weighed.code !== 0 || !/^\d+$/.test(weighed.stdout.trim())) {
			return failed(
				"couldn't have its commits no remote holds weighed",
				weighed,
			);
		}
		// Twice over: the read of its pack writes it once more, into a
		// folder of the keep's that lies there until the read ends.
		const full = room?.(2 * Number(weighed.stdout));
		if (full !== undefined) return { why: full };
		const made = await git("bundle", "create", join(into, file), ...unheld);
		if (made.code !== 0) return failed("couldn't be bundled", made);
		const read = await git("bundle", "verify", join(into, file));
		if (read.code !== 0) {
			return failed("was bundled, but git doesn't verify the bundle", read);
		}
		const listed = await git("bundle", "list-heads", join(into, file));
		heads = listed.stdout.split("\n").filter((line) => line !== "");
		const tipsKept = heads.map((line) => line.split(" ")[0] ?? "");
		if (listed.code !== 0 || heads.length === 0) {
			return failed("was bundled, but the bundle lists no head", listed);
		}
		const own = await git(
			"rev-parse",
			...heads.map((line) => line.slice(line.indexOf(" ") + 1)),
		);
		if (own.code !== 0 || own.stdout.trim() !== tipsKept.join("\n")) {
			return failed(
				"was bundled, but the heads its bundle lists aren't its own",
				own,
			);
		}
		const beyond = await git(
			"rev-list",
			"--count",
			...tips,
			"--not",
			"--remotes",
			...tipsKept,
		);
		if (beyond.code !== 0 || beyond.stdout.trim() !== "0") {
			return failed(
				"was bundled, but its bundle's heads don't reach every commit no remote holds",
				beyond,
			);
		}
		// The pack is read whole into a folder of the keep's own, the
		// repository's objects beside it for what the pack builds on, so
		// that nothing is written into the repository.
		const readInto = join(into, `${name}.read`);
		mkdirSync(readInto);
		const whole = await exec("env", [
			`GIT_OBJECT_DIRECTORY=${readInto}`,
			`GIT_ALTERNATE_OBJECT_DIRECTORIES=${join(door.store, "objects")}`,
			"git",
			"-C",
			at,
			"bundle",
			"unbundle",
			join(into, file),
		]);
		const left = keepTidied(readInto);
		if (whole.code !== 0) {
			return failed(
				"was bundled, but git doesn't read the bundle's pack whole",
				whole,
			);
		}
		if (left !== undefined) {
			return {
				why: `the folder the bundle of the repository at ${at} was read back into couldn't be removed (${oneLine(left)})`,
			};
		}
		needs = needsOf(join(into, file));
		bundle = keptFile(into, file);
	}
	let patch: KeptRepository["patch"];
	// The changes are taken whatever the status said: an edit to a file
	// the index says to assume unchanged shows in none, and the taking
	// looks once more at each (`../carry/changes.ts`).
	if (changed !== undefined) {
		const full = changedHold === 0 ? undefined : room?.(changedHold);
		if (full !== undefined) return { why: full };
		const against = head === undefined ? EMPTY_TREE : "HEAD";
		const patched = await patchChanges(exec, at, into, name, inner, against);
		if (patched.kind === "refused") {
			return {
				why: `the repository at ${at} wouldn't give its uncommitted changes (${oneLine(patched.reason)})`,
			};
		}
		if (patched.kind === "patched") {
			const size = lstatSync(join(into, patched.patch)).size;
			if (size > PATCH_MOST) {
				return {
					why: `the repository at ${at} gave its changes as a patch of ${size} bytes, more than the ${PATCH_MOST} git is given to read back`,
				};
			}
			const read = await inNone("git", [
				"apply",
				"--numstat",
				"-z",
				join(into, patched.patch),
			]);
			const paths = read.stdout.split("\0").filter((one) => one.includes("\t"));
			if (read.code !== 0 || paths.length === 0) {
				return failed(
					"gave its changes as a patch git doesn't read back",
					read,
				);
			}
			patch = {
				...keptFile(into, patched.patch),
				paths: paths.length,
				against: head ?? "the empty tree",
			};
		}
	}
	const moved =
		movedHold === undefined
			? undefined
			: folderKept(aside, into, `${name}.${MOVED_ASIDE}`, PATCH_MOST, room);
	if (moved !== undefined && "why" in moved) {
		return {
			why: `the repository at ${at} holds files a history guard moved aside that couldn't be kept: ${moved.why}`,
		};
	}
	if (bundle === undefined && patch === undefined && moved === undefined) {
		return undefined;
	}
	return {
		path: rel,
		...(door.linked ? { store: door.store } : {}),
		...(head === undefined ? {} : { head }),
		...(branch === undefined ? {} : { branch }),
		...(origin === undefined ? {} : { origin }),
		commits,
		heads,
		needs,
		stashes,
		...(bundle === undefined ? {} : { bundle }),
		...(patch === undefined ? {} : { patch }),
		...(moved === undefined ? {} : { moved }),
	};
}
