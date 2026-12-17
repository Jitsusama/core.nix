/**
 * Which checkout of its own a settle may let go: a tree a hypha cut on
 * a cloud room, and how it goes.
 *
 * A room's trees are repositories of their own that borrow the room's
 * store, so git calls each a checkout of its own, as it calls one a
 * person made. A settle that kept every such checkout kept every tree
 * a moved session left on a room, for good: one held 42.7 GB a day
 * after its session had gone. So a checkout of its own is let go where
 * three signs say a hypha cut it for itself (KP0L6A, 17 December): it
 * is the `src` of a folder lying right in the room's folder of trees,
 * that folder carries the mark a hypha's cut leaves in it, and the
 * mark names the hypha the session was carried for. Any sign missing,
 * it stays as before, and its line says which. The mark is written by
 * the room's tree provider, which is no part of this package: the
 * hypha's id in small letters, on a line.
 *
 * It then goes only as a worktree does, by the checks settle.ts makes
 * of one. More is asked here, since a worktree let go leaves its
 * repository and this takes it: no name in it but the branch carried
 * may hold a commit that no remote's branch there has, it may have no
 * worktree of its own beside it, and no repository may lie in it two
 * folders deep, which is as deep as a carry looks for one to tell its
 * session of (stays-unnamed.ts). One that fails these stays, as every
 * checkout of its own did before, and holds no other tree back.
 *
 * It is moved aside in its folder before it is removed, so a removal
 * cut short leaves no half a tree at its place: what is left lies
 * under another name there, and a settle that finds the tree gone
 * takes it, or says that it still won't go.
 *
 * What it costs: a commit only the repository's own log of where its
 * names stood still reaches goes with it, as it would at a prune; and
 * a repository deeper in it than two folders goes with it unseen.
 * Known wrong: the signs and the done file are all written where a
 * fenced command on a room can write, so one can have another
 * hypha's tree let go; it could remove that tree itself, which the
 * same reach gives it.
 */

import {
	closeSync,
	constants,
	existsSync,
	fstatSync,
	lstatSync,
	openSync,
	readdirSync,
	readFileSync,
	realpathSync,
	renameSync,
	rmdirSync,
	unlinkSync,
} from "node:fs";
import { basename, dirname, join } from "node:path";
import { count } from "../../ui/count.ts";
import { removeNamedIn } from "../files/remove-tree.ts";
import { heldFolder, NOT_HELD, saidOfHeld } from "./held-folder.ts";
import type { RoomTrees } from "./room-git.ts";

/** The file a hypha's cut leaves in its tree's folder, naming the tree it cut. */
const MARK = ".quest";

/** The folder a room's tree keeps its checkout in. */
const CHECKOUT = "src";

/** The name a checkout is moved aside under, in its folder, to be removed. */
const GOING = ".let-go";

/** The longest a mark is read: a hypha's id is far shorter. */
const MARK_BYTES = 200;

/** A checkout of its own, as a settle finds it. */
export type OwnCheckout =
	/** A tree the hypha cut on this room, in the folder `top`. */
	| { readonly top: string }
	/** One that stays, with which sign it lacks; none said off a room. */
	| { readonly why?: string };

/** The hypha a carry is of: the one its handover folder lies in the scratch of. */
export function hyphaOf(from: string): string {
	return basename(dirname(dirname(from)));
}

/** A path as the disk names it, links followed, or nothing where none lies there. */
function real(path: string): string | undefined {
	try {
		return realpathSync(path);
	} catch {
		// Nothing there to follow: it lies nowhere.
		return undefined;
	}
}

/**
 * What the mark in `top` says, or nothing where no file of its own is
 * the mark: it is opened as a file and never through a link, and what
 * was opened is what is read, so nothing put in its place since leads
 * the read elsewhere or holds it.
 */
