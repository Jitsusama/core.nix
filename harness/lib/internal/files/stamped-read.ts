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
 *
 * A file only ever laid whole, by a rename, is not read even for
 * that (mirrored-files.ts): with its inode, its size and its birth as
 * they were it is the very file that was read, which nothing wrote to
 * since, so what it read as is answered unread. An inode alone would
 * not say so, since a file system hands one on to a later file; its
 * birth with it does. Where a file system says no birth (0), or says
 * a file's ctime for it, which a touch moves, the file is read as
 * above. One that read as nothing is read again too: what failed may
 * have been the read, not the file.
 */

import { type Stats, statSync } from "node:fs";
import { stat } from "node:fs/promises";

/** A file's parse, and the file it came from, by its stat. */
export interface Stamped<T> {
	readonly stamp: string;
	readonly value: T | undefined;
	/** When its file was made, in milliseconds, as its stat said; 0 where it said none. */
	readonly born?: number;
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
 * Whether a kept file whose time alone moved was born when the file
 * `seen` was, by a file system that says so: the very file, then.
 */
function bornAs(was: Stamped<unknown> | undefined, seen: Stats): boolean {
	return seen.birthtimeMs > 0 && was?.born === seen.birthtimeMs;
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
 * file read as before, where only its time has moved since; and where
 * the file is `whole`, only ever laid by a rename, and is the file it
 * was, that is answered with no read.
 */
export function readStamped<T>(
	kept: Map<string, Stamped<T>>,
	path: string,
	read: (path: string, was?: T) => T | undefined,
	whole = false,
): T | undefined {
	let seen: Stats;
	try {
		seen = statSync(path);
	} catch {
		// Gone since it was listed, or never there: nothing to read.
		kept.delete(path);
		return undefined;
	}
	const stamp = stampOf(seen);
	const was = kept.get(path);
	if (was?.stamp === stamp) return was.value;
	const before = readAs(was, stamp);
	const unread = whole && before !== undefined && bornAs(was, seen);
	const value = unread ? before : read(path, before);
	kept.set(path, { stamp, value, born: seen.birthtimeMs });
	return value;
}

/** The file at `path` as `readStamped` keeps it, read off the thread. */
export async function readStampedOff<T>(
	kept: Map<string, Stamped<T>>,
	path: string,
	read: (path: string, was?: T) => Promise<T | undefined>,
	whole = false,
): Promise<T | undefined> {
	const seen = await stat(path).catch(() => undefined);
	if (seen === undefined) {
		// Gone since it was listed, or never there: nothing to read.
		kept.delete(path);
		return undefined;
	}
	const stamp = stampOf(seen);
	const was = kept.get(path);
	if (was?.stamp === stamp) return was.value;
	const before = readAs(was, stamp);
	const unread = whole && before !== undefined && bornAs(was, seen);
	const value = unread ? before : await read(path, before);
	kept.set(path, { stamp, value, born: seen.birthtimeMs });
	return value;
}
