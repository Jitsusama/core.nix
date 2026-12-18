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
 * - every commit no remote's branch it views holds, of each local
 *   branch, each tag, its head and each entry of its stash, as one
 *   bundle: git verifies it, its heads are listed and held to the
 *   repository's own, and those heads must reach every such commit;
 * - its uncommitted changes, files never added included, as a patch
 *   against its head (`../carry/changes.ts`), or against the empty
 *   tree where it has no commit: git reads the patch back in no
 *   repository, and the file is kept by its sum.
 *
 * A tree linked to a store that lies elsewhere holds only its head
 * and its files: the store's branches, tags and stash stay in the
 * store, so its head's commits are bundled and nothing else of the
 * store's. A head on no branch is kept the same way, since the entry
 * that names it goes when the store next prunes its gone trees.
 *
 * Each git answers before its word is read: one that ends other than
 * well, or other than a plain no where it is asked yes or no, fails
 * the keep and says why, and the folder stays aside.
 *
 * Known wrong: the files git ignores are not kept; the entries of a
 * stash older than its newest are in the bundle by their commits,
 * which the note names, and are listed by no head, so only the
 * bundle's own check reads them back; a repository whose changed
 * and never-added files hold more than {@link PATCH_MOST} bytes is
 * not kept, since a patch of them is read whole into memory, and its
 * folder stays aside; a tree's own refs under `refs/worktree` and a
 * rebase halted in it are not kept; taking the changes writes their
 * files into the repository's own object store, a linked tree's
 * store included; and on a cloud room the room's git reads no
 * repository that has no files of its own (`../carry/room-git.ts`),
 * so a folder holding one stays aside there.
 */

import { createHash } from "node:crypto";
import { closeSync, fsyncSync, lstatSync, openSync, readSync } from "node:fs";
import { join } from "node:path";
import type { Exec, ExecResult } from "../../core/exec/index.ts";
import { oneLine } from "../../mesh/one-line.ts";
import { patchChanges } from "../carry/changes.ts";
import type { DoorOpen } from "./lane-aside-door.ts";
import { gitSaid } from "./lane-capture.ts";

/** How long nothing takes a keep, from the later of its making and its folder's going. */
export const KEPT_FOR_MS = 30 * 24 * 60 * 60 * 1000;

/** The most bytes a repository's changed and never-added files may hold to be kept as a patch. */
export const PATCH_MOST = 256 * 1024 * 1024;

/** The tree git knows with nothing in it, which a repository with no commit is told against. */
const EMPTY_TREE = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

/** A file of a keep, by its name there, its sum and its bytes. */
export interface KeptFile {
	readonly file: string;
	readonly sha256: string;
	readonly bytes: number;
}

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
	/** Each entry of its stash by its commit, the newest first, all in the bundle. */
	readonly stashes: readonly string[];
	readonly bundle?: KeptFile;
	/** Its uncommitted changes, the paths git reads in them and what they are told against. */
	readonly patch?: KeptFile & {
		readonly paths: number;
		readonly against: string;
	};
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
}

/** The sum and bytes of the file `name` in `into`, read back from the disk and flushed to it. */
function keptFile(into: string, name: string): KeptFile {
	const hash = createHash("sha256");
	const part = Buffer.alloc(1024 * 1024);
	const fd = openSync(join(into, name), "r");
	let bytes = 0;
	try {
		fsyncSync(fd);
		for (let read = readSync(fd, part); read > 0; read = readSync(fd, part)) {
			hash.update(part.subarray(0, read));
			bytes += read;
		}
	} finally {
		closeSync(fd);
	}
	return { file: name, sha256: hash.digest("hex"), bytes };
}

/** Why the file `kept` names in `at` is not the one its keep wrote, or nothing. */
export function fileUnlike(at: string, kept: KeptFile): string | undefined {
	try {
		const now = keptFile(at, kept.file);
		return now.sha256 === kept.sha256 && now.bytes === kept.bytes
			? undefined
			: `${join(at, kept.file)} is no longer the ${kept.bytes} bytes its keep wrote`;
	} catch (error) {
		return `${join(at, kept.file)} doesn't read back (${oneLine(String(error))})`;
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
 * bundle and its changes as a patch, leaving out each repository
 * `inner` names within it, each read back. Answers what was kept,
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
	const { exec, inNone, into } = asked;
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
		...(door.linked ? [] : ["--branches", "--tags"]),
		...(head === undefined ? [] : ["HEAD"]),
		...(stash === undefined ? [] : ["refs/stash"]),
	];
	const unheld = [...tips, ...stashes.slice(1), "--not", "--remotes"];
	let commits = 0;
	if (tips.length > 0) {
		const counted = await git("rev-list", "--count", ...unheld);
		if (counted.code !== 0 || !/^\d+$/.test(counted.stdout.trim())) {
			return failed(
				"couldn't have its commits no remote holds counted",
				counted,
			);
		}
		commits = Number(counted.stdout);
	}
	let bundle: KeptFile | undefined;
	let heads: string[] = [];
	if (commits > 0) {
		const file = `${name}.bundle`;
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
		bundle = keptFile(into, file);
	}
	let patch: KeptRepository["patch"];
	const changed = door.bare
		? undefined
		: await git("status", "--porcelain", "-z", "--untracked-files=all");
	if (changed !== undefined && changed.code !== 0) {
		return failed("couldn't be asked for its uncommitted changes", changed);
	}
	if (changed !== undefined && changed.stdout !== "") {
		const bytes = changedBytes(at, changed.stdout);
		if (bytes > PATCH_MOST) {
			return {
				why: `the repository at ${at} holds ${bytes} bytes in files changed or never added, more than the ${PATCH_MOST} a keep takes as a patch`,
			};
		}
		const against = head === undefined ? EMPTY_TREE : "HEAD";
		const patched = await patchChanges(exec, at, into, name, inner, against);
		if (patched.kind === "refused") {
			return {
				why: `the repository at ${at} wouldn't give its uncommitted changes (${oneLine(patched.reason)})`,
			};
		}
		if (patched.kind === "patched") {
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
	if (bundle === undefined && patch === undefined) return undefined;
	return {
		path: rel,
		...(door.linked ? { store: door.store } : {}),
		...(head === undefined ? {} : { head }),
		...(branch === undefined ? {} : { branch }),
		...(origin === undefined ? {} : { origin }),
		commits,
		heads,
		stashes,
		...(bundle === undefined ? {} : { bundle }),
		...(patch === undefined ? {} : { patch }),
	};
}
