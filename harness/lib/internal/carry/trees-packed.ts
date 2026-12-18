/**
 * A leaving carry's trees packed several at a time where they may be,
 * apart from the leaving that packs each (carry-away.ts) so that file
 * stays one a reader holds whole.
 *
 * A carry packed its trees one after another, each waiting out every
 * tree before it. On 18 December a session left a cloud room with 27
 * trees in the room's shared trees, and packing them took 293 of its
 * move's 447 seconds, 8.5 to 16 seconds a tree, where the arrival made
 * the same 27 in 7 seconds, eight together. Nearly all of a tree's
 * time there is git reading that tree's own index, which no other
 * tree's packing waits on.
 */

import { within } from "../sandbox/tree-git.ts";
import type { TreeCarried } from "./carry-away.ts";
import type { RoomTrees } from "./room-git.ts";
import { severalAtOnce } from "./several-at-once.ts";
import { TREES_AT_ONCE } from "./tree-turns.ts";

/**
 * Whether the tree at `path` is packed while others are: only one
 * lying in the shared trees of `room`, where each tree is a
 * repository of its own, so packing it reads no checkout another tree
 * of the carry shares. Off a room each goes alone, as it always did:
 * a person's machine is not given eight gits at once for a carry.
 */
export function packsTogether(
	path: string,
	room: RoomTrees | undefined,
): boolean {
	return room !== undefined && within(path, room.trees);
}

/**
 * Each of `paths` as a quest's carry refused for `refused` answers it:
 * that one with its own why, one skipped (gone, or on no branch) with
 * its own, since it would never have gone, and every other held back
 * with it, whether it was staged or not yet tried. Where the carry is
 * held before any is staged, each is held back.
 */
export function heldBackWith(
	refused: string,
	paths: readonly string[],
	staged: readonly TreeCarried[],
): TreeCarried[] {
	return paths.map(
		(path) =>
			staged.find((one) => one.kind !== "carried" && one.path === path) ?? {
				kind: "refused",
				path,
				why: `held back, since ${refused} was refused and a hypha's own trees go together; its earlier carry stays as it was`,
			},
	);
}

/**
 * What `pack` answers for each of `paths`, in the order given, those
 * `together` names packed at most {@link TREES_AT_ONCE} at a time.
 * Each answer is handed to `goesOn` in that order, and the first it
 * says no to is the last answered: no tree is started after that, and
 * what one already going answers is left out, as if it never began.
 */
export async function packedInOrder<T>(
	paths: readonly string[],
	together: (path: string) => boolean,
	pack: (path: string) => Promise<T>,
	goesOn: (packed: T) => boolean,
): Promise<T[]> {
	const packed: T[] = [];
	let stopped = false;
	await severalAtOnce(
		paths.map((path) => ({
			together: together(path),
			work: async () => (stopped ? undefined : { answer: await pack(path) }),
		})),
		TREES_AT_ONCE,
		(one) => {
			if (stopped || one === undefined) return;
			packed.push(one.answer);
			stopped = !goesOn(one.answer);
		},
	);
	return packed;
}
