/**
 * A folder of a scratch that a cache's tag marks, and how many bytes
 * a folder a carry leaves as made again holds.
 *
 * A tool that fills a folder with what it can make again writes a
 * file `CACHEDIR.TAG` there that opens with a fixed signature. Cargo
 * writes one in every folder it builds into, whatever the folder is
 * named, and on 16 December 2026 nine of the ten largest scratches
 * on the cloud machines were such folders, two of them under names
 * no rule knew (`target-mycelium`, `wt-target`): 68 GB a carry would
 * have named as needed. So a folder holding the tag stays as made
 * again (scratch-goes.ts), and the machine a scratch lands on lays
 * nothing of a folder an archive brings one in, from the tag on
 * (scratch-laid.ts).
 *
 * A tag is a session's word: a fenced command can write one into a
 * folder of real work, and that work then stays on a machine that is
 * turned down on a count it isn't part of. So each folder left as
 * made again is named with its bytes, for the session to be told.
 */

import { constants } from "node:fs";
import { lstat, open, opendir } from "node:fs/promises";
import { join } from "node:path";
import { errnoOf } from "../files/errno.ts";

/** The name of a cache's tag, in the folder it marks. */
export const TAG_NAME = "CACHEDIR.TAG";

/** What a tag opens with, as the cache tag's page says it. */
const SIGNATURE = Buffer.from(
	"Signature: 8a477f597d28d172789f06886806bc55",
	"latin1",
);

/** How much of a file says whether it opens as a tag. */
export const TAG_READ = SIGNATURE.length;

/** How a file is opened: no link followed, no pipe waited on. */
const READ_AS_FILE =
	constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK;

/** How many lstats of a folder's files are asked at once. */
const AT_ONCE = 64;

/** How many entries of one folder are listed between looks at the clock. */
const LISTED_BETWEEN = 1024;

/**
 * The most entries weighed over all the folders one packing leaves:
 * about twelve seconds of a disk's answers on 16 December 2026, read
 * warm.
 */
export const WEIGHED_MOST = 500_000;

/**
 * How long one packing weighs the folders it leaves: a disk that
 * answers cold may take far longer over as many entries, and a
 * carry's steps are timed.
 */
export const WEIGHED_FOR_MS = 20_000;

/** What a packing may still weigh: its entries, and until when. */
export interface Weighing {
	left: number;
	/** The time it weighs until, on `now`'s clock; none: no such end. */
	readonly until?: number;
	/** The clock, in milliseconds; this machine's unless a test names one. */
	readonly now?: () => number;
}

/** Whether `weighing`'s time is past. */
function isPast({ until, now = Date.now }: Weighing): boolean {
	return until !== undefined && now() > until;
}

/** Whether `held`, what a file of the tag's name holds, opens as a tag. */
export function opensAsTag(held: Buffer): boolean {
	return held.subarray(0, TAG_READ).equals(SIGNATURE);
}

/**
 * The first `most` bytes of the plain file at `file`, looked at
 * through no link, or nothing where none is there or it can't be
 * read.
 */
export async function openingOf(
	file: string,
	most: number,
): Promise<Buffer | undefined> {
	try {
		if (!(await lstat(file)).isFile()) return undefined;
		const handle = await open(file, READ_AS_FILE);
		try {
			if (!(await handle.stat()).isFile()) return undefined;
			const held = Buffer.alloc(most);
			const { bytesRead } = await handle.read(held, 0, most, 0);
			return held.subarray(0, bytesRead);
		} finally {
			await handle.close();
		}
	} catch {
		return undefined;
	}
}

/**
 * Whether the folder at `folder` holds a cache's tag: a plain file
 * of the tag's name, looked at through no link, that opens with the
 * signature. One that can't be read marks nothing.
 */
export async function isTagged(folder: string): Promise<boolean> {
	const held = await openingOf(join(folder, TAG_NAME), TAG_READ);
	return held !== undefined && opensAsTag(held);
}

/**
 * Nothing for a file gone since its folder was listed, as a build
 * still running leaves one; any other error ends the count.
 */
function noneWhereGone(error: unknown): undefined {
	if (errnoOf(error) !== "ENOENT") throw error;
	return undefined;
}

/** The lengths of the plain files at `files` in all, one gone since counting none. */
async function lengthsOf(files: readonly string[]): Promise<number> {
	const sizes = await Promise.all(
		files.map(async (file) => {
			const stood = await lstat(file).catch(noneWhereGone);
			return stood?.isFile() ? stood.size : 0;
		}),
	);
	return sizes.reduce((sum, size) => sum + size, 0);
}

/**
 * The bytes the plain files under `folder` hold, followed through no
 * link, or nothing where `weighing` has no entries or no time left
 * for it, or a folder in it can't be read: a count cut short would
 * say too few. It is the sum of the files' lengths by name, so a
 * file linked under two names, as cargo links what it builds, counts
 * twice, and a sparse one in full: it says no less than the disk.
 * A folder's files are looked at as it is listed, so one that holds
 * millions flat keeps no list of them, and the clock is asked
 * inside it.
 */
export async function bytesUnder(
	folder: string,
	weighing: Weighing,
): Promise<number | undefined> {
	let bytes = 0;
	const folders = [folder];
	try {
		for (let at = folders.pop(); at !== undefined; at = folders.pop()) {
			let files: string[] = [];
			if (isPast(weighing)) return undefined;
			for await (const entry of await opendir(at)) {
				weighing.left -= 1;
				if (weighing.left < 0) return undefined;
				const due = weighing.left % LISTED_BETWEEN === 0;
				if (due && isPast(weighing)) return undefined;
				if (entry.isDirectory()) folders.push(join(at, entry.name));
				else if (entry.isFile()) files.push(join(at, entry.name));
				if (files.length < AT_ONCE) continue;
				bytes += await lengthsOf(files);
				files = [];
			}
			if (isPast(weighing)) return undefined;
			bytes += await lengthsOf(files);
		}
	} catch {
		return undefined;
	}
	return bytes;
}
