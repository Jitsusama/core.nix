/**
 * Where a quest's tree is, as seen from the machine reading the quest.
 *
 * A quest shared between machines (mycelium's share) lists every
 * machine's trees in one README, each path written for the machine
 * that reads it. A tree cut on the Linux desktop then reads, on a Mac,
 * as a path that isn't there, and before trees named their machine the
 * Mac took it for a tree released by hand and dropped its record, which
 * left the desktop's checkout owned by no quest. So every verb that
 * acts on a tree asks this first, and acts only on this machine's.
 */

import { existsSync } from "node:fs";
import { hostname } from "node:os";
import { join } from "node:path";
import type { QuestTree } from "../../../quest/types.ts";

/**
 * - `here`: this machine's, to act on.
 * - `elsewhere`: another machine's, named by its `host`; shown, never
 *   touched.
 * - `unplaced`: it names no machine and its folder isn't here, so it
 *   may be on another machine or gone, and nothing here can tell which.
 */
export type TreePlace = "here" | "elsewhere" | "unplaced";

/** How a reader sees the machine and its disk, given in tests. */
export interface PlaceSight {
	readonly host?: string;
	readonly exists?: (path: string) => boolean;
}

/**
 * Where a tree is. One that names no machine is this machine's when
 * its folder is here, which keeps every README written before trees
 * named their machine working where it was written.
 */
export function treePlace(tree: QuestTree, sight: PlaceSight = {}): TreePlace {
	const host = sight.host ?? hostname();
	if (tree.host !== undefined) return tree.host === host ? "here" : "elsewhere";
	return (sight.exists ?? existsSync)(tree.path) ? "here" : "unplaced";
}

/** The trees this machine acts on, in the order the quest lists them. */
export function treesHere(
	trees: readonly QuestTree[],
	sight: PlaceSight = {},
): QuestTree[] {
	return trees.filter((tree) => treePlace(tree, sight) === "here");
}

/**
 * Whether `tree`, whose record names another machine, is one the quest
 * cut whose folder stands on this machine with no record of this
 * machine's among `trees`.
 *
 * A tree moved between machines keeps the record of the machine it
 * left wherever its path is the same on both, as it is between cloud
 * machines: only cutting or adopting a tree writes a record, and a
 * move does neither. Read as another machine's, its folder could be
 * given back nowhere: the machine its record names no longer holds
 * it. So a release here takes the folder and leaves every record,
 * none being this machine's to drop.
 *
 * Only a tree the quest cut: a release of one it adopted drops a
 * record and no folder, and there is none of ours; an unmarked one
 * may be a shared checkout, which another machine's word that it is
 * the quest's doesn't make this machine's to take. A record of this
 * machine's at the path is the folder's own, so the other machine's
 * then says nothing of what stands here.
 *
 * The folder is known to be that tree by its path alone. So what a
 * record of this machine's would allow beyond a plain release is
 * withheld (the quest workflow's tree-ended.ts).
 */
export function standsHereUnrecorded(
	tree: QuestTree,
	trees: readonly QuestTree[],
	sight: PlaceSight = {},
): boolean {
	if (tree.origin !== "scaffolded") return false;
	if (treePlace(tree, sight) !== "elsewhere") return false;
	const ours = trees.some(
		(one) => one.path === tree.path && treePlace(one, sight) === "here",
	);
	return !ours && (sight.exists ?? existsSync)(tree.path);
}

/** The machines `trees` name at `path`, each once, in the order listed. */
export function machinesNaming(
	path: string,
	trees: readonly QuestTree[],
): string[] {
	const named = trees.flatMap((tree) =>
		tree.path === path && tree.host !== undefined ? [tree.host] : [],
	);
	return [...new Set(named)];
}

/**
 * The folder a tree's checkout stands in: the tree itself where it has a
 * git of its own, else its `src` where that has one, as a heavy checkout's tree
 * stands as `trees/<name>/src` while tree-add names `trees/<name>`; else
 * the tree as named, so one gone or unreadable is judged as it is.
 */
export function checkoutFolder(path: string): string {
	const src = join(path, "src");
	return !existsSync(join(path, ".git")) && existsSync(join(src, ".git"))
		? src
		: path;
}

/** A tree as this machine records it: naming this machine. */
export function placedHere(tree: QuestTree, sight: PlaceSight = {}): QuestTree {
	return { ...tree, host: sight.host ?? hostname() };
}

/**
 * The trees with this machine named on every untagged one whose folder
 * is here, or undefined when none needed it, so a write that changes
 * nothing else doesn't rewrite the README for it.
 */
export function withHostsBackfilled(
	trees: readonly QuestTree[],
	sight: PlaceSight = {},
): QuestTree[] | undefined {
	let changed = false;
	const next = trees.map((tree) => {
		if (tree.host !== undefined || treePlace(tree, sight) !== "here")
			return tree;
		changed = true;
		return placedHere(tree, sight);
	});
	return changed ? next : undefined;
}
