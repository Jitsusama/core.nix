/**
 * A session's trees named ahead of a carry: what the machine it runs
 * on says of each tree it holds, beside a pass of its scratch
 * (scratch-ahead.ts), so the machine it would land on cuts them
 * before any carry is ordered.
 *
 * On 18 December 2026 a session holding twenty trees of a repository
 * of 22,000 files moved between two cloud machines in 31 seconds, of
 * which its arrival made the trees in 12.6: each cut and given its
 * files in turn, 0.58 to 0.75 seconds a tree. A tree that already
 * stands where it lands is only given its commits and its changes.
 * So where a landing is named ahead, each tree is named to it with
 * what an arrival needs to cut one: where it lies within home, its
 * origin, the branch it is on, and the commits its head stands on
 * that a remote holds, which are what its bundle will leave out. The
 * landing fetches those and cuts the tree at the first of them
 * (trees-ahead-cut.ts), and the carry, when it comes, brings the
 * tree's own commits and changes as it always has.
 *
 * A tree named ahead says no head, bundle or patch: its session
 * still works in it. What it says is a done file's word of a tree
 * with those left out, so it is judged as one is, and by the same
 * judge. It can't say that the tree stands sparse, so whoever
 * names a session's trees leaves a sparse one out; one named all
 * the same is cut with every file of its commit, and its arrival
 * takes that tree out and makes its own (trees-ahead-mark.ts).
 *
 * The names lie in the ahead file, which a node reads whole to four
 * mebibytes and a share carries only while small, so they are held
 * to a count and to their bytes in all, and a session past either
 * has its first trees named and the rest cut as it lands.
 */

import { flagIn, type HandedTree, helperIn, isHandedTree } from "./handover.ts";

/** One tree named ahead: a done file's word of it, less what only a carry knows. */
export type AheadTree = Pick<
	HandedTree,
	"path" | "origin" | "branch" | "needs"
>;

/** The most trees of a session that are named ahead, and cut ahead. */
export const AHEAD_TREES_MOST = 64;

/** How many entries of an ahead file's trees are looked at for those that hold up. */
const LOOKED_MOST = 4 * AHEAD_TREES_MOST;

/** The most commits a tree named ahead stands on. */
const NEEDS_MOST = 16;

/** The most bytes the names of a session's trees take in its ahead file. */
const NAMED_BYTES_MOST = 64 * 1024;

/**
 * `tree` as a done file would say it, standing at the first commit
 * it needs, which is where a landing cuts it.
 */
export function asHanded(tree: AheadTree): HandedTree {
	const [first] = tree.needs;
	return { ...tree, head: first?.commit ?? "" };
}

/**
 * Whether `value` holds up as a tree named ahead: a done file's
 * tree in every name it gives, standing on a commit and on no more
 * than a landing fetches, with nothing git could read as a flag or
 * as a program to start.
 */
function isAheadTree(value: unknown): value is AheadTree {
	if (typeof value !== "object" || value === null) return false;
	const { needs } = value as { readonly needs?: unknown };
	if (!Array.isArray(needs)) return false;
	if (needs.length === 0 || needs.length > NEEDS_MOST) return false;
	const [first] = needs as readonly { readonly commit?: unknown }[];
	const handed = { ...value, head: first?.commit };
	return (
		isHandedTree(handed) &&
		flagIn(handed) === undefined &&
		helperIn(handed) === undefined
	);
}

/**
 * Those of `trees` an ahead file names, each by the four things a
 * landing reads: the first {@link AHEAD_TREES_MOST} that hold up,
 * for as long as their bytes stay within what the file gives them.
 */
export function treesAheadSaid(
	trees: readonly AheadTree[],
): readonly AheadTree[] {
	const said: AheadTree[] = [];
	let bytes = 0;
	for (const tree of trees) {
		if (said.length === AHEAD_TREES_MOST) break;
		if (!isAheadTree(tree)) continue;
		const { path, origin, branch, needs } = tree;
		const one = { path, origin, branch, needs };
		bytes += Buffer.byteLength(JSON.stringify(one));
		if (bytes > NAMED_BYTES_MOST) break;
		said.push(one);
	}
	return said;
}

/**
 * The trees the ahead file `said`, read whole, names under `trees`:
 * each that holds up, the first {@link AHEAD_TREES_MOST} of them,
 * one for a path, looked for among the first {@link LOOKED_MOST}
 * entries alone. None where it names none, or where `trees` is no
 * list: a fenced command can write the file, so nothing in it turns
 * a pass away, and nothing in it is read past a bound.
 */
export function treesAheadIn(said: unknown): readonly AheadTree[] {
	if (typeof said !== "object" || said === null) return [];
	const { trees } = said as { readonly trees?: unknown };
	if (!Array.isArray(trees)) return [];
	const seen = new Set<string>();
	return treesAheadSaid(
		trees.slice(0, LOOKED_MOST).filter((tree): tree is AheadTree => {
			if (!isAheadTree(tree) || seen.has(tree.path)) return false;
			seen.add(tree.path);
			return true;
		}),
	);
}