function markIn(top: string): string | undefined {
	let file: number | undefined;
	try {
		file = openSync(
			join(top, MARK),
			constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK,
		);
		const found = fstatSync(file);
		if (!found.isFile() || found.size > MARK_BYTES) return undefined;
		return readFileSync(file, "utf8").trim();
	} catch {
		// Not there, a link, or not ours to read: the folder carries no mark.
		return undefined;
	} finally {
		if (file !== undefined) closeSync(file);
	}
}

/**
 * Whether the checkout of its own at `folder` is a tree `hypha` cut on
 * `room`, by the three signs; else that it stays, and why where the
 * machine is a room. `named` is the hypha its done file names, which a
 * fenced command may have written: where it is another, it stays.
 */
export function ownCheckout(
	folder: string,
	{ hypha, named }: { readonly hypha: string; readonly named: string },
	room: RoomTrees | undefined,
): OwnCheckout {
	if (room === undefined) return {};
	const at = real(folder);
	const trees = real(room.trees);
	if (
		at === undefined ||
		trees === undefined ||
		basename(at) !== CHECKOUT ||
		dirname(dirname(at)) !== trees
	) {
		return {
			why: "It is a checkout of its own that does not lie directly in this room's folder of trees, so it stays as one a person made.",
		};
	}
	if (named !== hypha) {
		return {
			why: `It is a checkout of its own, and its done file names another hypha than ${hypha}, in whose scratch that file lies, so it stays.`,
		};
	}
	const top = dirname(at);
	const marked = markIn(top);
	if (marked === undefined) {
		return {
			why: "It is a checkout of its own whose folder carries no mark of a hypha that cut it, so it stays as one a person made.",
		};
	}
	if (marked.toLowerCase() !== hypha.toLowerCase()) {
		return {
			why: `It is a checkout of its own whose folder's mark names another hypha than ${hypha}, the one this session was carried for, so it stays.`,
		};
	}
	return { top };
}

/** git in a tree: what it printed, or nothing where it failed. */
type Ask = (...args: string[]) => Promise<string | undefined>;

/**
 * Why a tree's own repository holds more than the carry took, or
 * nothing: a commit under a name there that neither a remote's branch
 * nor `head`, the commit the carry took the tree at, reaches. Only
 * its own: another tree's commit is one this repository may lack,
 * and git fails the walk on a commit it lacks.
 */
export async function heldUnderOtherNames(
	ask: Ask,
	head: string,
): Promise<string | undefined> {
	const said = await ask(
		"rev-list",
		"--count",
		"--all",
		"--not",
		"--remotes",
		head,
	);
	// Anything but a number is no answer: an empty one would read as none.
	if (said === undefined || !/^\d+$/.test(said)) {
		return "git couldn't say what its repository holds under its other names.";
	}
	const held = Number(said);
	return held === 0
		? undefined
		: `Its repository holds ${count(held, "commit")} under other names than the branch carried that no remote's branch there has and the carry didn't take.`;
}

/**
 * Why a tree's repository would leave a worktree of its own without
 * it, or nothing where it has none beside the tree.
 */
export async function worktreesBeside(ask: Ask): Promise<string | undefined> {
	const said = await ask("worktree", "list", "--porcelain");
	if (said === undefined)
		return "git couldn't list its repository's worktrees.";
	const beside =
		said.split("\n").filter((line) => line.startsWith("worktree ")).length - 1;
	return beside > 0
		? `Its repository has ${count(beside, "worktree")} of ${beside === 1 ? "its" : "their"} own beside it, which would be left without it, so it stays.`
		: undefined;
}

/** Whether `folder` holds a `.git` of its own, whatever that is. */
const holdsGit = (folder: string): boolean => existsSync(join(folder, ".git"));

/** The folders right in `folder`, links left out; none where it can't be read. */
function foldersIn(folder: string): string[] {
	try {
		return readdirSync(folder, { withFileTypes: true })
			.filter((entry) => entry.isDirectory() && entry.name !== ".git")
			.map((entry) => join(folder, entry.name));
	} catch {
		// Not ours to read: nothing in it is looked at, as a carry's own
		// look passes it by.
		return [];
	}
}

