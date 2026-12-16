/**
 * The trees a carry brought to a hypha on this machine, and giving
 * one back as the hypha ends.
 *
 * An arrival files each tree it makes in the work tool's records as
 * the carry's own, held by the session that came and no process
 * (../../carry/arrival-holds.ts). No provider is registered for such a
 * record, so no sweep and no release took it, and the hypha's sealing
 * pruned only what the hypha cut here: a carried tree stood on the
 * machine it came to for good, which on a cloud machine is disk
 * nothing gave back.
 *
 * So a hypha's end asks after them. A tree is the hypha's where a
 * carry's record names one of its sessions, or stands at a folder the
 * hypha lists among its trees: a hypha keeps a session's record only
 * so long, and its list of trees for good. It is taken only where
 * every doubt is settled by this machine's own files and by git:
 *
 * - Every session the record names is the hypha's, or the hypha
 *   lists the folder. A session of another's on a folder the hypha
 *   doesn't list is that one's claim, which this hypha's end doesn't
 *   end.
 * - The record says which folder its arrival made, and that folder
 *   stands there still (../../carry/stands-as.ts). An arrival that
 *   fetched into a folder that stood before says none, and such a
 *   folder may be the person's own.
 * - Git reads a tree of its own there, with nothing uncommitted, and
 *   no commit its HEAD reaches that no remote-tracking ref does. A
 *   repository of its own is held to the same for every branch, and
 *   to no stash and no worktree cut from it, since those go with it;
 *   a worktree's branch and stash stay in the checkout it was cut
 *   from.
 *
 * It goes as what it is: a worktree by `git worktree remove` in its
 * checkout, unforced, and a repository of its own removed whole. Its
 * record is forgotten once its folder is gone. Anything short of that
 * leaves the tree and its record as they were, with why.
 *
 * Known wrong: what git ignores in the tree goes with it unsaid, as
 * at a release of a tree the hypha cut. A remote-tracking ref is the
 * tree's own word of what a remote holds, so a ref written by hand
 * lets its commits go. A repository whose removal fails part way is
 * left part removed, said so, with its record. Only this machine's
 * records are read, so a tree left on a machine its session was
 * carried on from stands there until that machine's own hypha ends.
 */

import { lstatSync, realpathSync } from "node:fs";
import { join } from "node:path";
import type { Exec } from "../../../core/exec/index.ts";
import type { HeldTree } from "../../../core/work/broker.ts";
import { createTreeMemory } from "../../../core/work/memory.ts";
import { oneLine } from "../../../mesh/one-line.ts";
import { count, verb } from "../../../ui/count.ts";
import { arrivedOf } from "../../carry/arrival-holds.ts";
import { standsAs } from "../../carry/stands-as.ts";
import { removeTreeOff } from "../../files/remove-tree.ts";
import { CARRIED, treeRecordDir } from "../../work-records.ts";

/** How long one git call may take as a carried tree is judged or removed. */
export const GIVE_BACK_GIT_MS = 60_000;

/** A tree a carry brought that names a session of the hypha's. */
export interface CarriedHere {
	readonly path: string;
	/** Why it isn't the hypha's alone, where its record names another's session. */
	readonly others?: string;
}

/** The carry's own records in `dir`, or none where they can't be read. */
function carried(dir: string): HeldTree[] {
	try {
		return createTreeMemory(dir)
			.recall()
			.filter((tree) => tree.providerId === CARRIED);
	} catch {
		// Unread, so no tree is known to be a carry's, and none is taken.
		return [];
	}
}

/**
 * The trees a carry brought to this machine that are a hypha's: those
 * whose records name one of `sessions`, its own, and those standing
 * at one of `listed`, the folders its list of trees names here, each
 * once by its folder.
 */
export function carriedTo(
	sessions: readonly string[],
	listed: readonly string[] = [],
	dir: string = treeRecordDir(),
): CarriedHere[] {
	const ours = new Set(sessions);
	const lists = new Set(listed.map(real));
	const found = new Map<string, CarriedHere>();
	for (const { path, sessions: named = [] } of carried(dir)) {
		const claimed = lists.has(real(path));
		if (!claimed && !named.some((one) => ours.has(one))) continue;
		const other = claimed ? undefined : named.find((one) => !ours.has(one));
		const others =
			other === undefined
				? found.get(path)?.others
				: `its record names a session that isn't this hypha's, ${oneLine(other)}`;
		found.set(path, { path, ...(others === undefined ? {} : { others }) });
	}
	return [...found.values()];
}

