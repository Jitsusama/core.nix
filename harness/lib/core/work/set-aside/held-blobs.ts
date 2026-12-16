/**
 * Whether the repository a tree was cut from holds a file's blob, read
 * from the repository's own files with no git run.
 *
 * A tree set aside whole is one git won't run in, so nothing may ask
 * git what it holds. What a checkout wrote can still be told: git
 * names a file's content by the SHA-1 of `blob <length>\0` and its
 * bytes, and keeps each object either loose, at `objects/ab/cdef…`, or
 * in a pack, whose `.idx` lists every name it holds in order. A file
 * whose name is found either way is one the repository can write
 * again.
 *
 * Held means the object is there, not that a branch reaches it: that
 * would take a walk of refs, commits and packs, which is git itself.
 * It is enough beside the rule it serves (`checkout-read.ts`): only a
 * file written in its checkout's minutes is asked about, and what a
 * checkout writes is what its commit holds. A commit made later on a
 * tree's detached head, which git prunes once the tree's entry is
 * gone, wrote its files later too, and those are moved out unasked.
 *
 * The tree's `.git-was` names the repository, and whatever ran in the
 * tree could have written it, so every file read through it is opened
 * without waiting and only once it proves plain, and nothing it names
 * is ever written or removed. A repository named falsely can only make
 * a file of the tree's own read as a checkout's, and whoever wrote the
 * name could already write the file.
 *
 * A repository that is gone is told from one that stands and couldn't
 * be read: by the first a tree's dates are all it has, and by the
 * second the tree stays, since an error of the disk's is no word that
 * nothing holds its files.
 *
 * Known wrong: a repository that names its objects by SHA-256, and a
 * pack index of the first version, which git stopped writing in 2008,
 * are read as holding nothing; a file a filter rewrote on its way out,
 * as LFS and line-ending settings do, has other bytes than its blob
 * and reads as held by none; a loose object is believed by its name
 * and its having any length, and a pack by its index standing beside
 * it, neither read to its end; and a file changed and then staged or
 * committed within its checkout's minutes is held, though where no
 * branch reaches it only the repository's own pruning keeps it.
 */

import { createHash } from "node:crypto";
import {
	closeSync,
	constants,
	fstatSync,
	lstatSync,
	openSync,
	readdirSync,
	readlinkSync,
	readSync,
	statSync,
} from "node:fs";
import { basename, dirname, isAbsolute, join, resolve } from "node:path";
import { readPlain, readPlainSaying } from "../plain-file.ts";
import { oneLine } from "../stranded.ts";
import { SWEEP_NUMBERS } from "../sweep-numbers.ts";

/** How long git's name for an object is, in bytes, where it is a SHA-1. */
const NAME_BYTES = 20;

/** Where a pack index's table of counts by first byte begins. */
const FANOUT_AT = 8;

/** Where its names begin: past the header and 256 counts of four bytes. */
const NAMES_AT = FANOUT_AT + 256 * 4;

/** The four bytes a pack index of the second version opens with. */
const IDX_MAGIC = 0xff744f63;

/** The most folders of objects one repository is read through. */
const STORES_MOST = 8;

/** The most of a repository's config or list of alternates that is read. */
const SETTINGS_LIMIT = 1024 * 1024;

/** Opens a file to read, never through a link nor waiting on a pipe. */
const READ = constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK;

/** How much of a file is hashed at a time. */
const CHUNK = 1024 * 1024;

/** A repository's objects, as far as asking whether it holds one needs. */
export interface HeldBlobs {
	/** Whether the repository holds the object git names `name`. */
	holds(name: Buffer): boolean;
	/** Let go of the pack indexes held open. */
	close(): void;
}

/**
 * A repository that stands and couldn't be read just now, and why:
 * not one that is gone, so nothing may go by its dates alone.
 */
export interface Unread {
	unread: string;
}

/** Whether a failed look says nothing stands there, as against one that couldn't be made. */
function nothingThere(error: unknown): boolean {
	const code = error instanceof Error && "code" in error ? error.code : "";
	return code === "ENOENT" || code === "ENOTDIR";
}

/** One pack's index, held open. */
interface PackIndex {
	readonly fd: number;
	/** How many names begin with a byte no greater than each. */
	readonly upTo: Uint32Array;
}

/**
 * The git folder the `.git` file kept at `gitWas` names, or nothing
 * where it is no plain file saying one by a whole path.
 */
