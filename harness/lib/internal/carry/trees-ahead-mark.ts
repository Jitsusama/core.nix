/**
 * The mark a tree cut ahead of its carry bears (trees-ahead-cut.ts),
 * and an arrival taking such a tree up as its own.
 *
 * A tree cut ahead stands where its session's tree will arrive,
 * before that session has left, and holds nobody's work: a worktree
 * of a checkout the fence guards, on no branch, at the commit its
 * carry would stand on, with that commit's files. An arrival that found it with no
 * word of what it is would read a tree that stands there, fetch its
 * origin and settle it while every tree after it waited, or refuse
 * it. So the cut leaves a mark, and the arrival takes a marked tree
 * up as one it cut itself a moment before (arrive-tree.ts): its
 * commits, its branch and its changes beside the others', and taken
 * out again where it won't settle. Nothing is cut for it, so one of
 * the shape made beside the others is taken up beside them too,
 * where each once waited out the taking up of every tree before it:
 * 0.94 to 1.01 seconds for twenty on 18 December, before any was
 * given its commits.
 *
 * The mark lies in the folder git keeps for the worktree, inside the
 * checkout's own git folder, which the fence keeps from every fenced
 * command but one: a session is granted the folder git keeps for
 * each tree its records name it on, so it can mark a tree of its
 * own, and no other. That takes nothing from anyone else: a tree so
 * marked is taken away only where it holds no file git doesn't, and
 * taken up only by its own session's arrival. A `.git` file planted
 * in a tree names no such folder (tree-git.ts). It
 * says the session and the machine it was cut for and the commit it
 * was cut at. A tree is read as cut ahead only while its head still
 * is that commit, on no branch.
 *
 * The mark is taken off as an arrival takes the tree up, before
 * anything is written in it, so a tree that holds a session's work
 * is never read as one that holds nobody's.
 *
 * A tree cut ahead is taken away again where its carry never comes
 * (trees-ahead-cut.ts), and that may meet an arrival taking it up.
 * So each takes the mark first, which only one of them can do: the
 * arrival by removing it, the taking away by moving it to another
 * name, under which the tree is read as going. An arrival that
 * finds its tree going waits until it is gone, takes it out itself
 * where whoever began was stopped, and then cuts its own.
 *
 * Not held: that nothing was written in the tree since it was cut,
 * which the mark can't say. No fenced command writes there, since a
 * fence grants a session only the trees the records name it on, but
 * a sweep stopped halfway or a person's own hand may have. So its
 * files are read once it is taken up ({@link strayAhead}).
 */

import { existsSync, renameSync, unlinkSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as later } from "node:timers/promises";
import type { Exec } from "../../core/exec/index.ts";
import { readPlain } from "../../core/work/plain-file.ts";
import { guardsGitFolder } from "../fence/fence.ts";
import { errnoOf } from "../files/errno.ts";
import { isRecord } from "../record.ts";
import { real, treeGit, within } from "../sandbox/tree-git.ts";
import { writeWhole } from "../write-whole.ts";
import { type Cut, cutStanding, holderOf } from "./cut.ts";
import { shapedForBeside } from "./cut-beside.ts";
import { COMMIT, type HandedTree, underHome } from "./handover.ts";
import { messageOf } from "./message.ts";
import { gitIn, type ViewGit } from "./origin-view.ts";

/** The file, in the folder git keeps for a worktree, that marks it cut ahead. */
const MARK = "carry-ahead";

/** The name a mark is moved to while its tree is taken away. */
const GOING = `${MARK}.going`;

/** How long an arrival waits for a tree being taken away to be gone, in milliseconds. */
const GONE_WITHIN_MS = 5000;

/** How often it looks meanwhile. */
const LOOK_MS = 25;

/** The most of a mark that is read: it says three names and a time. */
const MARK_BYTES = 4096;

/** How many paths a tree's stray files are said by. */
const STRAYS_SAID = 3;

