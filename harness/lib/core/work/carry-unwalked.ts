/**
 * The branch of origin's a bundle's need is named by, where git can
 * say so without walking every remote branch its tree views.
 *
 * Which of a tree's remote branches hold a commit is a walk of each
 * one's history: 54 seconds in a tree that views 9,657 (run on git
 * 2.56.1, 15 December 2026). A tree cut from origin's trunk needs a
 * commit that trunk stands at or has moved past, and git says either
 * in one reading. What it costs: where the branch origin's own HEAD
 * names and another of origin's both hold the commit, and none of
 * origin's stands at it, that branch is named though the other's name
 * sorts first. A trunk outlives a branch made for one change, and the
 * machine a tree arrives on fetches the branch named.
 */

import type { Exec } from "../exec/index.ts";
import { ORIGIN } from "./carry-store.ts";
import { ask } from "./tree-git.ts";

/** Where origin's branches are viewed in a tree. */
const VIEWS = `refs/remotes/${ORIGIN}`;

/** A view's name as a done file says it, such as `origin/main`. */
const said = (ref: string): string => ref.replace(/^refs\/remotes\//, "");

/**
 * The branch of origin's that the need at `commit` is named by in the
 * tree at `treePath`, read with no walk of every branch: the first by
 * name of origin's that stands at the commit, or else the branch
 * origin's own HEAD names where that holds it. Nothing where neither
 * does or git can't say, and the tree's every remote branch is then
 * asked, as before.
 */
export async function namedUnwalked(
	exec: Exec,
	treePath: string,
	commit: string,
): Promise<string | undefined> {
	const standing = (
		(await ask(exec, treePath, [
			"for-each-ref",
			"--sort=refname",
			`--points-at=${commit}`,
			"--format=%(refname)",
			VIEWS,
		])) ?? ""
	)
		.split("\n")
		.find((ref) => ref !== "" && !ref.endsWith("/HEAD"));
	if (standing !== undefined) return said(standing);
	const trunk = await ask(exec, treePath, [
		"symbolic-ref",
		"-q",
		`${VIEWS}/HEAD`,
	]);
	if (trunk === undefined || !trunk.startsWith(`${VIEWS}/`)) return undefined;
	const holds = await exec("git", [
		"-C",
		treePath,
		"merge-base",
		"--is-ancestor",
		commit,
		trunk,
	]);
	return holds.code === 0 ? said(trunk) : undefined;
}
