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
 * then the trunk of the one other remote that views one. Another
 * remote's trunk holds only what was pushed, as origin's does; two of
 * them name no one trunk, and a local trunk is still not asked unless
 * the caller names it. Where nothing says, the commits the replay would
 * take are counted before any moves, and past {@link UNJUDGED_MOST} it
 * is refused, naming the way on.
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
 * The remote trunk the tree at `treePath` views: origin's, or else the
 * trunk of the one other remote that views one. Nothing where none
 * does, or where more than one other remote does.
 */
async function viewedTrunk(
	exec: Exec,
	treePath: string,
): Promise<string | undefined> {
	const origins = await remoteTrunk(exec, treePath);
	if (origins !== undefined) return origins;
	const remotes = (await ask(exec, treePath, ["remote"])) ?? "";
	const others: string[] = [];
	for (const remote of remotes.split("\n")) {
		if (remote === "" || remote === "origin") continue;
		const trunk = await remoteTrunk(exec, treePath, remote);
		if (trunk !== undefined) others.push(trunk);
	}
	return others.length === 1 ? others[0] : undefined;
}

/** The replay being judged: the branch, its base as named, and the base's commit. */
interface Replayed {
	branch: string;
	onto: string;
	ontoAt: string;
}

/**
 * What a replay of `replayed` in the tree at `treePath` judges trunk
 * by: the trunk `named`, else the remote trunk the tree views, as a ref
 * or a name git reads. Where there is neither, the replay is `plain`
 * and `unjudged` up to {@link UNJUDGED_MOST} commits and `refused` past
 * it, or where git can't count them; so is a named trunk git would read
 * as an option.
 */
export async function trunkJudgedBy(
	exec: Exec,
	treePath: string,
	{ branch, onto, ontoAt }: Replayed,
	named?: string,
): Promise<
	| string
	| { kind: "plain"; unjudged: true }
	| { kind: "refused"; reason: string }
> {
	if (named?.startsWith("-")) {
		return {
			kind: "refused",
			reason: `${named} opens with a dash, which git would read as an option rather than the trunk to judge by.`,
		};
	}
	const trunk = named ?? (await viewedTrunk(exec, treePath));
	if (trunk !== undefined) return trunk;
	const would = await counted(exec, treePath, ["HEAD", `^${ontoAt}`]);
	if (would !== undefined && would <= UNJUDGED_MOST) {
		return { kind: "plain", unjudged: true };
	}
	const many = would === undefined ? "the" : `the ${would}`;
	return {
		kind: "refused",
		reason: `${branch} isn't replayed onto ${onto}: this tree has no remote trunk to judge by, or more than one, so which of ${many} commits ${onto} lacks are ${branch}'s own isn't known, and a replay of them all would carry trunk's as though they were. Name trunk with trunk, such as trunk:main, and only the commits above it are replayed.`,
	};
}
