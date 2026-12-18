/**
 * A leaving carry's trees packed several at a time where they may be,
 * and how a hypha's own carry answers for them once one is refused,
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
 *
 * That day only a tree lying in the room's shared trees went so, and
 * a session that left a room with four trees the work tool cut from
 * one checkout still packed them in line: 0.4 to 0.7 seconds each,
 * 1.6 to 2.7 in all, where the four together take about 1.
 */

import type { TreeCarried } from "./carry-away.ts";
import type { RoomTrees } from "./room-git.ts";
import { severalAtOnce } from "./several-at-once.ts";

/**
 * How many of a carry's trees are packed together: as many as an
 * arrival makes together (tree-turns.ts). Twelve trees whose index is
 * whole took 164 seconds one at a time, 46 four at a time and 33 eight
 * at a time, on a room of 48 cores. Its cost: each packing holds a
 * copy of its tree's index in the temporary folder for the seconds it
 * takes the tree's changes, 660 MB where that index is whole, so eight
 * hold 5.4 GB of it at once where one at a time held 0.7.
 */
export const PACKED_AT_ONCE = 8;

/**
 * Whether a carry's trees are packed while one another are: each one
 * a carry leaving `room` takes, wherever it lies, in the room's shared
 * trees or where the work tool cuts them. Packing a tree reads its
 * repository and writes two things where another tree's packing
 * could meet them: its files, under the tree's own name, and, into
 * the repository's objects, the files its changes hold, each under
 * the name of what it holds, which git writes whole or not at all.
 * The copy of its index it works on lies in a temporary folder of
 * its own. So trees that are worktrees of one checkout pack
 * together unharmed, as
 * tests/lib/internal/carry/trees-packed-one-checkout.test.ts runs it.
 * Off a room each goes alone, as it always did: a person's machine is
 * not given several gits at once for a carry.
 */
export function packsTogether(room: RoomTrees | undefined): boolean {
	return room !== undefined;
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
 * `together` names packed at most {@link PACKED_AT_ONCE} at a time,
 * up to and with the first that `ends` the carry. It reads as packing
 * them one after another did: no tree is started once any has
 * answered so, and a tree given after that first one is left out
 * whatever it did while it went, a throw too, as if it never began.
 * A throw before it goes on, once every tree going has ended.
 */
export async function packedInOrder<T>(
	paths: readonly string[],
	together: (path: string) => boolean,
	pack: (path: string) => Promise<T>,
	ends: (packed: T) => boolean,
): Promise<T[]> {
	const packed: T[] = [];
	// Some tree has ended the carry, heard yet or not: none is started.
	let ending = false;
	// The first to end it, in the order given, has been heard.
	let ended = false;
	const packing = async (path: string) => {
		if (ending) return undefined;
		try {
			const answer = await pack(path);
			ending ||= ends(answer);
			return { answer };
		} catch (error) {
			return { error };
		}
	};
	await severalAtOnce(
		paths.map((path) => ({
			together: together(path),
			work: () => packing(path),
		})),
		PACKED_AT_ONCE,
		(one) => {
			if (ended || one === undefined) return;
			if ("error" in one) throw one.error;
			packed.push(one.answer);
			ended = ends(one.answer);
		},
	);
	return packed;
}