export function namedGitDir(gitWas: string): string | undefined {
	const said = /^gitdir: (.+)$/m.exec(readPlain(gitWas) ?? "")?.[1]?.trim();
	return said !== undefined && isAbsolute(said) ? said : undefined;
}

/**
 * The folder a worktree's git folder shares with its repository: the
 * one its `commondir` names, or, where the folder is gone, the one two
 * levels above an entry under `worktrees`, and else the folder itself.
 */
function sharedGitDir(gitDir: string): string {
	const said = readPlain(join(gitDir, "commondir"))?.trim();
	if (said !== undefined && said !== "") return resolve(gitDir, said);
	const entries = dirname(gitDir);
	return basename(entries) === "worktrees" ? dirname(entries) : gitDir;
}

/**
 * Whether a folder stands at `path`, by whatever road leads there.
 * Throws where the look itself fails, as on a disk that gives errors:
 * that is no word that the folder is gone.
 */
function isFolder(path: string): boolean {
	try {
		return statSync(path).isDirectory();
	} catch (error) {
		if (nothingThere(error)) return false;
		throw error;
	}
}

/** The text of a settings file of git's, or nothing where none reads. */
function settings(path: string): string | undefined {
	const read = readPlainSaying(path, SETTINGS_LIMIT);
	return read.kind === "plain" ? read.text : undefined;
}

/**
 * Every folder of objects the repository at `shared` reads from: its
 * own and those its alternates name, a few levels deep.
 */
function objectFolders(shared: string): string[] {
	const found: string[] = [];
	const waiting = [join(shared, "objects")];
	while (waiting.length > 0 && found.length < STORES_MOST) {
		const folder = waiting.shift() ?? "";
		if (found.includes(folder) || !isFolder(folder)) continue;
		found.push(folder);
		const others = settings(join(folder, "info", "alternates")) ?? "";
		for (const line of others.split("\n")) {
			const named = line.trim();
			if (named === "" || named.startsWith("#")) continue;
			waiting.push(resolve(folder, named));
		}
	}
	return found;
}

/** What stands at `path`, itself and no link's end, or nothing where nothing does. */
function seenAt(path: string) {
	try {
		return lstatSync(path);
	} catch (error) {
		if (nothingThere(error)) return undefined;
		throw error;
	}
}

/**
 * The index at `path` held open, or nothing where it is no index this
 * reads: gone, without its pack, of another version, or cut short.
 * Throws where it couldn't be opened or read at all.
 */
function openIndex(path: string): PackIndex | undefined {
	let fd: number | undefined;
	try {
		if (!seenAt(path)?.isFile()) return undefined;
		// An index left without its pack, as a repack that stopped leaves
		// one, lists names the repository can't write again.
		if (!seenAt(path.replace(/\.idx$/, ".pack"))?.isFile()) return undefined;
		fd = openSync(path, READ);
		const head = Buffer.alloc(NAMES_AT);
		if (readSync(fd, head, 0, NAMES_AT, 0) !== NAMES_AT) return undefined;
		if (head.readUInt32BE(0) !== IDX_MAGIC || head.readUInt32BE(4) !== 2) {
			return undefined;
		}
		const upTo = new Uint32Array(256);
		for (let byte = 0; byte < 256; byte++) {
			upTo[byte] = head.readUInt32BE(FANOUT_AT + byte * 4);
		}
		// One that ends before its names do would be read past its end.
		const names = (upTo[255] ?? 0) * NAME_BYTES;
		if (fstatSync(fd).size < NAMES_AT + names) return undefined;
		const index = { fd, upTo };
		fd = undefined;
		return index;
	} finally {
		if (fd !== undefined) closeSync(fd);
	}
}

/** Whether the pack `index` lists `name`, by halving the names that share its first byte. */
function listed(index: PackIndex, name: Buffer): boolean {
	const first = name[0] ?? 0;
	let low = first === 0 ? 0 : (index.upTo[first - 1] ?? 0);
	let high = index.upTo[first] ?? 0;
	const at = Buffer.alloc(NAME_BYTES);
	while (low < high) {
		const middle = Math.floor((low + high) / 2);
		const read = readSync(
			index.fd,
			at,
			0,
			NAME_BYTES,
			NAMES_AT + middle * NAME_BYTES,
		);
		if (read !== NAME_BYTES) return false;
		const order = at.compare(name);
		if (order === 0) return true;
		if (order < 0) low = middle + 1;
		else high = middle;
	}
	return false;
}

