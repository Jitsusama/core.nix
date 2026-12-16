/**
 * How a done file names the folder a session ran in, and the tree of
 * the checkout it was started in where its carry takes that by its
 * folder (start-taken.ts).
 *
 * A done file names each tree by where it lies under home, and the
 * machine it arrives on puts it there. That holds for a tree the work
 * tool cut, which lies where every machine takes one. A checkout a
 * person started a session in lies wherever they keep it, and an
 * arrival takes a tree only in the work tool's trees, in the folders
 * under home that checkouts go in, or, on a cloud room, in the trees
 * its sessions share (arrival-place.ts): named as it stands, a
 * checkout at `~/projects/app` is refused wherever it arrives, and one
 * at `~/src/app` on every room, after its session has ended on the
 * machine it left.
 *
 * So such a tree is named at a place of its own directly within the
 * work tool's trees, which every arrival takes, one from before this
 * too, and the session's folder is named there with it, so the session
 * starts in the tree it brought and not in its hypha's scratch. Only
 * the names change: what is bundled and patched is the checkout where
 * it stands, and nothing is made at that place on the machine it
 * leaves. What it costs: the tree arrives beside the person's own
 * checkout of the same repository where the other machine has one, and
 * the two then differ until the person joins them.
 */

import { isAbsolute, join, relative, sep } from "node:path";
import { type HandedTree, underHome, withinHome } from "./handover.ts";
import { folderAt } from "./held-once.ts";

/** The checkout a session was started in, and the place its tree is named at. */
export interface StartPlaced {
	/** The checkout, where it stands on this machine. */
	readonly folder: string;
	/** Where its tree is named: directly within the work tool's trees. */
	readonly place: string;
}

/** Where `path` lies beneath `folder`; nothing where it lies outside it. */
function beneath(path: string, folder: string): string | undefined {
	const inside = relative(folder, path);
	// A folder may be named with two dots first, as `..cache` is, and
	// lie inside all the same: only `..` itself, or below it, climbs.
	return inside === ".." || inside.startsWith(`..${sep}`) || isAbsolute(inside)
		? undefined
		: inside;
}

/**
 * `tree`, carried from `path` on this machine, as its done file names
 * it: at `start`'s place where `path` is the checkout the session was
 * started in, and as it was read otherwise.
 */
export function handedAs(
	tree: HandedTree,
	path: string,
	home: string,
	start: StartPlaced | undefined,
): HandedTree {
	if (start === undefined || folderAt(path) !== folderAt(start.folder)) {
		return tree;
	}
	return { ...tree, path: withinHome(start.place, home) };
}

/**
 * The folder a session ran in as its done file names it: as it lies
 * within `home`, or, lying outside, as it lies within the tree among
 * `trees` that holds it by its real path. A pi reads its folder by its
 * real path, and a room's home reaches the trees its sessions share by
 * a link, so a session's folder there lies outside home while its tree
 * is named within it. Named as it stands, no tree would hold it where
 * it arrives next, and the session would start in its hypha's scratch.
 * No carried tree lies inside another, so at most one holds it; a
 * folder no tree holds, or one that can't be read, is named as it
 * stands. One in the checkout the session was started in, `start`, is
 * named where that checkout's tree is.
 */
export function ranIn(
	cwd: string,
	home: string,
	trees: readonly HandedTree[],
	start?: StartPlaced,
): string {
	const real = folderAt(cwd);
	const moved =
		start === undefined ? undefined : beneath(real, folderAt(start.folder));
	if (start !== undefined && moved !== undefined) {
		return withinHome(join(start.place, moved), home);
	}
	const named = withinHome(cwd, home);
	if (named.startsWith("~")) return named;
	const holding = trees
		.map((tree) => {
			const path = underHome(tree.path, home);
			return { path, inside: beneath(real, folderAt(path)) };
		})
		.find(({ inside }) => inside !== undefined);
	return holding?.inside === undefined
		? named
		: withinHome(join(holding.path, holding.inside), home);
}
