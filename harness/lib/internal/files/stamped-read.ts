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
 *
 * A folder's files are weighed together by `readsStampedOff`, each
 * stat taken on the thread and only the reads sent off it: 391 stats
 * cost 5 ms of processor through the thread pool and half a
 * millisecond on the thread, and a read still under way for the file
 * as it stands is joined, not made again. On 18 December an idle pi
 * listing 391 presences twice a minute, 78 of them laid anew, spent
 * 17.4 processor seconds an hour with a stat a file sent to the pool
 * and each listing reading for itself, and 10.6 this way.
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

/** The file at `path` as a stat sees it, or nothing once it is gone or is not this account's to stat. */
function seenAt(path: string): Stats | undefined {
	try {
		return statSync(path);
	} catch {
		// Gone, or not ours to stat: no file to say which it is.
		return undefined;
	}
}

/**
 * The stamp of the file at `path`, or nothing once it is gone or is
 * not this account's to stat.
 */
export function stampAt(path: string): string | undefined {
	const seen = seenAt(path);
	return seen === undefined ? undefined : stampOf(seen);
}

/**
 * What a stat settles of the file at `path`: what it reads as, where
 * what is kept answers that with no read, or else what to read it by
 * and how to keep what it then reads as.
 */
type Settled<T> =
	| { readonly answer: T | undefined }
	| {
			/** The file's stamp as the stat saw it. */
			readonly stamp: string;
			/** What the file read as before, where only its time moved since. */
			readonly before: T | undefined;
			/** Keeps what the file reads as now, and answers it. */
			keep(value: T | undefined): T | undefined;
	  };

/**
 * The file at `path`, as a stat `seen` it, weighed against what `kept`
 * holds of it: forgotten where it is gone, answered as kept where its
 * stamp stands, or where it is `whole` and the very file it was, and
 * otherwise to be read.
 */
function settle<T>(
	kept: Map<string, Stamped<T>>,
	path: string,
	seen: Stats | undefined,
	whole: boolean,
): Settled<T> {
	if (seen === undefined) {
		// Gone since it was listed, or never there: nothing to read.
		kept.delete(path);
		return { answer: undefined };
	}
	const stamp = stampOf(seen);
	const was = kept.get(path);
	if (was?.stamp === stamp) return { answer: was.value };
	const before = readAs(was, stamp);
	// Its birth alone, so a read that waits holds no stat for as long.
	const born = seen.birthtimeMs;
	const keep = (value: T | undefined) => {
		kept.set(path, { stamp, value, born });
		return value;
	};
	return whole && before !== undefined && bornAs(was, seen)
		? { answer: keep(before) }
		: { stamp, before, keep };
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
	const settled = settle(kept, path, seenAt(path), whole);
	return "answer" in settled
		? settled.answer
		: settled.keep(read(path, settled.before));
}

/** A read off the thread under way: the stamp of the file it reads, and what it will read as. */
interface Reading<T> {
	readonly stamp: string;
	readonly value: Promise<T | undefined>;
}

/**
 * A reader of many files at once, each as `readStamped` keeps it and
 * in the order asked: every stat is taken on the thread, and only a
 * file to be read is sent off it. A read under way for a file at the
 * stamp it has now is joined: the file was at that stamp before the
 * read began and is at it still, so it is the file this ask saw.
 *
 * While its reads are awaited an ask holds what each file reads as and
 * nothing else of a file answered as kept: on a busy cloud room on 18
 * December a listing's reads took sixty milliseconds and a dozen
 * collections of the young, and what waited that long was moved to
 * where only a collection of the whole heap finds it.
 */
export function readsStampedOff<T>(
	kept: Map<string, Stamped<T>>,
	read: (path: string, was?: T) => Promise<T | undefined>,
	whole = false,
): (paths: readonly string[]) => Promise<(T | undefined)[]> {
	const reading = new Map<string, Reading<T>>();
	/** The read of `path` under way at `stamp`, or one begun now. */
	const readAt = (
		path: string,
		stamp: string,
		before: T | undefined,
		keep: (value: T | undefined) => T | undefined,
	): Promise<T | undefined> => {
		const under = reading.get(path);
		if (under?.stamp === stamp) return under.value;
		const value: Promise<T | undefined> = read(path, before)
			.then(keep)
			.finally(() => {
				if (reading.get(path)?.value === value) reading.delete(path);
			});
		reading.set(path, { stamp, value });
		return value;
	};
	return async (paths) => {
		// What each file reads as, a file being read filled in as it lands.
		const values: (T | undefined)[] = [];
		const landing: Promise<void>[] = [];
		for (const path of paths) {
			const one = settle(kept, path, seenAt(path), whole);
			if ("answer" in one) {
				values.push(one.answer);
				continue;
			}
			const at = values.push(undefined) - 1;
			landing.push(
				readAt(path, one.stamp, one.before, one.keep).then((landed) => {
					values[at] = landed;
				}),
			);
		}
		await Promise.all(landing);
		return values;
	};
}

/** The file at `path` as `readStamped` keeps it, read off the thread. */
export async function readStampedOff<T>(
	kept: Map<string, Stamped<T>>,
	path: string,
	read: (path: string, was?: T) => Promise<T | undefined>,
	whole = false,
): Promise<T | undefined> {
	const seen = await stat(path).catch(() => undefined);
	const settled = settle(kept, path, seen, whole);
	return "answer" in settled
		? settled.answer
		: settled.keep(await read(path, settled.before));
}