/** What a mark says: whose carry the tree was cut ahead of, and where it stands. */
export interface AheadMark {
	/** The session it was cut for. */
	readonly session: string;
	/** The machine that session runs on, which named it. */
	readonly from: string;
	/** The commit it was cut at. */
	readonly cut: string;
	/** When, as `Date.toISOString` says it. */
	readonly at: string;
}

/** A tree that stands cut ahead: its mark, and where git keeps it. */
export interface StandsAhead extends AheadMark {
	/** The folder git keeps for the worktree, which holds the mark. */
	readonly gitDir: string;
	/** The git folder of the checkout it was cut from. */
	readonly common: string;
}

/**
 * Marks the worktree git keeps in `gitDir` as cut ahead, as `mark`
 * says. Throws where the mark can't be written whole.
 */
export function markAhead(gitDir: string, mark: AheadMark): void {
	const { session, from, cut, at } = mark;
	writeWhole(
		join(gitDir, MARK),
		`${JSON.stringify({ session, from, cut, at })}\n`,
	);
}

/**
 * The tree at `path` as one that stands cut ahead: a worktree of a
 * checkout the fence guards under `home` that bears a mark and
 * still stands on no branch at the commit the mark names. Nothing
 * where it is anything else, read from the disk alone.
 */
export function standsAhead(
	path: string,
	home: string,
): StandsAhead | undefined {
	return markedAt(path, home, MARK);
}

/**
 * The tree at `path` as one cut ahead that is being taken away: as
 * {@link standsAhead} reads one, its mark moved to the name a
 * taking away gives it.
 */
export function goingAhead(
	path: string,
	home: string,
): StandsAhead | undefined {
	return markedAt(path, home, GOING);
}

/** What the mark named `name` says of the tree at `path`, as {@link standsAhead} reads one. */
function markedAt(
	path: string,
	home: string,
	name: string,
): StandsAhead | undefined {
	const own = treeGit(real(path), real(home));
	if (own === undefined) return undefined;
	if (!guardsGitFolder(real(own.common), real(home))) return undefined;
	const text = readPlain(join(own.gitDir, name), MARK_BYTES);
	if (text === undefined) return undefined;
	let said: unknown;
	try {
		said = JSON.parse(text);
	} catch {
		// A mark cut short says nothing, so its tree is read as any other.
		return undefined;
	}
	if (!isRecord(said)) return undefined;
	const { session, from, cut, at } = said;
	if (typeof session !== "string" || typeof from !== "string") {
		return undefined;
	}
	if (typeof cut !== "string" || !COMMIT.test(cut)) return undefined;
	if (typeof at !== "string") return undefined;
	// On a branch, or moved since, it is no longer as it was cut.
	if (readPlain(join(own.gitDir, "HEAD"), MARK_BYTES)?.trim() !== cut) {
		return undefined;
	}
	return { session, from, cut, at, gitDir: own.gitDir, common: own.common };
}

/**
 * Those of `trees`, each as its done file names it, that stand cut
 * ahead under `here`, added to `beside`, the trees an arrival makes
 * beside one another: such a tree has its files, so it keeps no
 * core busy as it is made and waits out no other. Only one of the
 * shape that is cut beside the others goes so (cut-beside.ts): one
 * whose branch meets another's, or that brings other branches or a
 * sparse checkout, goes alone as it always did.
 */
export function besideWithAhead(
	beside: ReadonlySet<HandedTree>,
	trees: readonly HandedTree[],
	here: { readonly home: string; readonly trees: string },
): ReadonlySet<HandedTree> {
	const ahead = trees.filter((tree) => {
		if (beside.has(tree) || !shapedForBeside(tree, trees)) return false;
		const path = underHome(tree.path, here.home);
		return (
			within(path, here.trees) && standsAhead(path, here.home) !== undefined
		);
	});
	return ahead.length === 0 ? beside : new Set([...beside, ...ahead]);
}

/**
 * Takes the mark of the tree `stands` names, off it or, where
 * `going`, to the name a tree being taken away bears: "taken", or
 * "another's" where the mark was no longer there, since whoever
 * took it first has the tree, or why it couldn't be.
 */
