/**
 * What a tree's head stands on that a remote holds, read while its
 * session still works in it and with nothing written: what a bundle
 * of it would leave out for a machine that fetches (carry.ts). A
 * machine told these before the tree leaves can fetch them and cut
 * the tree there ahead (lib/internal/carry/trees-ahead-named.ts).
 */

import type { Exec } from "../exec/index.ts";
import {
	AS_FETCHED,
	type Needed,
	needed,
	neededFrom,
	REMOTES,
} from "./carry.ts";
import { ask } from "./tree-git.ts";

/**
 * The commits the head of the tree at `treePath` stands on that a
 * remote holds, each with a branch that held it, or its head alone
 * where a remote holds that. Nothing where git couldn't say, or
 * where no remote holds anything it stands on.
 */
export async function standsOn(
	exec: Exec,
	treePath: string,
): Promise<Needed[] | undefined> {
	const needs = await needed(exec, treePath, AS_FETCHED);
	if (!Array.isArray(needs)) return undefined;
	if (needs.length > 0) return needs;
	const head = await ask(exec, treePath, ["rev-parse", "HEAD"]);
	if (head === undefined) return undefined;
	const own = await exec("git", [
		"-C",
		treePath,
		"rev-list",
		"--max-count=1",
		"HEAD",
		"--not",
		...REMOTES,
	]);
	// A commit of its own with nothing under it that a remote holds.
	if (own.code !== 0 || own.stdout.trim() !== "") return undefined;
	const need = await neededFrom(exec, treePath, head);
	return "lost" in need ? undefined : [need];
}