/**
 * Whether a loose object named `name` stands in `folder`, holding
 * anything: a disk that filled as git wrote one leaves it empty.
 */
function loose(folder: string, name: Buffer): boolean {
	const hex = name.toString("hex");
	try {
		const seen = lstatSync(join(folder, hex.slice(0, 2), hex.slice(2)));
		return seen.isFile() && seen.size > 0;
	} catch {
		// No such object here.
		return false;
	}
}

/**
 * The objects of the repository the `.git` file kept at `gitWas`
 * names. Nothing where no folder of objects stands there, or the
 * repository says it names them by anything but SHA-1: its dates are
 * then all a tree has. Where one stands and couldn't be read, by a
 * disk's error, a folder closed to this account or more pack indexes
 * than `mostIndexes`, that is said, and is no leave to go by dates.
 */
export function heldBlobsOf(
	gitWas: string,
	mostIndexes: number = SWEEP_NUMBERS.packIndexesRead,
): HeldBlobs | Unread | undefined {
	const gitDir = namedGitDir(gitWas);
	if (gitDir === undefined) return undefined;
	const indexes: PackIndex[] = [];
	const close = () => {
		for (const index of indexes.splice(0)) closeSync(index.fd);
	};
	let folders: string[];
	try {
		const shared = sharedGitDir(gitDir);
		if (
			/^\s*objectformat\s*=\s*(?!sha1\b)/im.test(
				settings(join(shared, "config")) ?? "",
			)
		) {
			return undefined;
		}
		folders = objectFolders(shared);
		if (folders.length === 0) return undefined;
		for (const folder of folders) {
			let names: string[];
			try {
				names = readdirSync(join(folder, "pack"));
			} catch (error) {
				// A repository with no pack yet keeps every object loose.
				if (nothingThere(error)) continue;
				throw error;
			}
			for (const name of names) {
				if (!name.endsWith(".idx")) continue;
				if (indexes.length === mostIndexes) {
					throw new Error(
						`it holds more pack indexes than a take reads, ${mostIndexes}`,
					);
				}
				const index = openIndex(join(folder, "pack", name));
				if (index !== undefined) indexes.push(index);
			}
		}
	} catch (error) {
		close();
		return {
			unread: oneLine(error instanceof Error ? error.message : String(error)),
		};
	}
	return {
		holds: (name) =>
			name.length === NAME_BYTES &&
			(folders.some((folder) => loose(folder, name)) ||
				indexes.some((index) => listed(index, name))),
		close,
	};
}

/** Git's name for a blob of `length` bytes, once `fed` its bytes. */
function blobHash(length: number) {
	return createHash("sha1").update(`blob ${length}\0`);
}

/** Git's name for some content, and how many bytes were read for it. */
export interface BlobName {
	name: Buffer;
	bytes: number;
}

/**
 * Git's name for the content of the file or link at `path`, as a
 * checkout of it would have been written from: a file's bytes, or the
 * path a link names. Nothing for anything else, for a file that
 * changed length while it was read, for one that can't be read, and
 * for one longer than `mostBytes`, which is not read at all: whatever
 * ran in a tree can make a sparse file claim any length, and one read
 * whole would hold the thread for as long as it claimed.
 */
export function blobName(
	path: string,
	mostBytes: number,
): BlobName | undefined {
	let fd: number | undefined;
	try {
		const seen = lstatSync(path);
		if (seen.isSymbolicLink()) {
			const named = Buffer.from(readlinkSync(path, "buffer"));
			return {
				name: blobHash(named.length).update(named).digest(),
				bytes: named.length,
			};
		}
		if (!seen.isFile()) return undefined;
		fd = openSync(path, READ);
		const length = fstatSync(fd).size;
		if (length > mostBytes) return undefined;
		const hash = blobHash(length);
		const chunk = Buffer.alloc(Math.min(CHUNK, Math.max(length, 1)));
		let read = 0;
		for (;;) {
			const got = readSync(fd, chunk, 0, chunk.length, read);
			if (got === 0) break;
			hash.update(chunk.subarray(0, got));
			read += got;
			// Grown since it was opened: no name of the length it had, and
			// one still being written is never chased to its end.
			if (read > length) return undefined;
		}
		return read === length ? { name: hash.digest(), bytes: read } : undefined;
	} catch {
		// Unread, so nothing can be shown to hold it.
		return undefined;
	} finally {
		if (fd !== undefined) closeSync(fd);
	}
}
