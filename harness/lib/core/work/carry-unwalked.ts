/**
 * The branch of origin's a bundle's need is named by, where git can
 * say so without walking every remote branch its tree views.
 *
 * Which of a tree's remote branches hold a commit is a walk of each
 * one's history: 54 seconds in a tree that views 9,657 (run on git
 * 2.56.1, 15 December 2026). A tree cut from origin's trunk needs a
 * commit that trunk stands at or has moved past, and git says either
 * in one reading. The trunk is asked first: a view of origin's stays
 * in a tree after origin drops its branch, as it drops the branch of
 * every merged change, and the machine a tree arrives on fetches the
 * branch named. What it costs: where the branch origin's own HEAD
 * names holds the commit, it is named though another of origin's
 * stands there or sorts first by name.
 */

import type { Exec } from "../exec/index.ts";
import { ORIGIN } from "./carry-store.ts";
import { ask } from "./tree-git.ts";

/** Where origin's branches are viewed in a tree. */
const VIEWS = `refs/remotes/${ORIGIN}`;

/** A view's name as a done file says it, such as `origin/main`. */
const said = (ref: string): string => ref.replace(/^refs\/remotes\//, "");

/**
 * The view of origin's that origin's own HEAD names in the tree at
 * `treePath`, where that view stands. What works in a tree may write
 * the file that word is kept in, so it is taken only where git reads
 * it as the whole name of a ref the tree holds.
 */
async function trunkOf(
	exec: Exec,
	treePath: string,
): Promise<string | undefined> {
	const named = await ask(exec, treePath, [
		"symbolic-ref",
		"-q",
		`${VIEWS}/HEAD`,
	]);
	if (named === undefined || !named.startsWith(`${VIEWS}/`)) return undefined;
	const stands = await exec("git", [
		"-C",
		treePath,
		"show-ref",
		"--verify",
		"--quiet",
		named,
	]);
	return stands.code === 0 ? named : undefined;
}

/**
 * The branch of origin's that the need at `commit` is named by in the
 * tree at `treePath`, read with no walk of every branch: the branch
 * origin's own HEAD names where that holds the commit, or else the
 * first by name of origin's that stands at it. Nothing where neither
 * does or git can't say, and the tree's every remote branch is then
 * asked.
 */
export async function namedUnwalked(
	exec: Exec,
	treePath: string,
	commit: string,
): Promise<string | undefined> {
	const trunk = await trunkOf(exec, treePath);
	if (trunk !== undefined) {
		const holds = await exec("git", [
			"-C",
			treePath,
			"merge-base",
			"--is-ancestor",
			commit,
			trunk,
		]);
		if (holds.code === 0) return said(trunk);
	}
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
	return standing === undefined ? undefined : said(standing);
}
