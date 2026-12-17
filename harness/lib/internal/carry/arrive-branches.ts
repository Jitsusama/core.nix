/**
 * The other local branches of a carried checkout, as an arrival makes
 * them.
 */

import type { HandedTree } from "./handover.ts";
import type { ViewGit } from "./origin-view.ts";

/** What became of a tree's other branches, as its line says it. */
export interface BranchesCame {
	readonly branches?: string;
	readonly branchesLeft?: string;
}

/** One line an arrival said, as much of it as the telling reads. */
interface Said {
	readonly kind: string;
	readonly path?: string;
	readonly branchesLeft?: string;
}

/** Makes the other branches `tree` names, in the tree `git` runs in. */
export async function branchesArrive(
	_git: ViewGit,
	_tree: HandedTree,
	_from: string,
): Promise<BranchesCame> {
	return {};
}

/** Tells `session` which of its trees' other branches didn't come. */
export function tellBranches(
	_root: string,
	_session: string,
	_said: readonly Said[],
): string | undefined {
	return undefined;
}
