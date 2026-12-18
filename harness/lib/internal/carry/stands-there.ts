/**
 * What an arrival reads of the place a tree is bound for before it
 * writes anything there: what shares its branch, whether a fenced
 * session may have a checkout made, which git reads a tree that
 * stands there, and whether that tree is one of its origin with
 * nothing of its own changed.
 *
 * [`arrive-tree.ts`](arrive-tree.ts) refuses a tree by each, and
 * [`lands.ts`](lands.ts) says the same refusals before the session
 * quits where it runs, so each is judged here once: a rule written
 * twice would have a machine say yes to a tree its arrival then
 * refuses.
 */

import { join } from "node:path";
import type { Exec } from "../../core/exec/index.ts";
import { guardsGitFolder } from "../fence/fence.ts";
import { NOT_ENTERED } from "../sandbox/nested-gits.ts";
import { ownSettingsAside } from "../sandbox/own-settings.ts";
import { real, treeGit, within } from "../sandbox/tree-git.ts";
import { holderOf } from "./cut.ts";
import { unrunInFence } from "./fenced-git.ts";
import type { HandedTree } from "./handover.ts";
import { gitIn, type ViewGit } from "./origin-view.ts";
import { guardedCheckoutOf } from "./twin.ts";

/** What shares the branches of a tree made in the work broker's trees. */
interface Sharing {
	/** The checkout the fence guards that the tree would be cut from. */
	readonly checkout: string | undefined;
	/** The checkout or worktree of it that has the tree's branch checked out. */
	readonly holder: string | undefined;
}

/**
 * The guarded checkout of `tree`'s origin that a tree at `path`, in
 * the work broker's trees, would be cut from, and what has its branch
 * checked out there. A tree cut beside that one shares its branches,
 * so settling it would move the branch from under its holder.
 */
export async function sharedAt(
	exec: Exec,
	tree: Pick<HandedTree, "origin" | "branch">,
	path: string,
	home: string,
): Promise<Sharing> {
	const checkout = await guardedCheckoutOf(exec, path, tree.origin, home);
	const holder =
		checkout === undefined
			? undefined
			: await holderOf(exec, checkout, tree.branch);
	return { checkout, holder };
}

/**
 * Why no clone is made for a session at a place where nothing
 * stands: it runs `fenced` and its place lies `among` the checkouts a
 * fence guards, or its fence is a `strict` one; nothing where one is.
 */
export function noCloneFor(
	fenced: boolean,
	strict: boolean | undefined,
	among: boolean,
): "among" | "strict" | undefined {
	if (!fenced) return undefined;
	if (among) return "among";
	return strict === true ? "strict" : undefined;
}

/**
 * Whether the tree that stands at `path` is a checkout the fence
 * guards or a worktree of one, read from the disk alone: its settings
 * and its origin are then the person's, which no fenced command
 * writes, so the arrival's own git runs there as it does where it
 * cuts one.
 */
function standsGuarded(path: string, home: string): boolean {
	const top = real(path);
	const own = real(home);
	if (guardsGitFolder(join(top, ".git"), own)) return true;
	const common = treeGit(top, own)?.common;
	return common !== undefined && guardsGitFolder(real(common), own);
}

/**
 * The git a tree that stands at `path` is read and written through:
 * the arrival's own `exec` where its session runs in no fence or the
 * tree stands guarded, and else one `inside` the session's fence,
 * since a fenced session writes that tree's settings.
 */
export function gitThere(
	exec: Exec,
	path: string,
	home: string,
	inside: ((folder: string) => Exec) | undefined,
): ViewGit {
	return gitIn(
		inside === undefined || standsGuarded(path, home) ? exec : inside(path),
		path,
	);
}

/** Folders no fenced command writes: a program a machine's setting names whole under one is the machine's. */
const MACHINES_OWN = ["/nix/store", "/etc", "/usr"];

/**
 * The git a tree that stands at `path` is looked at through, for a
 * look that writes nothing and that another machine asks for
 * ([`lands.ts`](lands.ts)): git is told to leave its own index as it
 * is, and, where the tree doesn't stand guarded, runs with its
 * repository's own settings put aside and enters no repository inside
 * it, as pi's git does on a room (own-settings.ts, nested-gits.ts).
 * Whoever asks names the tree and says whether its session runs in a
 * fence, so neither chooses a program this machine's account starts.
 * Nothing where those settings can't be read, or name a program that
 * can't be put aside: nothing of that tree is read.
 */
export function looksThere(
	exec: Exec,
	path: string,
	home: string,
): ViewGit | undefined {
	let aside: readonly string[] = [];
	if (!standsGuarded(path, home)) {
		const own = ownSettingsAside(path, ["-C", path], {
			written: (named) => !MACHINES_OWN.some((root) => within(named, root)),
		});
		if ("refused" in own) return undefined;
		aside = [...own.args, ...NOT_ENTERED];
	}
	const told = [...aside, "--no-optional-locks"];
	return gitIn(
		(command, args) =>
			exec(command, command === "git" ? [...told, ...args] : args),
		path,
	);
}

/** Why what stands at a tree's place is no tree of its origin, as its arrival says it. */
interface NotItsTree {
	/** It couldn't be read in a fence, is no git tree of its own, or has another origin. */
	readonly is: "unread" | "other" | "origin";
	readonly why: string;
}

/**
 * Why what stands at `path` is no git tree of its own with the
 * origin `origin`, as `git` reads it; nothing where it is one.
 */
export async function notTreeOf(
	git: ViewGit,
	path: string,
	origin: string,
): Promise<NotItsTree | undefined> {
	const asked = await git.run("rev-parse", "--show-toplevel");
	// A fence that ran nothing says nothing of what stands there.
	const unrun = unrunInFence(asked);
	if (unrun !== undefined) {
		return { is: "unread", why: `It couldn't be read: ${unrun}` };
	}
	// A fenced git's answer is its session's word, and may name nothing.
	const top = asked.code === 0 ? real(asked.stdout.trim()) : undefined;
	if (top === undefined || top !== real(path)) {
		return {
			is: "other",
			why: "Something is already there that isn't a git tree of its own.",
		};
	}
	const named = await git.said("config", "--get", "remote.origin.url");
	return named === origin
		? undefined
		: {
				is: "origin",
				why: `The tree already there has another origin, ${named ?? "none"}.`,
			};
}

/** Whether the tree `git` reads holds a change or a file no commit has. */
export async function changedThere(git: ViewGit): Promise<boolean> {
	return (
		(await git.said("status", "--porcelain", "--untracked-files=all")) !== ""
	);
}
