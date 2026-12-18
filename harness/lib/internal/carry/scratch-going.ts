/**
 * The entries of a scratch that go with a carry, the order they go
 * in, and which of them stay where an archive's bytes run out.
 *
 * A walk gathers them (scratch-packed.ts) and an archive, or its
 * parts (scratch-parts-packed.ts), is written from them in the order
 * said here. That order is what a machine with an older harness
 * relies on, which ends its laying at the first path it doesn't
 * know to lay and keeps what it laid before it:
 *
 * - what a session's list took out of a folder left goes after all
 *   that needed no list, so a harness from before the list lays all
 *   the rest;
 * - a path with a hidden name in it goes after all of those, so a
 *   harness from before such a name was laid lays all the rest;
 *   where the archive's bytes run out its files are the first to
 *   stay, the largest first, but for those a list keeps, so a
 *   tool's hidden cache keeps no file of a session's own behind.
 */

import { type Bounds, type Stayed, WHY } from "./scratch-goes.ts";
import { BLOCK, paddingAfter } from "./scratch-tar.ts";

/** One entry that goes, and where it lies on the disk. */
export interface Going {
	readonly path: string;
	readonly at: string;
	readonly folder: boolean;
	readonly size: number;
	readonly modified: number;
	/** The quest's folder apart, where it was walked there. */
	readonly apart?: Apart;
	/** The session's list, as the walk read it: packed as it was read. */
	readonly list?: Buffer;
	/** Whether its session's list took it out of a folder left. */
	readonly kept?: boolean;
}

/** The quest's folder apart from its scratch, with entries to walk. */
export interface Apart {
	/** The folder, as the disk names it through no link. */
	readonly root: string;
	/** The folder as a record names it, which what stays is named under. */
	readonly named: string;
}

/** `one` as a record names it where it stays. */
export function saidAt(one: Going): string {
	return one.apart ? `${one.apart.named}/${one.path}` : one.path;
}

/**
 * The bytes the one archive of a scratch ends with: tar's two blocks
 * of nothing, and the block that holds the stamp of its packing.
 */
export const ONE_ENDS = 3 * BLOCK;

/** The bytes `going` takes of an archive: its header, and a file's blocks. */
export function blocksOf(going: Going): number {
	return BLOCK + going.size + paddingAfter(going.size);
}

/** A path with a hidden name in it, at whatever depth. */
const HIDDEN = /(^|\/)\./;

/**
 * `going` less its largest files, until what is left fits the
 * archive's bytes: those under a hidden name first, but for those a
 * list keeps, the largest first, and only then the largest of the
 * rest. Each left out is named in `stayed`.
 */
export function withinBytes(
	going: readonly Going[],
	stayed: Stayed[],
	bounds: Bounds,
): Going[] {
	let total = going.reduce((sum, one) => sum + blocksOf(one), ONE_ENDS);
	const first = (one: Going) =>
		Number(one.kept !== true && HIDDEN.test(one.path));
	const largest = going
		.filter((one) => !one.folder && one.list === undefined)
		.sort((a, b) => first(b) - first(a) || b.size - a.size);
	const out = new Set<Going>();
	for (const one of largest) {
		if (total <= bounds.archiveBytes) break;
		out.add(one);
		total -= blocksOf(one);
		stayed.push({ path: saidAt(one), why: WHY.pastBytes(bounds) });
	}
	return going.filter((one) => !out.has(one));
}

/**
 * The bytes of a file that was to go and stays, as its walk read
 * them, for a record to name it by; nothing of a folder, whose own
 * entry holds none.
 */
export function sizeOf(one: Going): { readonly bytes?: number } {
	return one.folder ? {} : { bytes: one.size };
}

/**
 * `within` in the order it is written: what needed no list, then
 * what a list took out of a folder left, then every path with a
 * hidden name in it, each as the walk met it.
 */
export function inOrder(within: readonly Going[]): Going[] {
	const rank = (one: Going) => {
		if (HIDDEN.test(one.path)) return 2;
		return one.kept ? 1 : 0;
	};
	return [0, 1, 2].flatMap((at) => within.filter((one) => rank(one) === at));
}
