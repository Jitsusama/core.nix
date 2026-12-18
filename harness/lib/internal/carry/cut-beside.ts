/**
 * Which of an arrival's trees are cut from a checkout beside one
 * another, and the checkout each is cut from.
 *
 * A tree placed where the work tool cuts trees arrives as a worktree
 * of a checkout the fence guards (cut.ts), so a session's trees of one
 * repository are worktrees of one checkout, and each was made alone,
 * waiting out every tree before it. On 18 December a session landed
 * on a cloud machine with four trees of a repository of 22,000 files:
 * 0.53 to 0.67 seconds each, 2.2 to 2.5 in all, of which the cut took
 * 25 milliseconds a tree and git writing the tree's own files nearly
 * all the rest, which no other tree waits on.
 *
 * So such trees are cut one after another and then given their
 * commits, their branch and their files beside one another
 * (arrive-tree.ts, by `aloneOrBeside`). What each writes in the
 * checkout they share while the others do: its bundle's commits, a
 * pack named for what it holds; its own branch, which no other of
 * them names; and its own entry's head and index. Git takes each from
 * several processes at once, as two sessions working in two worktrees
 * of one checkout have it do all day. No tree is cut while another is
 * given its commits: git 2.43 writes a worktree's head as no commit
 * for the moment it is made, and a git listing every head in that
 * moment, as the look at what a bundle brought does, ends on a bad
 * object. That is read from its source, `builtin/worktree.c` and
 * `revision.c`, not run: the machines this was written on have no git
 * older than 2.51, which makes the head whole. And a commit a bundle
 * left out is fetched in the checkout's turn, since git refuses two
 * fetches of one name into one repository.
 *
 * A tree goes alone, as it always did, where making it reads what the
 * tree before it left: one that is cloned, which the clone made a
 * moment before lends its objects (twin.ts); one whose branch another
 * of the arrival's trees names or lies under, which is refused or
 * made apart by where the first stands; one that brings other
 * branches, made in the checkout where none of their name stands; one
 * that stands in a sparse checkout, which git writes into the
 * checkout's own settings; and one something already stands at.
 *
 * A tree that stood cut ahead of its carry (trees-ahead-mark.ts) is
 * cut by nobody here, so one of that shape is taken up beside the
 * others as well: what that reads of the checkout is which tree
 * holds its branch and where that branch stands, and no other tree
 * of the arrival names its branch. One not taken up after all, as
 * where it was taken away meanwhile, is readied alone like any.
 *
 * A tree refused once it is cut is taken out again while the others
 * are given their files. That is held apart from nothing: taking an
 * entry out unlinks its files whole, and a git listing heads passes
 * over an entry whose head is gone, where the entry being made held
 * a head of no commit.
 *
 * On every machine, a person's too: the trees cut together are never
 * more than half its cores, and share between them the hands one
 * tree had (settle-tree.ts), so a landing keeps no more cores busy
 * than it did. That share is one arrival's: several arriving at once
 * each take theirs.
 *
 * What it doesn't do: keep another arrival, a process of its own,
 * from cutting in the same checkout meanwhile, which nothing ever
 * did. Nor mend what a landing killed midway leaves: where that was
 * one tree cut and not yet given its files, it is now each tree cut
 * with it, and arriving again refuses each as holding changes of its
 * own until it is taken out.
 */

import { existsSync } from "node:fs";
import { availableParallelism } from "node:os";
import { dirname } from "node:path";
import type { Exec } from "../../core/exec/index.ts";
import { within } from "../sandbox/tree-git.ts";
import { placedFor } from "./arrival-place.ts";
import { holderOf } from "./cut.ts";
import { flagIn, type HandedTree, helperIn, underHome } from "./handover.ts";
import {
	type AloneOrBeside,
	aloneOrBeside,
	severalAtOnce,
} from "./several-at-once.ts";
import { guardedCheckoutOf } from "./twin.ts";

/** How many trees are asked at once which checkout each is cut from. */
const ASKED_AT_ONCE = 8;

/** The checkout a tree is cut from, and what holds its branch there. */
export interface CutOf {
	/** The git folder of a checkout the fence guards that holds its origin. */
	readonly checkout: string;
	/** The worktree of it that has the tree's branch checked out, if one does. */
	readonly holder: string | undefined;
}

/**
 * The checkout the fence guards that `tree`, arriving at `path` where
 * the work tool cuts trees, is cut from as a worktree; nothing where
 * none holds its origin, so it is cloned.
 */
export async function cutOf(
	exec: Exec,
	tree: Pick<HandedTree, "origin" | "branch">,
	path: string,
	home: string,
): Promise<CutOf | undefined> {
	const checkout = await guardedCheckoutOf(exec, path, tree.origin, home);
	if (checkout === undefined) return undefined;
	return { checkout, holder: await holderOf(exec, checkout, tree.branch) };
}

/**
 * Whether the branches `one` and `other` can't both stand in one
 * repository as two names: the same name, as a disk that folds case
 * and the forms a letter is written in reads them, or one a folder
 * the other lies in.
 */
function clash(one: string, other: string): boolean {
	const folded = (name: string) => name.normalize("NFC").toLowerCase();
	const [first, second] = [folded(one), folded(other)];
	return (
		first === second ||
		first.startsWith(`${second}/`) ||
		second.startsWith(`${first}/`)
	);
}

