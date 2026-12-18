/**
 * A hypha's tree that goes along with its last session from where no
 * arrival takes a tree by its name, and the place its carry names it
 * at.
 *
 * `tree-add` cuts a tree where its provider does: the built-in one
 * in a hidden folder of the checkout it was cut from
 * (`<checkout>/.worktrees/<name>`). An arrival takes a tree only in
 * the work tool's trees, in the folders under home that checkouts go
 * in under no hidden name and inside no other checkout, or, on a
 * cloud room, in the trees its sessions share (arrival-place.ts). So
 * such a tree, named as it stands, is refused wherever it arrives,
 * after its session has ended on the machine it left. It stayed
 * instead, and with it the session: its presence said no room takes
 * the tree (harness/lib/mesh/presence-rooms.ts), and a node choosing
 * which session to move passed it over.
 *
 * So it is named at a place of its own directly within the work
 * tool's trees, which every arrival takes, as the checkout a session
 * was started in is (start-placed.ts). Only the names change: what
 * is bundled and patched is the tree where it stands, and nothing is
 * made at that place on the machine it leaves, whose settle lets the
 * tree go where it stands, by its done file's word of where that is
 * (stood-at.ts). Its done file marks it `own`, as it marks that
 * checkout: where it arrives beside a checkout that has its branch
 * checked out, it is made apart from that checkout and not refused
 * for the branch. The place is named
 * for the hypha and the folder the tree stands in, so each session
 * of the hypha names it alike. A tree goes there once: one a done
 * file before this carry names at that place, or the leaving
 * session itself holds there, is left where it stands and its
 * session told (quest-trees-along.ts), since a second carry would
 * lay the older tree's files over the one that arrived.
 *
 * Only a tree its hypha's own record of adding names, and no record
 * of the work tool's, is named so: the work tool and an arrival put
 * the trees their records name where every machine takes one.
 *
 * `tree-add` wrote no such record before core#14418, so a tree it
 * cut before a machine held that head has none. One of those is
 * read as its hypha's by where it stands ({@link cutFor}): in a
 * checkout's hidden folder of trees, under its hypha's own id, which
 * is the name `tree-add` gives a tree it is asked no name for. That
 * is the word of a folder's name, which whoever writes in that
 * checkout can give one. What it lets leave is that one folder,
 * only where it is the worktree its checkout names
 * (harness/lib/internal/sandbox/tree-git.ts's `ownWorktreeFolder`),
 * and only with the last session of the hypha that both lists it
 * and names it: a README can send no folder under another hypha's
 * name, none outside a checkout's hidden folder, none that is a
 * repository of its own or poses as another worktree, and none a
 * link under the name leads to, since the name is read of the
 * folder the disk has.
 *
 * Neither goes from a machine that is no cloud room
 * ({@link placesTrees}). A carry's git runs outside every fence, as
 * the person, and starts what a tree's settings name. Only on a
 * cloud room is it given each tree's own settings put aside and
 * kept out of a repository inside the tree (room-git.ts). On any
 * other machine nothing yet runs it through the guard pi's own git
 * has for a tree a command writes (tree-git.ts), so such a tree
 * stays there and its session is told why.
 *
 * Nor where the work tool cuts its trees outside the home folder
 * ({@link placeIn}): a done file names a place by where it lies
 * under home, and no other machine takes one named as it stands.
 *
 * What it costs: the tree arrives away from the checkout it was cut
 * from, where the other machine has one; the hypha's README still
 * lists it where it stood, on the machine it left, and nothing lists
 * the place it arrived at, so the session is told
 * ({@link saidOfPlaced}); and a carry back, while the tree it left
 * still stands on its branch there, finds that branch held, since
 * the machine it comes from marks the tree `own` no more: the tree
 * left is let go first where it holds only what went, and the way
 * back is refused where it holds more (left-placed.ts). A
 * carry of a hypha's rest (rest.ts) names no tree so, and such a
 * tree it takes is still refused where it arrives.
 */

import { basename, dirname, join } from "node:path";
import { codesShown } from "../../mesh/one-line.ts";
import { addedTreesRead } from "../quest/workspace/added-tree.ts";
import { roomShared } from "../room/place.ts";
import { ownWorktreeFolder } from "../sandbox/tree-git.ts";
import { roomSharesPlace } from "./arrival-place.ts";
import { nameFor } from "./handed-name.ts";
import { withinHome } from "./handover.ts";
import { folderAt, heldOnce } from "./held-once.ts";

/** A hypha's tree that goes along, and the place its done file names it at. */
export interface AlongPlaced {
	/** The tree, where it stands on this machine. */
	readonly folder: string;
	/** Where it is named: directly within the work tool's trees. */
	readonly place: string;
}

/** The hidden folder of a checkout the built-in provider cuts trees in (harness/lib/core/internal/tree/providers/git-worktree.ts). */
const CUT_IN = ".worktrees";

