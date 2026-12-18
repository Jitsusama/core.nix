/**
 * Where a hypha's tree stood on the machine its carry left, for a
 * tree that carry names at a place of its own, and that tree as the
 * machine it left settles it.
 *
 * A carry names such a tree at a place in the work tool's trees
 * (along-placed.ts) and makes nothing there on the machine it
 * leaves: the tree goes on standing in its checkout's hidden folder.
 * A done file that named only the place gave that machine's settle
 * a folder nothing stands at, so it said the tree gone and let
 * nothing go, and an ask for the tree by where it stood named no
 * tree of the carry's. The tree then stood there for good, holding
 * its branch, so its session's way back was refused for the branch
 * (arrive-tree.ts).
 *
 * So the done file says both: the place, which the machine it
 * arrives on reads, and where the tree stood (`pathLeft`), which
 * only the machine that wrote it reads. A settle there judges the
 * tree where it stood while nothing stands at the place, says it by
 * that folder, and takes an ask for it by either name. Once a tree
 * stands at the place, as when its session came back and its tree
 * was made there, that one is the carry's tree on this machine and
 * is judged as any other.
 *
 * It is its hypha's tree, which every session of the hypha works in
 * and no record of the work tool's names a holder of. So it stays,
 * holding no other tree back, while another session of its hypha
 * may run here, as a tree a hypha cut on a room does (settle.ts).
 *
 * A done file is a file a fenced command can write, so where the
 * tree stood is read only as far as it is a place, and one that
 * isn't names nothing: the done file holds up without it and its
 * settle does what it did before the name. A settle lets a tree go
 * only where it holds what the done file says went, wherever the
 * done file says it stands, so the name lets go nothing a path
 * could not already.
 *
 * What it doesn't do: say where the checkout a session was started
 * in stood (start-placed.ts), which is the person's and stays; or
 * let a tree go for a done file written before the name, which
 * still says its place gone.
 */

import { existsSync } from "node:fs";
import { type HandedTree, isPlace, underHome } from "./handover.ts";

/** A tree as a done file names it, as far as its two names go. */
interface Named {
	readonly path: string;
	readonly pathLeft?: unknown;
}

/**
 * Where `tree` stood on the machine that carried it, as its done
 * file says it, within home or whole; nothing where it says none or
 * what it says is no place.
 */
export function stoodOf(tree: Named): string | undefined {
	return isPlace(tree.pathLeft) ? tree.pathLeft : undefined;
}

/** Each name `tree`'s done file gives it: its path, and where it stood. */
export function namesOf(tree: Named): string[] {
	const stood = stoodOf(tree);
	return stood === undefined ? [tree.path] : [tree.path, stood];
}

/**
 * `tree` as the machine that carried it settles it, whose home is
 * `home`: named where it stood while nothing stands at the place its
 * carry named it at, and as its done file names it otherwise.
 */
export function asLeft<Tree extends HandedTree>(
	tree: Tree,
	home: string,
): Tree {
	const stood = stoodOf(tree);
	return stood === undefined || existsSync(underHome(tree.path, home))
		? tree
		: { ...tree, path: stood };
}

/**
 * Why `tree`, judged at `folder`, stays for the sessions of its
 * hypha: it is judged where it stood as its hypha's own tree, and
 * `seated` says a session of the hypha may run here still. Nothing
 * where it is judged anywhere else, or none may.
 */
export function sharedStill(
	tree: HandedTree,
	folder: string,
	home: string,
	seated: () => string | undefined,
): string | undefined {
	const stood = stoodOf(tree);
	return stood !== undefined && underHome(stood, home) === folder
		? seated()
		: undefined;
}