/**
 * Why a repository in the tree at `folder` would go with it, or
 * nothing: one git keeps for a submodule, or one lying in a folder of
 * it, two deep.
 */
export function repositoryIn(folder: string): string | undefined {
	const lies = (at: string) =>
		`A repository of its own lies in it at ${at}, which the carry didn't take.`;
	const modules = join(folder, ".git", "modules");
	if (foldersIn(modules).length > 0) return lies(modules);
	for (const one of foldersIn(folder)) {
		if (holdsGit(one)) return lies(one);
		const deeper = foldersIn(one).find(holdsGit);
		if (deeper !== undefined) return lies(deeper);
	}
	return undefined;
}

/**
 * Removes the folder `top` of a room's tree where nothing but its mark
 * lies in it; a folder holding anything else stays with its mark. It
 * is taken by name, as an empty folder is or not at all, so a link in
 * its place is left.
 */
function tidyTop(top: string): void {
	try {
		if (readdirSync(top).every((name) => name === MARK)) {
			unlinkSync(join(top, MARK));
			rmdirSync(top);
		}
	} catch {
		// The checkout is gone, which is what was asked: a folder left
		// with its mark alone holds nothing of anyone's work.
	}
}

/**
 * Removes the checkout of the room's tree in `top`, and the folder
 * with its mark where nothing else lies in it; answers why it didn't
 * go whole, or nothing once the checkout is gone. The folder is held
 * open, and the checkout is moved aside in it and removed by its one
 * name there, so a link a fenced command puts on the way turns
 * neither the move nor the removal elsewhere (held-folder.ts).
 */
export function letRoomTreeGo(top: string): string | undefined {
	const held = heldFolder(top);
	if (held === undefined) return `${top} ${NOT_HELD}.`;
	try {
		// What an earlier removal cut short left under the name goes first.
		removeNamedIn(held.at, GOING);
		renameSync(join(held.at, CHECKOUT), join(held.at, GOING));
	} catch (error) {
		held.close();
		return `It wouldn't go: ${saidOfHeld(held, top, error)}`;
	}
	return removeGoing(held, top);
}

/**
 * Removes what was moved aside in the held folder of `top`, and the
 * folder with its mark where nothing else lies in it; closes the
 * hold, and answers why it didn't go whole.
 */
function removeGoing(
	held: NonNullable<ReturnType<typeof heldFolder>>,
	top: string,
): string | undefined {
	try {
		removeNamedIn(held.at, GOING);
	} catch (error) {
		return `It wouldn't go whole (${saidOfHeld(held, top, error)}); what is left of it lies at ${join(top, GOING)}, and a settle after this one takes it.`;
	} finally {
		held.close();
	}
	tidyTop(top);
	return undefined;
}

/**
 * The folder of a room's tree that stood at `folder` and is gone,
 * where a removal cut short left part of it there and the folder is
 * still the hypha's by the three signs; nothing otherwise, so what
 * lies under that name in any other folder is never taken.
 */
export function leftOf(
	folder: string,
	hypha: string,
	room: RoomTrees | undefined,
): string | undefined {
	const top = real(dirname(folder));
	const trees = room === undefined ? undefined : real(room.trees);
	if (top === undefined || trees === undefined || dirname(top) !== trees)
		return undefined;
	if (basename(folder) !== CHECKOUT) return undefined;
	if (markIn(top)?.toLowerCase() !== hypha.toLowerCase()) return undefined;
	return lstatSync(join(top, GOING), { throwIfNoEntry: false }) === undefined
		? undefined
		: top;
}

/**
 * Takes what a removal cut short left in `top` ({@link leftOf});
 * answers why it still didn't go whole, or nothing once it is gone.
 */
export function takeLeft(top: string): string | undefined {
	const held = heldFolder(top);
	return held === undefined ? `${top} ${NOT_HELD}.` : removeGoing(held, top);
}