/**
 * Whether `folder`, as the disk has it, is the tree `tree-add` cuts
 * for `hypha` when asked for no name: in a checkout's hidden folder
 * of trees, under the hypha's id in small letters, and the worktree
 * its checkout's git folder names as standing there.
 */
export function cutFor(folder: string, hypha: string): boolean {
	return (
		basename(folder) === hypha.toLowerCase() &&
		basename(dirname(folder)) === CUT_IN &&
		ownWorktreeFolder(folder) !== undefined
	);
}

/**
 * Where the tree `hypha` added at `folder`, the folder it really
 * stands in, is named within `trees`, the work tool's.
 */
export function alongPlace(
	folder: string,
	hypha: string,
	trees: string,
): string {
	return join(trees, nameFor(folder, hypha));
}

/**
 * The tree at `folder` as it lies under `home`, where no arrival
 * takes a tree by its name; nothing where one does: in the trees a
 * room's sessions share, as home reaches them.
 */
export function liesNowhere(folder: string, home: string): string | undefined {
	const [spelled = folder] = heldOnce([folder], home);
	const named = withinHome(spelled, home);
	return roomSharesPlace(named) ? undefined : named;
}

/** The machine a session would leave, as its hyphae's trees are read on it. */
export interface PlacedFrom {
	readonly home: string;
	/** The folder the work tool cuts trees in there, where such a tree is named; unsaid, none is. */
	readonly trees?: string | undefined;
	/** Whether it is a cloud room, where a carry's git runs with each tree's own settings put aside (room-git.ts); this machine's answer where unsaid. */
	readonly room?: boolean | undefined;
	/** The records of the trees hyphae added there; this machine's where unsaid. */
	readonly added?: string | undefined;
}

/**
 * Whether a carry off the machine `from` names a tree at a place of
 * its own, as the note above says: only off a cloud room, where its
 * git runs with each tree's own settings put aside.
 */
export function placesTrees(from: Pick<PlacedFrom, "room">): boolean {
	return from.room ?? roomShared() !== undefined;
}

/**
 * The folder a carry off the machine `from` names such trees in: the
 * work tool's there, where it lies under home, as a done file names
 * a place; nothing where the carry is told of none or it lies
 * outside home.
 */
export function placeIn(
	from: Pick<PlacedFrom, "home" | "trees">,
): string | undefined {
	const { trees, home } = from;
	if (trees === undefined) return undefined;
	return withinHome(trees, home).startsWith("~") ? trees : undefined;
}

/**
 * Those of `trees`, `hypha`'s on the machine `from`, that a carry of
 * its last session names at a place of its own: one only its hypha's
 * record of adding names, or none and where it stands
 * ({@link cutFor}), `recorded` being the folders the work tool's
 * records name, lying where no arrival takes it by its name; none
 * off a machine whose carry names no tree so ({@link placesTrees},
 * {@link placeIn}). Where the records of adding can't be read, only
 * one told by where it stands, as a carry reads them. This is
 * asked at each judging of a session's presence, so the records of
 * adding are read only where a tree is left to ask them of, and a
 * record of the work tool's is followed to its folder only where
 * its last name is such a tree's, as a carry follows them
 * (quest-trees-along.ts): a machine keeps thousands, and each look
 * walks the disk.
 */
export function carryPlaces(
	trees: readonly string[],
	from: PlacedFrom,
	recorded: readonly string[],
	hypha: string,
): string[] {
	if (!placesTrees(from) || placeIn(from) === undefined) return [];
	const asked = trees.flatMap((tree) => {
		const folder = folderAt(tree);
		const taken = liesNowhere(folder, from.home) === undefined;
		return taken ? [] : [{ tree, folder }];
	});
	if (asked.length === 0) return [];
	const lastNames = new Set(asked.map(({ folder }) => basename(folder)));
	const held = new Set(
		recorded.filter((path) => lastNames.has(basename(path))).map(folderAt),
	);
	let added = new Set<string>();
	try {
		added = new Set(addedTreesRead(from.added).map((one) => one.path));
	} catch {
		// Unread, they name none: a tree is then told only by where it stands.
	}
	return asked
		.filter(
			({ folder }) =>
				!held.has(folder) && (added.has(folder) || cutFor(folder, hypha)),
		)
		.map(({ tree }) => tree);
}

/** What a session is told of the trees of its hypha its carry names at another place. */
export function saidOfPlaced(
	placed: readonly AlongPlaced[],
	home: string,
): string | undefined {
	if (placed.length === 0) return undefined;
	const shown = (path: string) => codesShown(withinHome(path, home));
	return [
		"Its carry names these trees of this session's hypha at another place than each stood at on the machine it left, since no machine puts a tree that arrives where they stood:",
		...placed.map((one) => `- ${shown(one.folder)} to ${shown(one.place)}`),
		"Work on each at its new place. One that isn't there stayed where it stood, its carry having had no way to take it, and what each left on that machine stays there as it was.",
	].join("\n");
}
