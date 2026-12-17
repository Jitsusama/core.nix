/**
 * A file's parse kept while the file is the one it was read from, read
 * on the thread or off it.
 *
 * A file published by a rename has a new inode, and one written in
 * place a new mtime or size, so the three together say a change. A file
 * gone is forgotten, so what is kept never outlives what it was read
 * from. What `read` makes of an unreadable file is kept as well, so a
 * torn file is read again only once it changes. Unlike `parsedFiles`
 * (lib/internal/quest/documents/parsed-file.ts), these files are small and their
 * caller says when to forget the rest, so the map is the caller's.
 *
 * A stamp moves when the file's time alone does, as when a node vouches
 * for a far session by touching its presence. So where the inode and
 * size held, a read is handed what the file read as before: one that
 * knows the words for the ones it parsed then answers that parse
 * (reread.ts). A file renamed in or of another size is read anew.
 */

import { statSync } from "node:fs";
import { stat } from "node:fs/promises";

/** A file's parse, and the file it came from, by its stat. */
export interface Stamped<T> {
	readonly stamp: string;
	readonly value: T | undefined;
}

/** What says a file is the one it was: its inode, mtime and size. */
export function stampOf(of: {
	readonly ino: number;
	readonly mtimeMs: number;
	readonly size: number;
}): string {
	return `${of.ino}:${of.mtimeMs}:${of.size}`;
}

/** Whether two stamps are of one file at one size, so only its time moved. */
function timeAlone(was: string, now: string): boolean {
	const [inode, , size] = was.split(":");
	const [inodeNow, , sizeNow] = now.split(":");
	return inode === inodeNow && size === sizeNow;
}

/** What a kept file read as, for a read to weigh, where only its time moved since. */
function readAs<T>(was: Stamped<T> | undefined, stamp: string): T | undefined {
	return was !== undefined && timeAlone(was.stamp, stamp)
		? was.value
		: undefined;
}

/**
 * The stamp of the file at `path`, or nothing once it is gone or is
 * not this account's to stat.
 */
export function stampAt(path: string): string | undefined {
	try {
		return stampOf(statSync(path));
	} catch {
		// Gone, or not ours to stat: no file to say which it is.
		return undefined;
	}
}

/**
 * The file at `path` as `read` parses it, kept in `kept` while its stamp
 * stays as it was; a file gone is forgotten. `read` is handed what the
 * file read as before, where only its time has moved since.
 */
export function readStamped<T>(
	kept: Map<string, Stamped<T>>,
	path: string,
	read: (path: string, was?: T) => T | undefined,
): T | undefined {
	let stamp: string;
	try {
		stamp = stampOf(statSync(path));
	} catch {
		// Gone since it was listed, or never there: nothing to read.
		kept.delete(path);
		return undefined;
	}
	const was = kept.get(path);
	if (was?.stamp === stamp) return was.value;
	const value = read(path, readAs(was, stamp));
	kept.set(path, { stamp, value });
	return value;
}

/** The file at `path` as `readStamped` keeps it, read off the thread. */
export async function readStampedOff<T>(
	kept: Map<string, Stamped<T>>,
	path: string,
	read: (path: string, was?: T) => Promise<T | undefined>,
): Promise<T | undefined> {
	let stamp: string;
	try {
		stamp = stampOf(await stat(path));
	} catch {
		// Gone since it was listed, or never there: nothing to read.
		kept.delete(path);
		return undefined;
	}
	const was = kept.get(path);
	if (was?.stamp === stamp) return was.value;
	const value = await read(path, readAs(was, stamp));
	kept.set(path, { stamp, value });
	return value;
}
