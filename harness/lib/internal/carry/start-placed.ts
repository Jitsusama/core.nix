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
 * checkout of the same repository where the other machine has one, a
 * carry back lands beside the checkout it left and not in it, and the
 * two then differ until the person joins them.
 *
 * An arrival makes a tree in the work tool's trees as a worktree of a
 * checkout of its repository there, where the fence guards one, and
 * refuses a tree whose branch that checkout has checked out. A
 * checkout carried by its folder is most often on the very branch the
 * other machine's own is on, so its tree is marked the session's own
 * (`own`), and an arrival then clones it apart, with branches of its
 * own. An arrival from before that mark refuses such a tree there and
 * says so, and the session starts in its hypha's scratch, as it did
 * before any of this.
 *
 * A tree of its hypha's that goes along from where no arrival takes
 * one is named the same way (along-placed.ts) and marked `own` too:
 * the tree it left stands on its branch, so an arrival beside a
 * checkout that has that branch checked out makes it apart. Its
 * done file says where it stood as well (`pathLeft`), since the
 * machine it leaves settles the tree there (stood-at.ts).
 */

import { isAbsolute, join, relative, sep } from "node:path";
import type { Kept } from "./credential-files.ts";
import type { Fenced } from "./fenced-ran.ts";
import { type HandedTree, underHome, withinHome } from "./handover.ts";
import { folderAt } from "./held-once.ts";
import type { Went } from "./never-added.ts";
import type { Began } from "./older-files.ts";

/** The runs inside a session's fence, when that session began where its carry weighs a file never added by it (older-files.ts), and whether its carry reads one that would go for a credential (credential-files.ts). */
export interface FencedFor extends Fenced {
	readonly began?: Began;
	readonly reads?: true;
}

/** The checkout a session was started in, and the place its tree is named at. */
export interface StartPlaced {
	/** The checkout, where it stands on this machine. */
	readonly folder: string;
	/** Where its tree is named: directly within the work tool's trees. */
	readonly place: string;
	/**
	 * What lies inside it that its patch leaves out, each named from
	 * its top: the worktrees linked to it, never added, the files
	 * never added that are older than its session (older-files.ts),
	 * and those read as holding a credential or read by nothing
	 * (credential-files.ts).
	 */
	readonly inside?: readonly string[];
	/**
	 * The runs inside its session's fence, where its git settings are
	 * ones a fenced command can write: its bundle and its patch are
	 * then made by such a run, and no git of the carry's own is
	 * started in it (start-fenced.ts).
	 */
	readonly fenced?: FencedFor;
	/**
	 * Each file never added that goes with it, as it lay when the
	 * checkout was read, for its done file to name (never-added.ts);
	 * absent where it was read inside a fence, which names none.
	 */
	readonly went?: readonly Went[];
	/**
	 * That those files were read for a credential: its patch then
	 * takes, of the files never added that lie there when it is made,
	 * only those among `went` that lie as they did.
	 */
	readonly read?: true;
	/** Those that would have gone and stay as read for a credential, or unread, for its done file to count; absent where none does. */
	readonly kept?: Kept;
}

/**
 * The checkout a session was started in, where its carry leaves it
 * and the session goes without it: one a fenced command can write
 * the git settings of, whose session runs its commands in no fence
 * (start-taken.ts).
 */
export interface StartStays {
	/** The checkout, where it stands on this machine. */
	readonly folder: string;
	/** Why it stays, as the session is told. */
	readonly stays: string;
	/** Its files never added that would have gone and stay as read for a credential, or unread, for the done file to count; absent where none does. */
	readonly kept?: Kept;
}

/** `start` where a carry takes it; nothing where it takes none or the checkout stays. */
export function startGoing<Placed extends StartPlaced>(
	start: Placed | StartStays | undefined,
): Placed | undefined {
	return start === undefined || "stays" in start ? undefined : start;
}

/** What a carry names at a place of its own: the checkout its session was started in, its hypha's trees named so, both, or none. */
export type Placing<Placed extends StartPlaced = StartPlaced> =
	| Placed
	| readonly Placed[]
	| undefined;

/** Each tree `placing` names, the first first. */
function each<Placed extends StartPlaced>(
	placing: Placing<Placed>,
): readonly Placed[] {
	if (placing === undefined) return [];
	return Array.isArray(placing) ? placing : [placing as Placed];
}

/** The checkout `start` where a carry takes it, and each of `along`, its hypha's trees named at a place of their own. */
export function placedBy(
	start: StartPlaced | StartStays | undefined,
	along: readonly StartPlaced[] | undefined,
): readonly StartPlaced[] {
	return [...each(startGoing(start)), ...(along ?? [])];
}

/**
 * The one of `start` whose folder `path` is; nothing where it is
 * none's. Told by the name where the two are written alike, and only
 * then by where each leads: a fenced command can turn a folder it
 * may write into a link between two looks, and a path read then as
 * some other tree would have the carry's own git started in it.
 */
export function startAt<Placed extends StartPlaced>(
	path: string,
	start: Placing<Placed>,
): Placed | undefined {
	const all = each(start);
	return (
		all.find((one) => path === one.folder) ??
		all.find((one) => folderAt(path) === folderAt(one.folder))
	);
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
 * it: at its place and marked `own` where `start` names `path` at
 * one, the checkout the session was started in or a tree of its
 * hypha's, so an arrival makes it apart from a checkout that has
 * its branch checked out; and as it was read otherwise. One of
 * `along`, its hypha's trees among them, says where it stood too.
 */
export function handedAs(
	tree: HandedTree,
	path: string,
	home: string,
	start: Placing,
	along: readonly StartPlaced[] = [],
): HandedTree {
	const placed = startAt(path, start);
	if (placed === undefined) return tree;
	const named = { ...tree, path: withinHome(placed.place, home) };
	return along.includes(placed)
		? { ...named, own: true, pathLeft: withinHome(placed.folder, home) }
		: { ...named, own: true };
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
 * stands. One in a tree `start` names at a place of its own, the
 * checkout the session was started in or a tree of its hypha's, is
 * named where that tree is: the tree it lies nearest the top of,
 * since a hypha's tree may lie inside that checkout.
 */
export function ranIn(
	cwd: string,
	home: string,
	trees: readonly HandedTree[],
	start?: Placing,
): string {
	const real = folderAt(cwd);
	const [nearest] = each(start)
		.flatMap((one) => {
			const moved = beneath(real, folderAt(one.folder));
			return moved === undefined ? [] : [{ place: one.place, moved }];
		})
		.sort((one, other) => one.moved.length - other.moved.length);
	if (nearest !== undefined) {
		return withinHome(join(nearest.place, nearest.moved), home);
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
