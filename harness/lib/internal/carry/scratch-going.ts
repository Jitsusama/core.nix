/**
 * The entries of a scratch that go with a carry, and which of them
 * stay where an archive's bytes run out.
 *
 * A walk gathers them (scratch-packed.ts) and an archive, or its
 * parts (scratch-parts-packed.ts), is written from them.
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

/** The bytes `going` takes of an archive: its header, and a file's blocks. */
export function blocksOf(going: Going): number {
	return BLOCK + going.size + paddingAfter(going.size);
}

/**
 * `going` less its largest files, the largest first, until what is
 * left fits the archive's bytes; each left out is named in `stayed`.
 */
export function withinBytes(
	going: readonly Going[],
	stayed: Stayed[],
	bounds: Bounds,
): Going[] {
	let total = going.reduce((sum, one) => sum + blocksOf(one), 2 * BLOCK);
	const largest = going
		.filter((one) => !one.folder && one.list === undefined)
		.sort((a, b) => b.size - a.size);
	const out = new Set<Going>();
	for (const one of largest) {
		if (total <= bounds.archiveBytes) break;
		out.add(one);
		total -= blocksOf(one);
		stayed.push({ path: saidAt(one), why: WHY.pastBytes(bounds) });
	}
	return going.filter((one) => !out.has(one));
}
