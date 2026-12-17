/**
 * The trees arrivals put aside on a room
 * ([`earlier-tree.ts`](earlier-tree.ts)), listed as kept work a sweep
 * may take once past its days (`lib/core/work/kept-work/goes.ts`).
 *
 * A session carried back to a room with work since it left has the
 * tree it left there renamed whole into the room's folder for trees
 * put aside, and nothing ever removed one: each return with work
 * since cost the room one more checkout's files for good. By the
 * ruling of 16 December each is kept thirty days and then goes, as
 * other work kept for an ended session does, and the session is told
 * so as it arrives.
 *
 * A tree put aside is named for its place among the room's trees and
 * the moment it was moved, which its name carries. Its days are
 * counted from that moment, or from the last time its own git moved
 * where that is later, so one somebody went back to and committed in
 * starts its thirty days again. It stays a run more while a process
 * works in it or holds a file of it open, a session's folder lies in
 * it, the machine can't say, or its git moved since it was listed;
 * and past its days while a living hypha lists the tree at the place
 * it was put aside from, which is the carried session's own tree by
 * then. A hypha's record spells a tree by its links or as they lead,
 * and a home as `~`, so its place is read both as it is spelled and
 * where it really stands, against the room's trees read both ways:
 * a match either way keeps.
 *
 * A folder an arrival moved that turned out not to be its tree, and
 * couldn't be moved back, lies there under the same name and goes as
 * an earlier tree does. What it costs is that such a folder, which
 * may be another session's work, is told to the person with no days
 * said: it takes a fenced command winning a race and a rename back
 * failing.
 *
 * It is removed through the folder for trees put aside held open, by
 * its one name in it, so a link put above that folder since leads
 * the removal nowhere. Nothing in it is read, by git or otherwise,
 * but the dates of three files of its git folder: it is a tree every
 * fenced command on the room could write before it was put aside.
 */

import { lstatSync, readdirSync, realpathSync } from "node:fs";
import { homedir } from "node:os";
import { join, relative, sep } from "node:path";
import { treeMovedAt } from "../../core/work/in-use.ts";
import type { KeptWork } from "../../core/work/kept-work/goes.ts";
import { removeNamedIn } from "../files/remove-tree.ts";
import { heldFolder, NOT_HELD, OPEN_FILES } from "./held-folder.ts";

/** A tree put aside, as putting aside names one: its place, and the moment. */
const EARLIER = /^(.+)\.earlier-(\d{1,16})$/;

/** Where the trees put aside lie, and what says a process works in one. */
export interface EarlierKeptAsk {
	/** The room's folder for trees put aside. */
	readonly aside: string;
	/**
	 * The room's folder of trees, which a tree's place is said under;
	 * where none is given no hypha's tree is read as one's place.
	 */
	readonly trees?: string;
	/** The paths among those given that something works in; nothing where the machine can't say. */
	readonly busyAmong?: (
		paths: readonly string[],
	) => Promise<ReadonlySet<string> | undefined>;
	/** Where open files are named, or null for a system that names none. */
	readonly open?: string | null;
}

/** Where `path` really stands, or `path` itself where that can't be asked. */
function realOf(path: string): string {
	try {
		return realpathSync(path);
	} catch {
		// Gone or shut: it is known as it is spelled.
		return path;
	}
}

/** `path` as a hypha's record spells it, a home's `~` spelled out. */
function spelledOut(path: string): string {
	return path === "~" || path.startsWith("~/")
		? join(homedir(), path.slice(1))
		: path;
}

/**
 * Whether `tree`, as a hypha lists it, lies at `place` among the
 * room's `trees`, read as each is spelled and where each really
 * stands. A place is said as putting aside wrote it, so a path is
 * compared written the same way and none is parted at a plus its own
 * name holds.
 */
function liesAt(trees: string, tree: string, place: string): boolean {
	const spelled = spelledOut(tree);
	return [trees, realOf(trees)].some((root) =>
		[spelled, realOf(spelled)].some(
			(at) => relative(root, at).split(sep).join("+") === place,
		),
	);
}

/** Whether `path` is a folder, not a link to one. */
function isOwnFolder(path: string): boolean {
	return lstatSync(path, { throwIfNoEntry: false })?.isDirectory() === true;
}

/**
 * Why the tree at `path`, listed as made at `listed`, stays this run,
 * or nothing.
 */
async function staysFor(
	ask: EarlierKeptAsk,
	path: string,
	listed: number,
): Promise<string | undefined> {
	if (treeMovedAt(path) > listed) return "its git moved since it was listed";
	if (ask.busyAmong === undefined) {
		return "nothing was given to say whether a process works in it";
	}
	const real = realpathSync(path);
	const busy = await ask.busyAmong([real]);
	if (busy === undefined) {
		return "the machine can't say whether a process works in it";
	}
	return busy.has(real) ? "a process works in it" : undefined;
}

/** Remove the tree named `name` in the folder for trees put aside. */
function take(ask: EarlierKeptAsk, name: string): void {
	const folder = heldFolder(
		ask.aside,
		ask.open === undefined ? OPEN_FILES : ask.open,
	);
	if (folder === undefined) {
		throw new Error(
			`the folder for trees put aside, ${ask.aside}, ${NOT_HELD}`,
		);
	}
	try {
		removeNamedIn(folder.at, name);
	} finally {
		folder.close();
	}
}

/**
 * Every tree put aside in `ask.aside`, as kept work; none where that
 * is no folder of its own or can't be listed, as on a machine that
 * is no room. A folder there whose name is no tree's put aside is
 * nobody's here to take, and is left out.
 */
export function earlierTreesKept(ask: EarlierKeptAsk): KeptWork[] {
	if (!isOwnFolder(ask.aside)) return [];
	let names: string[];
	try {
		names = readdirSync(ask.aside, { withFileTypes: true })
			.filter((entry) => entry.isDirectory())
			.map((entry) => entry.name)
			.sort();
	} catch {
		// Unlisted, so nothing in it is counted or taken.
		return [];
	}
	return names.flatMap((name) => {
		const named = EARLIER.exec(name);
		if (named === null) return [];
		const [, place = "", moment = ""] = named;
		const path = join(ask.aside, name);
		const madeAt = Math.max(Number(moment), treeMovedAt(path));
		const trees = ask.trees;
		return [
			{
				kind: "tree",
				name: path,
				madeAt,
				...(trees === undefined
					? {}
					: { keptFrom: (tree: string) => liesAt(trees, tree, place) }),
				staysFor: () => staysFor(ask, path, madeAt),
				take: () => take(ask, name),
			},
		];
	});
}
