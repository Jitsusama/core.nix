/**
 * What a carry leaves of a scratch, weighed: the bytes of each path
 * that stays and is needed, and of a folder its entries.
 *
 * A done file named what stayed by its path and why, and said bytes
 * only of a folder left as made again. On 18 December 2026 a carry
 * packed 3.9 GB of a 14 GB scratch: a folder of 656,149 entries
 * stayed whole as one path, for its count of entries, and a 734 MB
 * `.git` in a snapshot as a hidden name. Both were needed, neither
 * said a size, and sixty-four small dot-names took every place a
 * done file names, so the session learnt it was 10 GB short by
 * listing its scratch where it landed.
 *
 * So once a packing's walk is done each needed path that stays is
 * weighed: a file by its length, a folder by the lengths of the
 * plain files under it, through no link, with how many entries it
 * holds. A record then names the heaviest first (scratch-goes.ts).
 *
 * Each folder is weighed on a count of its own, so one too large to
 * weigh costs the next nothing, and all of them within one time: a
 * carry's steps are timed, and a disk that answers cold may take
 * minutes over a folder of a million entries. A folder not weighed
 * says no bytes, which a record counts and names ahead of the rest.
 *
 * What it doesn't weigh: a link or anything that is no file or
 * folder, which hold nothing of their own; a path that names
 * nothing under the scratch or the hypha's folder apart, as a line
 * of the session's list that climbs out of it does; and what its
 * packing found made again, which the walk weighed as it met it
 * (scratch-packed.ts).
 */

import { lstat } from "node:fs/promises";
import { join } from "node:path";
import type { Stayed } from "./scratch-goes.ts";
import { bytesUnder } from "./scratch-tagged.ts";

/**
 * The most entries one folder that stays is weighed through: eight
 * times what a scratch in parts is walked on, so a folder that
 * stayed for its count of entries is still weighed.
 */
export const WEIGHED_STAYED_MOST = 4_000_000;

/**
 * How long one packing weighs what stays, from when its walk ended:
 * on 16 December 2026 a disk read warm answered for 500,000 entries
 * in about twelve seconds.
 */
export const WEIGHED_STAYED_FOR_MS = 30_000;

/** What weighing is held to; a test names its own. */
export interface WeighsWithin {
	/** The most entries one folder is weighed through. */
	readonly most?: number;
	/** The time all of it ends by, on `now`'s clock. */
	readonly until?: number;
	/** The clock, in milliseconds; this machine's unless a test names one. */
	readonly now?: () => number;
}

/** Where what stayed lies: the scratch, and the hypha's folder apart. */
export interface WeighedIn {
	readonly scratch: string;
	/** That folder as a record names it, where it was walked. */
	readonly apart?: string | undefined;
}

/**
 * Where `path`, as a record names it, lies on the disk: under the
 * scratch, or under the folder apart where it is named from the
 * root. Nothing where a name of it is empty or climbs, so nothing
 * is weighed outside both.
 */
function liesIn(place: WeighedIn, path: string): string | undefined {
	const apart = place.apart === undefined ? undefined : `${place.apart}/`;
	const under = apart !== undefined && path.startsWith(apart);
	const from = under ? path.slice(apart.length) : path;
	const plain = from
		.replace(/\/$/, "")
		.split("/")
		.every((name) => name !== "" && name !== "." && name !== "..");
	if (!plain) return undefined;
	return under ? path : join(place.scratch, path);
}

/**
 * `stayed` of what lies in `place`, each needed path that says no
 * bytes weighed where it can be: a file says its length, a folder
 * the bytes and entries under it. Files are weighed first, since
 * each costs one look, then folders in their order.
 */
export async function weighStayed(
	place: WeighedIn,
	stayed: readonly Stayed[],
	within: WeighsWithin = {},
): Promise<Stayed[]> {
	const now = within.now ?? Date.now;
	const until = within.until ?? now() + WEIGHED_STAYED_FOR_MS;
	const most = within.most ?? WEIGHED_STAYED_MOST;
	const weighed = [...stayed];
	const folders: [at: number, lies: string][] = [];
	for (const [at, one] of stayed.entries()) {
		if (one.needed === false || one.bytes !== undefined) continue;
		// The scratch itself, named where it is no folder, climbs by `.`.
		const lies = liesIn(place, one.path);
		if (lies === undefined) continue;
		const stood = await lstat(lies).catch(() => undefined);
		if (stood?.isFile()) weighed[at] = { ...one, bytes: stood.size };
		else if (stood?.isDirectory()) folders.push([at, lies]);
	}
	for (const [at, lies] of folders) {
		const one = stayed[at];
		if (one === undefined) continue;
		const room = { left: most, until, now };
		const bytes = await bytesUnder(lies, room);
		if (bytes === undefined) continue;
		weighed[at] = { ...one, bytes, entries: most - room.left };
	}
	return weighed;
}