/** What making a tree is handed so it goes beside the arrival's others. */
interface Gated {
	/** The one gate every tree of the arrival is readied alone through. */
	readonly gate: AloneOrBeside;
	/** How many trees share git's hands, for one cut beside others. */
	readonly sharing?: number;
	/** Whether it stood cut ahead of its carry, so it is taken up beside the others. */
	readonly ahead?: boolean;
}

/**
 * What making each of an arrival's trees is handed, `cut` being those
 * of them cut beside one another ({@link cutTogether}): one gate for
 * them all, and for one of `cut` how many they are. `beside` is
 * every tree made beside the others, which holds those that stood
 * cut ahead too (trees-ahead-mark.ts): each of them is told it did.
 */
export function madeBeside(
	cut: ReadonlySet<HandedTree>,
	beside: ReadonlySet<HandedTree> = cut,
): (tree: HandedTree) => Gated {
	const gate = aloneOrBeside();
	return (tree) =>
		cut.has(tree)
			? { gate, sharing: cut.size }
			: { gate, ahead: beside.has(tree) };
}

/** Where an arrival's trees are made, as far as which are cut is read from it. */
interface Here {
	readonly home: string;
	/** Where the work tool cuts trees. */
	readonly trees: string;
	/** On a room, the trees its sessions share. */
	readonly room?: { readonly trees: string } | undefined;
}

/**
 * Whether `tree`, one of the carried `trees`, is of a shape that may
 * be made while the others are: it brings no other branch and no
 * sparse checkout, names no flag and no helper git would be given,
 * and neither its branch nor its place meets another's.
 */
export function shapedForBeside(
	tree: HandedTree,
	trees: readonly HandedTree[],
): boolean {
	if (tree.sparse !== undefined || tree.others !== undefined) return false;
	// Neither is given to git as it arrives, so neither is here.
	if (flagIn(tree) !== undefined || helperIn(tree) !== undefined) {
		return false;
	}
	const clashes = (other: HandedTree) =>
		other !== tree && clash(other.branch, tree.branch);
	const twice = (other: HandedTree) =>
		other !== tree && other.path === tree.path;
	return !trees.some(clashes) && !trees.some(twice);
}

/**
 * Those of `trees`, arriving from the handover at `from`, that are cut
 * from a checkout beside one another: each placed where the work tool
 * cuts trees with nothing standing there, on a branch no other of
 * `trees` clashes with, at a place no other of them names, bringing
 * no other branch and no sparse checkout, for which a checkout the
 * fence guards holds its origin with its branch checked out nowhere.
 * None where fewer than two are: one tree goes as it always did, and
 * no git is asked for it here.
 * They are the first of them only, as many as half the machine's
 * `cores`, since each keeps a core busy as git writes its files; a
 * tree past them is made alone once they stand. Until 18 December
 * they were eight at the most, and a session that landed with twenty
 * that day made twelve of them in line. Its cost: an arrival killed
 * as its trees are given their files leaves as many cut and empty
 * as it made together, where it left eight, each for the next
 * arrival to refuse as it refused those.
 *
 * It only reads, so every tree is asked at once, and the checkout is
 * looked for once for the trees of one origin in one folder, rather
 * than each walking every folder beside it: the first's answer
 * stands for them all here. Each is asked again by its own name as
 * it is made (arrive-tree.ts), and one that is not cut then keeps
 * every tree after it waiting, as one made alone does: this says
 * which trees start together, never how one is made.
 */
export async function cutTogether(
	exec: Exec,
	trees: readonly HandedTree[],
	here: Here,
	from: string,
	cores = availableParallelism(),
): Promise<ReadonlySet<HandedTree>> {
	const none = new Set<HandedTree>();
	const most = Math.floor(cores / 2);
	const may = trees.filter((tree) => {
		if (!shapedForBeside(tree, trees)) return false;
		const path = underHome(tree.path, here.home);
		const placed = placedFor(
			path,
			here.home,
			here.trees,
			here.room?.trees,
			from,
		);
		return (
			!("refused" in placed) &&
			placed.lies === "broker" &&
			within(path, here.trees) &&
			!existsSync(path)
		);
	});
	if (may.length < 2 || most < 2) return none;
	const looked = new Map<string, Promise<string | undefined>>();
	const checkoutOf = (tree: HandedTree, path: string) => {
		const key = `${dirname(path)}\n${tree.origin}`;
		const found =
			looked.get(key) ?? guardedCheckoutOf(exec, path, tree.origin, here.home);
		looked.set(key, found);
		return found;
	};
	const cut = new Set<HandedTree>();
	await severalAtOnce(
		may.map((tree) => ({
			together: true,
			work: async () => {
				const path = underHome(tree.path, here.home);
				const checkout = await checkoutOf(tree, path);
				if (checkout === undefined) return undefined;
				const holder = await holderOf(exec, checkout, tree.branch);
				return holder === undefined ? tree : undefined;
			},
		})),
		ASKED_AT_ONCE,
		(tree) => {
			if (tree !== undefined && cut.size < most) cut.add(tree);
		},
	);
	return cut.size < 2 ? none : cut;
}