/** Where `path` really stands, or `path` where that can't be asked. */
function real(path: string): string {
	try {
		return realpathSync(path);
	} catch {
		// Compared as written.
		return path;
	}
}

/** Whether the tree at `path` is a repository of its own, not a worktree. */
function ownsItsGit(path: string): boolean {
	try {
		return lstatSync(join(path, ".git")).isDirectory();
	} catch {
		// Nothing there to look at: git has answered for it already.
		return false;
	}
}

/**
 * Gives the carried tree at `path` back, where the header's every
 * check holds: answers nothing once its folder is gone and its record
 * forgotten, and otherwise why it stands, changing nothing but where
 * the removal itself failed part way.
 */
export async function givenBack(
	path: string,
	exec: Exec,
	dir: string = treeRecordDir(),
): Promise<string | undefined> {
	const records = carried(dir).filter((tree) => tree.path === path);
	const stands = standsAs(path);
	const made = records.some((tree) => {
		const { stood } = arrivedOf(tree);
		return stood !== undefined && stood === stands;
	});
	if (!made) {
		return "its record doesn't say an arrival made the folder that stands there";
	}
	// A fenced command may have written the tree's settings, so nothing
	// they name is run.
	const git = (...args: string[]) =>
		exec("git", ["-C", path, "-c", "core.fsmonitor=false", ...args]);
	const said = async (...args: string[]) => {
		const result = await git(...args);
		return result.code === 0 ? result.stdout.trim() : undefined;
	};
	const top = await said("rev-parse", "--show-toplevel");
	if (top === undefined || real(top) !== real(path)) {
		return "git reads no tree of its own there";
	}
	const changed = await said("status", "--porcelain");
	if (changed === undefined) return "git couldn't say what it holds";
	if (changed !== "") return "it holds uncommitted work";
	const own = ownsItsGit(path);
	const ahead = await said(
		"rev-list",
		"--count",
		"HEAD",
		...(own ? ["--branches"] : []),
		"--not",
		"--remotes",
	);
	const unpushed =
		ahead === undefined ? Number.NaN : Number.parseInt(ahead, 10);
	if (Number.isNaN(unpushed)) {
		return "git couldn't say whether its commits are on a remote";
	}
	if (unpushed > 0) {
		return `${count(unpushed, "commit")} on it ${verb(unpushed, "is", "are")} on no remote`;
	}
	const why = await (own ? removedWhole(path, said) : uncut(path, said, git));
	if (why !== undefined) return why;
	createTreeMemory(dir).forget(path);
	return undefined;
}

type Said = (...args: string[]) => Promise<string | undefined>;

/**
 * Removes the repository at `path` whole, where it holds no stash and
 * no worktree is cut from it; answers why it stands, or nothing once
 * it is gone.
 */
async function removedWhole(
	path: string,
	said: Said,
): Promise<string | undefined> {
	const stash = await said("stash", "list");
	if (stash === undefined) return "git couldn't say whether it holds a stash";
	if (stash !== "") return "it holds a stash";
	const trees = await said("worktree", "list", "--porcelain");
	if (trees === undefined) {
		return "git couldn't say which worktrees are cut from it";
	}
	if (trees.split("\n").filter((l) => l.startsWith("worktree ")).length > 1) {
		return "another worktree is cut from it";
	}
	try {
		await removeTreeOff(path);
	} catch (error) {
		const why = error instanceof Error ? error.message : String(error);
		return `it couldn't be removed whole, and what is left of it holds nothing unpushed: ${oneLine(why)}`;
	}
	return undefined;
}

/**
 * Removes the worktree at `path` from the checkout it was cut from,
 * unforced, leaving its branch there; answers why it stands, or
 * nothing once it is gone.
 */
async function uncut(
	path: string,
	said: Said,
	git: (...args: string[]) => ReturnType<Exec>,
): Promise<string | undefined> {
	const common = await said(
		"rev-parse",
		"--path-format=absolute",
		"--git-common-dir",
	);
	if (common === undefined) return "git couldn't say which checkout cut it";
	const gone = await git("--git-dir", common, "worktree", "remove", path);
	return gone.code === 0
		? undefined
		: `git wouldn't remove the worktree: ${oneLine(gone.stderr || gone.stdout)}`;
}