function markTaken(
	stands: Pick<StandsAhead, "gitDir">,
	going = false,
): "taken" | "another's" | { readonly why: string } {
	const mark = join(stands.gitDir, MARK);
	try {
		if (going) renameSync(mark, join(stands.gitDir, GOING));
		else unlinkSync(mark);
		return "taken";
	} catch (error) {
		return errnoOf(error) === "ENOENT"
			? "another's"
			: { why: messageOf(error) };
	}
}

/** Has git take out the tree at `path`, unless it holds a file git doesn't; answers why it stays, or nothing. */
async function removed(
	exec: Exec,
	stands: Pick<StandsAhead, "common">,
	path: string,
): Promise<string | undefined> {
	const gone = await exec("git", [
		`--git-dir=${stands.common}`,
		"worktree",
		"remove",
		path,
	]);
	return gone.code === 0
		? undefined
		: gone.stderr.trim() || `git exited ${gone.code}`;
}

/**
 * Takes away the tree that stands cut ahead at `path`, or that a
 * taking away stopped part way left going there, where it holds no
 * file git doesn't: git refuses one that does, which then stays,
 * marked as it was where this took its mark, and going as it was
 * found where another did, who may still be taking it out. Answers
 * "gone"; "another's" where an arrival took it up first, which is
 * then its session's; or why it stays.
 */
export async function aheadTakenOut(
	exec: Exec,
	stands: Pick<StandsAhead, "common" | "gitDir">,
	path: string,
): Promise<"gone" | "another's" | { readonly stays: string }> {
	const going = existsSync(join(stands.gitDir, GOING));
	if (!going) {
		const mine = markTaken(stands, true);
		if (mine === "another's") return mine;
		if (mine !== "taken") return { stays: mine.why };
	}
	const stays = await removed(exec, stands, path);
	if (stays === undefined || !existsSync(path)) return "gone";
	// Found going, its mark is whoever's moved it: put back by this, a
	// tree another is still taking out would read as standing whole.
	if (going) return { stays };
	try {
		renameSync(join(stands.gitDir, GOING), join(stands.gitDir, MARK));
	} catch {
		// It stays going, and whoever meets it next takes it out or says why not.
	}
	return { stays };
}

/**
 * Waits until the tree at `path`, which is being taken away, is
 * gone, and takes it out itself where it still stands going after
 * {@link GONE_WITHIN_MS}, as one whose taking away was stopped
 * does. Whoever began may be at it still, which fails a second
 * git, so it waits as long once more before it says so. Answers
 * why something stands there still, or nothing.
 */
async function goneFrom(
	exec: Exec,
	path: string,
	home: string,
): Promise<string | undefined> {
	const gone = async () => {
		const until = Date.now() + GONE_WITHIN_MS;
		while (existsSync(path) && Date.now() < until) await later(LOOK_MS);
		return !existsSync(path);
	};
	if (await gone()) return undefined;
	const going = goingAhead(path, home);
	if (going === undefined) return "it is no longer one being taken away";
	const stays = await removed(exec, going, path);
	return stays === undefined || (await gone()) ? undefined : stays;
}

/**
 * The tree that stands cut ahead at `path`, taken up for the carried
 * `tree` as one cut for it there: its mark taken off, and the cut it
 * is, so it settles and is taken out as one an arrival cut itself.
 * Nothing where no such tree of `tree`'s origin stands there, so it
 * is read as any tree that stands; or why it isn't taken.
 *
 * Where the checkout has `tree`'s branch checked out, a tree cut
 * there would share it, as one cut now would: it is refused in those
 * words, and one that is a checkout of its session's own has the
 * tree cut ahead taken out first, so it is made apart. So has one
 * that brings a sparse checkout, which a tree cut ahead, with every
 * file of its commit, is not.
 *
 * One whose taking away git refused stands marked again, and is
 * taken up after all: `again` is whether that is still to try.
 */
