/**
 * The trees a session holds, named ahead of its carry
 * (trees-ahead.ts), on the machine it runs on.
 *
 * A tree is named where the machine it would land on could cut it
 * ahead: one that lies where the work tool cuts trees, on a branch,
 * with an origin and a commit under its head that a remote holds,
 * in no sparse checkout. Any other is left out and made by its
 * arrival as it always was, so nothing here refuses a tree or says
 * why one isn't named: the carry itself still reads every tree and
 * says what it leaves.
 *
 * It only reads, a few gits a tree, so the trees are read several
 * at a time. Nothing a tree holds uncommitted is read at all: a
 * landing cuts it at a commit a remote holds, and its own commits
 * and changes come with the carry.
 */

import { existsSync } from "node:fs";
import type { Exec } from "../../core/exec/index.ts";
import { standsOn } from "../../core/work/carry-stands-on.ts";
import { real, within } from "../sandbox/tree-git.ts";
import { withinHome } from "./handover.ts";
import { severalAtOnce } from "./several-at-once.ts";
import { sparseOf } from "./sparse.ts";
import { type AheadTree, treesAheadSaid } from "./trees-ahead.ts";

/** How many trees are read at once. */
const READ_AT_ONCE = 8;

/** The tree at `path` as it is named ahead, or nothing where it isn't. */
async function named(
	exec: Exec,
	path: string,
	home: string,
): Promise<AheadTree | undefined> {
	const ask = async (...args: string[]) => {
		const said = await exec("git", ["-C", path, ...args]);
		return said.code === 0 ? said.stdout.trim() : undefined;
	};
	// git -C walks up, so a folder inside another tree reads as that tree.
	const top = await ask("rev-parse", "--show-toplevel");
	if (top === undefined || real(top) !== real(path)) return undefined;
	const branch = await ask("symbolic-ref", "-q", "--short", "HEAD");
	const origin = await ask("config", "--get", "remote.origin.url");
	if (!branch || !origin) return undefined;
	if ((await sparseOf(ask)) !== undefined) return undefined;
	const needs = await standsOn(exec, path);
	if (needs === undefined || needs.length === 0) return undefined;
	return { path: withinHome(path, home), origin, branch, needs };
}

/**
 * Those of the trees at `paths`, which a session holds, that are
 * named ahead of its carry, in the order given: each that lies in
 * `trees`, where the work tool cuts them, and reads as one a landing
 * could cut, as many as an ahead file names.
 */
export async function treesNamedAhead(
	exec: Exec,
	paths: readonly string[],
	at: { readonly home: string; readonly trees: string },
): Promise<readonly AheadTree[]> {
	const read = paths.filter(
		(path) => within(path, at.trees) && existsSync(path),
	);
	const trees: AheadTree[] = [];
	await severalAtOnce(
		read.map((path) => ({
			together: true,
			work: () => named(exec, path, at.home),
		})),
		READ_AT_ONCE,
		(tree) => {
			if (tree !== undefined) trees.push(tree);
		},
	);
	return treesAheadSaid(trees);
}
