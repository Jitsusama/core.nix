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
 * weigh costs the next nothing, and all of it within one time: a
 * carry's steps are timed, and a disk that answers cold may take
 * minutes over a folder of a million entries. Each folder first has
 * its share of the time left, and one too slow for that is weighed
 * again once the rest are, in what time is left then: a folder of a
 * million entries ahead of a small one doesn't leave it unweighed.
 * A folder not weighed is marked so, which a record counts and
 * names ahead of the rest; a file the time ran out before says no
 * bytes and is counted nowhere, so the bytes a record sums are the
 * least that stayed.
 *
 * A path is weighed only where the disk has it under the scratch
 * or the hypha's folder apart through no link, asked before it is
 * weighed and after: a fenced command can write the session's list
 * and put a link where a folder stood, a carry reads as the account,
 * and a weight said of a path outside would tell the fence what
 * lies there. A folder swapped for a link under one being weighed is
 * still followed, for as long as that folder is read, as it was for
 * a folder weighed as made again.
 *
 * What it doesn't weigh: a link or anything that is no file or
 * folder, which hold nothing of their own; a path that names
 * nothing under the scratch or the hypha's folder apart, as a line
 * of the session's list that climbs out of it does; the harness's
 * own folder of parts where it holds something else, since the
 * parts in it are no session's (scratch-bulk.ts), which is marked
 * not weighed; and what its packing found made again, which the
 * walk weighed as it met it (scratch-packed.ts). What it doesn't
 * tell apart: a needed folder's bytes are all it holds, so a
 * checkout that stays says its build output with it.
 */

import { lstat, realpath } from "node:fs/promises";
import { join } from "node:path";
import { WHY_OTHERS } from "./scratch-bulk.ts";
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

/** The scratch and the folder apart, each as the disk names it through no link. */
interface Roots {
	readonly scratch: string | undefined;
	readonly apart: string | undefined;
}

/** `folder` as the disk names it through no link; nothing where it isn't there. */
const realOf = (folder: string | undefined) =>
	folder === undefined ? undefined : realpath(folder).catch(() => undefined);

/** Whether the disk has `lies` under that very name, through no link. */
async function isThere(lies: string): Promise<boolean> {
	return (await realOf(lies)) === lies;
}

/**
 * Where `path`, as a record names it, would lie on the disk: under
 * the scratch, or under the folder apart where it is named from the
 * root. Nothing where a name of it is empty or climbs, so nothing
 * is weighed outside both by how a path is spelled.
 */
function liesIn(
	place: WeighedIn,
	roots: Roots,
	path: string,
): string | undefined {
	const apart = place.apart === undefined ? undefined : `${place.apart}/`;
	const under = apart !== undefined && path.startsWith(apart);
	const root = under ? roots.apart : roots.scratch;
	const names = (under ? path.slice(apart.length) : path)
		.replace(/\/$/, "")
		.split("/");
	const plain = names.every(
		(name) => name !== "" && name !== "." && name !== "..",
	);
	return root === undefined || !plain ? undefined : join(root, ...names);
}

/** A folder that stayed, where it stands in `stayed` and where it lies. */
interface Folder {
	readonly at: number;
	readonly one: Stayed;
	readonly lies: string;
}

/**
 * `folder` with the bytes and entries under it, or nothing where
 * `room` has no entries or no time for it, it can't be read, or it
 * no longer lies where it did.
 */
async function weighedIn(
	folder: Folder,
	room: { left: number; readonly until: number; readonly now: () => number },
): Promise<Stayed | undefined> {
	const most = room.left;
	const bytes = await bytesUnder(folder.lies, room);
	if (bytes === undefined || !(await isThere(folder.lies))) return undefined;
	return { ...folder.one, bytes, entries: most - room.left };
}

/**
 * `stayed` of what lies in `place`, each needed path that says no
 * bytes weighed where it can be: a file says its length, a folder
 * the bytes and entries under it, and a folder that couldn't be
 * weighed is marked. Files are weighed first, since each costs one
 * look, then folders in their order.
 */
export async function weighStayed(
	place: WeighedIn,
	stayed: readonly Stayed[],
	within: WeighsWithin = {},
): Promise<Stayed[]> {
	const now = within.now ?? Date.now;
	const until = within.until ?? now() + WEIGHED_STAYED_FOR_MS;
	const most = within.most ?? WEIGHED_STAYED_MOST;
	const roots = {
		scratch: await realOf(place.scratch),
		apart: await realOf(place.apart),
	};
	const weighed = [...stayed];
	const unweighed = (at: number, one: Stayed) => {
		weighed[at] = { ...one, unweighed: true };
	};
	const folders: Folder[] = [];
	for (const [at, one] of stayed.entries()) {
		if (one.needed === false || one.bytes !== undefined) continue;
		// The scratch itself, named where it is no folder, climbs by `.`.
		const lies = liesIn(place, roots, one.path);
		if (lies === undefined) continue;
		if (now() > until || one.why === WHY_OTHERS) {
			if (one.path.endsWith("/")) unweighed(at, one);
			continue;
		}
		if (!(await isThere(lies))) continue;
		const stood = await lstat(lies).catch(() => undefined);
		if (stood?.isFile()) weighed[at] = { ...one, bytes: stood.size };
		else if (stood?.isDirectory()) folders.push({ at, one, lies });
	}
	const slow: Folder[] = [];
	for (const [nth, folder] of folders.entries()) {
		const from = now();
		const share = from + (until - from) / (folders.length - nth);
		const room = { left: most, until: Math.min(share, until), now };
		const one = await weighedIn(folder, room);
		if (one !== undefined) weighed[folder.at] = one;
		// Out of its share, not of entries: it has what time the rest leave.
		else if (room.left >= 0 && now() > room.until) slow.push(folder);
		else unweighed(folder.at, folder.one);
	}
	for (const folder of slow) {
		const one = await weighedIn(folder, { left: most, until, now });
		if (one === undefined) unweighed(folder.at, folder.one);
		else weighed[folder.at] = one;
	}
	return weighed;
}
