/**
 * The entries of a scratch that go with a carry, the order they go
 * in, and which of them stay where an archive's bytes run out.
 *
 * A walk gathers them (scratch-packed.ts) and an archive, or its
 * parts (scratch-parts-packed.ts), is written from them in the order
 * said here. That order is what a machine with an older harness
 * relies on, and what keeps the quest's temporary folder from
 * costing a session its labs:
 *
 * - what a session's list took out of a folder left goes after all
 *   that needed no list, so a harness from before the list, which
 *   ends its laying at the first such path, lays all the rest;
 * - the quest's temporary folder goes after that, and where the
 *   archive's bytes run out its files are the first to stay, the
 *   largest first, before any file of the rest is;
 * - a path with a hidden name in it goes after all of those, since
 *   a harness from before such a name was laid ends its laying at
 *   the first; where the archive's bytes run out its files stay
 *   after the temporary folder's and before any file of the rest,
 *   so a tool's hidden cache keeps no file of a session's behind.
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
	/**
	 * Whether its session's list took it out of a folder left, or
	 * names it in the quest's temporary folder.
	 */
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

/** The quest's temporary folder, right in a scratch, in whatever case. */
const IN_TMP = /^tmp(\/|$)/i;

/** Whether `path` is the quest's temporary folder or lies in it. */
export const inTmp = (path: string): boolean => IN_TMP.test(path);

/** A path with a hidden name in it, at whatever depth. */
const HIDDEN = /(^|\/)\./;

/**
 * `going` less its largest files, until what is left fits the
 * archive's bytes: the temporary folder's first, then those under a
 * hidden name, but for those a list keeps, the largest first, and
 * only then the largest of the rest. Each left out is named in
 * `stayed`.
 */
export function withinBytes(
	going: readonly Going[],
	stayed: Stayed[],
	bounds: Bounds,
): Going[] {
	let total = going.reduce((sum, one) => sum + blocksOf(one), 2 * BLOCK);
	const first = (one: Going) => {
		if (one.kept === true) return 0;
		return inTmp(one.path) ? 2 : Number(HIDDEN.test(one.path));
	};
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
 * `within` in the order it is written: what needed no list, then
 * what a list took out of a folder left, then the quest's temporary
 * folder, then every path with a hidden name in it, each as the
 * walk met it.
 */
export function inOrder(within: readonly Going[]): Going[] {
	const rank = (one: Going) => {
		if (HIDDEN.test(one.path)) return 3;
		return inTmp(one.path) ? 2 : one.kept ? 1 : 0;
	};
	return [0, 1, 2, 3].flatMap((at) => within.filter((one) => rank(one) === at));
}
