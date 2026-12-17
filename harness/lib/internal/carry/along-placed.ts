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
 * made at that place on the machine it leaves. It is no tree of the
 * session's own: an arrival makes it as it makes any tree in the
 * work tool's trees. The place is named for the hypha and the folder
 * the tree stands in, so each session of the hypha names it alike,
 * and one that leaves after another reads from that one's done file
 * that the tree went (quest-trees-along.ts).
 *
 * Only a tree its hypha's own record of adding names, and no record
 * of the work tool's, is named so: the work tool and an arrival put
 * the trees their records name where every machine takes one.
 *
 * What it costs: the tree arrives away from the checkout it was cut
 * from, where the other machine has one; the hypha's README still
 * lists it where it stood, on the machine it left, and nothing lists
 * the place it arrived at, so the session is told
 * ({@link saidOfPlaced}); and a carry back lands beside the tree it
 * left, the two differing until somebody joins them. A carry of a
 * hypha's rest (rest.ts) names no tree so, and such a tree it takes
 * is still refused where it arrives.
 */

import { join } from "node:path";
import { codesShown } from "../../mesh/one-line.ts";
import { addedTreesRead } from "../quest/workspace/added-tree.ts";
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
	/** That it is its hypha's, and no tree of the session's own. */
	readonly along: true;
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
	/** The records of the trees hyphae added there; this machine's where unsaid. */
	readonly added?: string | undefined;
}

/**
 * Those of `trees`, a hypha's on the machine `from`, that a carry of
 * its last session names at a place of its own: one only its hypha's
 * record of adding names, `recorded` being the folders the work
 * tool's records name, lying where no arrival takes it by its name.
 * None where the records of adding can't be read, which leaves each
 * as a carry would: where it stands.
 */
export function carryPlaces(
	trees: readonly string[],
	from: PlacedFrom,
	recorded: readonly string[],
): string[] {
	let added: Set<string>;
	try {
		added = new Set(addedTreesRead(from.added).map((one) => one.path));
	} catch {
		return [];
	}
	const held = new Set(recorded.map(folderAt));
	return trees.filter((tree) => {
		const folder = folderAt(tree);
		return (
			added.has(folder) &&
			!held.has(folder) &&
			liesNowhere(folder, from.home) !== undefined
		);
	});
}

/** What a session is told of the trees of its hypha its carry names at another place. */
export function saidOfPlaced(
	placed: readonly AlongPlaced[],
	home: string,
): string | undefined {
	if (placed.length === 0) return undefined;
	const shown = (path: string) => codesShown(withinHome(path, home));
	return [
		"These trees of this session's hypha are carried to another place than each stood at on the machine it left, since no machine puts a tree that arrives where they stood:",
		...placed.map((one) => `- ${shown(one.folder)} to ${shown(one.place)}`),
		"Work on each at its new place; what stood on the machine it left stays there as it was.",
	].join("\n");
}
