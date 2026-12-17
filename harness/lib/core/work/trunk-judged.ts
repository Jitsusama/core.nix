/**
 * Which trunk a replay judges a branch's own commits by, and what
 * becomes of a replay where nothing says.
 *
 * A replay onto a branch that isn't trunk takes every commit that branch
 * lacks, so trunk's commits above it have to be told from the branch's
 * own (see `trunkCut` in `rebase.ts`). Origin's trunk told them, and a
 * tree with no view of it replayed whole. A tree cut with two remotes
 * and only the other one's trunk viewed did that to a branch with one
 * commit of its own, asked onto a sibling cut from an older trunk: 1,610
 * commits, trunk's own among them, halting on files the branch never
 * touched.
 *
 * So trunk is asked in this order: the one the caller names, origin's,
 * then the trunk of the one other remote that views one whose history
 * the branch shares. Another remote's trunk holds only what was pushed,
 * as origin's does; two of them name no one trunk, and a local trunk is
 * still not asked unless the caller names it. Where nothing says, the
 * commits the replay would take are counted before any moves, and past
 * {@link UNJUDGED_MOST} it is refused, naming the way on.
 *
 * A named trunk is the caller's word, judged by as it stands in the
 * tree: one behind the remote's leaves the remote's later commits on
 * the branch as its own.
 */

import type { Exec } from "../exec/index.ts";
import { ask, remoteTrunk } from "./tree-git.ts";

/**
 * The most commits a replay takes with no trunk to judge them by: far
 * past what a branch holds of its own, and far short of what trunk
 * gains between two branches cut from it days apart.
 */
export const UNJUDGED_MOST = 50;

/** How many commits, merges left out since a replay drops them, git counts. */
export async function counted(
	exec: Exec,
	treePath: string,
	revisions: readonly string[],
): Promise<number | undefined> {
	const said = await ask(exec, treePath, [
		"rev-list",
		"--count",
		"--no-merges",
		...revisions,
	]);
	const count = said === undefined ? Number.NaN : Number(said);
	return Number.isInteger(count) ? count : undefined;
}

/**
 * The trunks the tree at `treePath` views of remotes other than origin,
 * as refs, in git's order of its remotes. One whose history the branch
 * checked out shares none of is left out: a remote of another
 * repository's, kept beside this one, says nothing of this trunk.
 */
async function otherTrunks(exec: Exec, treePath: string): Promise<string[]> {
	const remotes = (await ask(exec, treePath, ["remote"])) ?? "";
	const others: string[] = [];
	for (const remote of remotes.split("\n")) {
		if (remote === "" || remote === "origin") continue;
		const trunk = await remoteTrunk(exec, treePath, remote);
		if (trunk === undefined) continue;
		const meets = await ask(exec, treePath, ["merge-base", "HEAD", trunk]);
		if (meets !== undefined) others.push(trunk);
	}
	return others;
}

/** The replay being judged: the branch, its base as named, and the base's commit. */
interface Replayed {
	branch: string;
	onto: string;
	ontoAt: string;
}

/**
 * What a replay of `replayed` in the tree at `treePath` judges trunk
 * by: the trunk `named`, else origin's, else the one other remote's the
 * tree views, as a ref or a name git reads. A name of spaces alone names
 * none. Where nothing says, the replay is `plain` and `unjudged` up to
 * {@link UNJUDGED_MOST} commits and `refused` past it, or where git
 * can't count them; so is a named trunk git would read as an option.
 */
export async function trunkJudgedBy(
	exec: Exec,
	treePath: string,
	{ branch, onto, ontoAt }: Replayed,
	asked?: string,
): Promise<
	| string
	| { kind: "plain"; unjudged: true }
	| { kind: "refused"; reason: string }
> {
	const named = asked?.trim() || undefined;
	if (named?.startsWith("-")) {
		return {
			kind: "refused",
			reason: `${named} opens with a dash, which git would read as an option rather than the trunk to judge by.`,
		};
	}
	const trunk = named ?? (await remoteTrunk(exec, treePath));
	if (trunk !== undefined) return trunk;
	const others = await otherTrunks(exec, treePath);
	const [other] = others;
	if (other !== undefined && others.length === 1) return other;
	const would = await counted(exec, treePath, ["HEAD", `^${ontoAt}`]);
	if (would !== undefined && would <= UNJUDGED_MOST) {
		return { kind: "plain", unjudged: true };
	}
	const many = would === undefined ? "the" : `the ${would}`;
	// One of the remote trunks the tree does view, where it views several.
	const such = other?.replace(/^refs\/remotes\//, "") ?? "main";
	return {
		kind: "refused",
		reason: `${branch} isn't replayed onto ${onto}: this tree has no remote trunk to judge by, or more than one, so which of ${many} commits ${onto} lacks are ${branch}'s own isn't known, and a replay of them all would carry trunk's as though they were. Name trunk with trunk, such as trunk:${such}, and only the commits above it are replayed.`,
	};
}