export async function takenUpAhead(
	exec: Exec,
	tree: HandedTree,
	path: string,
	here: { readonly home: string; readonly trees: string },
	again = true,
): Promise<Cut | { readonly why: string } | undefined> {
	if (!within(path, here.trees)) return undefined;
	// One being taken away is waited out, and the tree then cut as any is.
	const waited = async (): Promise<
		Cut | { readonly why: string } | undefined
	> => {
		const why = await goneFrom(exec, path, here.home);
		if (why === undefined) return undefined;
		if (again && standsAhead(path, here.home) !== undefined) {
			return takenUpAhead(exec, tree, path, here, false);
		}
		return {
			why: `A tree cut ahead of it there was being taken away and still stands: ${why}`,
		};
	};
	const stands = standsAhead(path, here.home);
	if (stands === undefined) {
		return goingAhead(path, here.home) === undefined ? undefined : waited();
	}
	if (tree.sparse !== undefined) {
		const out = await aheadTakenOut(exec, stands, path);
		if (out === "gone") return undefined;
		if (out === "another's") return waited();
		return {
			why: `A tree cut ahead of it stands there whole, where it brings a sparse checkout, and couldn't be taken out: ${out.stays}`,
		};
	}
	const git = gitIn(exec, path);
	if (
		(await git.said("config", "--get", "remote.origin.url")) !== tree.origin
	) {
		return undefined;
	}
	// As git names it, which is how the trees cut beside it name it.
	const checkout = await git.said(
		"rev-parse",
		"--path-format=absolute",
		"--git-common-dir",
	);
	if (checkout === undefined || real(checkout) !== real(stands.common)) {
		return undefined;
	}
	const holder = await holderOf(exec, checkout, tree.branch);
	if (holder !== undefined) {
		if (tree.own !== true) {
			return {
				why: `Its branch ${tree.branch} is checked out at ${holder}, which shares its branches, so it isn't moved from under it.`,
			};
		}
		const out = await aheadTakenOut(exec, stands, path);
		if (out === "gone") return undefined;
		if (out === "another's") return waited();
		return {
			why: `A tree cut ahead of it stands there and couldn't be taken out for its own: ${out.stays}`,
		};
	}
	const cut = await cutStanding(exec, checkout, tree.branch);
	if ("why" in cut) return cut;
	const mine = markTaken(stands);
	// Taken away under it: once that is gone, the tree is cut as any is.
	if (mine === "another's") return waited();
	if (mine !== "taken") {
		return {
			why: `The tree cut ahead of it there couldn't be taken up, its mark staying: ${mine.why}`,
		};
	}
	return { ...cut, ahead: true };
}

/**
 * Why the tree `git` runs in, taken up as cut ahead, holds what no
 * carry brought; nothing where it stands as it was cut. A file it
 * lacks is written again from what git holds of it, which loses
 * nothing. Anything else there is somebody's, written since the cut
 * by no fenced command: the tree is left as it is, and said.
 */
export async function strayAhead(git: ViewGit): Promise<string | undefined> {
	const read = await git.run(
		"status",
		"--porcelain",
		"--untracked-files=all",
		"--no-renames",
	);
	if (read.code !== 0) {
		return `The tree cut ahead of it there couldn't be read: ${read.stderr.trim() || `git exited ${read.code}`}`;
	}
	const lines = read.stdout.split("\n").filter((line) => line !== "");
	if (lines.length === 0) return undefined;
	const strays = lines.filter((line) => !line.startsWith(" D "));
	if (strays.length === 0) {
		const put = await git.run("checkout", "-q", "--", ".");
		return put.code === 0
			? undefined
			: `The tree cut ahead of it there lacks ${lines.length} of its files, and git couldn't write them again: ${put.stderr.trim()}`;
	}
	const named = strays
		.slice(0, STRAYS_SAID)
		.map((line) => line.slice(3))
		.join(", ");
	const more =
		strays.length > STRAYS_SAID
			? ` and ${strays.length - STRAYS_SAID} more`
			: "";
	return `The tree cut ahead of it there holds what no carry brought (${named}${more}), so nothing is written over it: it stands there unmarked, to be read and taken out by hand before arriving again.`;
}
