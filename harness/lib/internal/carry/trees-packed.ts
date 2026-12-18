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
 *
 * And eight at a time was every carry's bound, whatever its trees
 * hold. That day a session left a cloud room with twenty trees the
 * work tool cut, each with an index of 2.7 MB: packing them, then
 * still one after another, took 9.9 of its move's 31 seconds. The
 * gits a packing runs, run for those twenty on that room of 48
 * cores, took 6.1 seconds in line, 1.0 eight at a time and 0.4 all
 * at once. So how many go together is read from the trees
 * ({@link packedAtOnce}).
 */

import { existsSync, readdirSync, statSync } from "node:fs";
import { availableParallelism } from "node:os";
import { join } from "node:path";
import { namedGitFolder } from "../sandbox/tree-git.ts";
import type { RoomTrees } from "./room-git.ts";
import { severalAtOnce } from "./several-at-once.ts";
import type { TreeCarried } from "./tree-away.ts";

/**
 * How many of a carry's trees are packed together whatever they
 * hold: as many as an arrival makes together (tree-turns.ts). Twelve
 * trees whose index is whole took 164 seconds one at a time, 46 four
 * at a time and 33 eight at a time, on a room of 48 cores. Its cost:
 * each packing holds a copy of its tree's index in the temporary
 * folder for the seconds it takes the tree's changes, 660 MB where
 * that index is whole, so eight hold 5.4 GB of it at once where one
 * at a time held 0.7.
 */
export const PACKED_AT_ONCE = 8;

/**
 * How many plain trees a carry packs before each goes to a hand of
 * its own (tree-hand.ts): a hand takes a third of a second to
 * start, which three trees packed by the carry itself take in all.
 * Measured with a hand that still took 1.1 s to start: four trees
 * left in 1.44 s packed by the carry and 1.15 s by hands, eight in
 * 3.0 s and 1.3 s (18 December 2026, a machine at a load of 45).
 */
export const HANDS_FROM = 4;

/** What a hand is given: the tree, and what the carry's own packing of it is given. */
export interface HandGiven {
	/** The tree's folder. */
	readonly path: string;
	/** Where its bundle and its patch are written. */
	readonly into: string;
	/** This machine's home, which the tree's path is written within. */
	readonly home: string;
	/** Whose carry it is: its files are named for it. */
	readonly owner: string;
	/** The room the carry leaves, whose trees' own settings are put aside. */
	readonly room: RoomTrees;
}

/** Packs one tree in a process of its own; answers what came of it. */
export type TreeHand = (given: HandGiven) => Promise<TreeCarried>;

/** The largest index a tree of a room's shared trees had on 18 December, in bytes. */
const WHOLE_INDEX = 660 * 1024 * 1024;

/**
 * The bytes of the index git keeps for the tree at `path`, with the
 * largest index it shares where it is split, which each git of the
 * tree reads whole beside it. None for a tree that is gone, which a
 * carry skips and copies nothing of; a whole one's where the tree
 * stands and its index can't be read, so a tree nothing is known of
 * counts as the largest.
 */
function indexBytes(path: string): number {
	if (!existsSync(path)) return 0;
	try {
		const git = namedGitFolder(path) ?? join(path, ".git");
		const shared = readdirSync(git)
			.filter((name) => name.startsWith("sharedindex."))
			.map((name) => statSync(join(git, name)).size);
		return statSync(join(git, "index")).size + Math.max(0, ...shared);
	} catch {
		// No index where one is looked for: counted as a whole one.
		return WHOLE_INDEX;
	}
}

/**
 * How many of the trees at `paths` a carry packs together on a
 * machine of `cores`: half its cores, as an arrival there cuts trees
 * beside one another (cut-beside.ts), where the copies of their
 * indexes held at once come to no more than {@link PACKED_AT_ONCE}
 * whole ones do, counting each as the largest of them; and never
 * fewer than that many. So trees with an index of megabytes all go
 * at once on a large machine, and those with a whole one go eight at
 * a time as they did.
 *
 * What it doesn't bound: each index is read once, before any tree
 * is packed, so one a session's command grows meanwhile is copied at
 * its new size; neither memory nor the size of a tree's changes is
 * weighed, as neither was at eight; and it is one carry's count,
 * with no ceiling but the machine's cores and nothing shared with
 * another carry leaving the same machine. Where each tree goes to a
 * hand (tree-hand.ts) the count is of node processes too, about
 * 140 MB each as it starts (node 24, 18 December), so 24 of them
 * hold 3.4 GB on a machine of 48 cores; a machine of four still
 * starts eight.
 */
export function packedAtOnce(
	paths: readonly string[],
	cores: number = availableParallelism(),
): number {
	const largest = Math.max(1, ...paths.map(indexBytes));
	const held = Math.floor((PACKED_AT_ONCE * WHOLE_INDEX) / largest);
	return Math.max(PACKED_AT_ONCE, Math.min(Math.floor(cores / 2), held));
}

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
 * `together` names packed at most `most` at a time, which is
 * {@link PACKED_AT_ONCE} unless said ({@link packedAtOnce}),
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
	most: number = PACKED_AT_ONCE,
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
		most,
		(one) => {
			if (ended || one === undefined) return;
			if ("error" in one) throw one.error;
			packed.push(one.answer);
			ended = ends(one.answer);
		},
	);
	return packed;
}
