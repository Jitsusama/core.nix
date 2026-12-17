/**
 * A checkout of its own with other local branches, and the handover
 * folder its carry writes into, for the tests of what a carry takes
 * of them.
 */

import { join } from "node:path";
import { git } from "../../../../support/git-fixture.ts";
import { QUEST } from "./arriving.ts";
import { bareOrigin, cloneAt, commit, folder } from "./machines.ts";

/**
 * A clone at `~/src/app` on `topic`, a commit ahead of main, with two
 * more branches cut from main: `side`, two commits no remote has, and
 * `pushed`, a commit origin holds; and `stacked`, cut from `pushed`,
 * a commit no remote has on one the tree's own branch lacks. Each
 * folder it makes is added to `made`.
 */
export async function treeOfBranches(made: string[]) {
	const origin = await bareOrigin(made);
	const home = folder(made, "home");
	const tree = await cloneAt(origin, join(home, "src", "app"));
	const main = await git(tree, "rev-parse", "HEAD");
	await git(tree, "checkout", "-q", "-b", "side");
	await commit(tree, "side.txt", "one\n");
	const side = await commit(tree, "side-more.txt", "two\n");
	await git(tree, "checkout", "-q", "-b", "pushed", "main");
	const pushed = await commit(tree, "pushed.txt", "sent\n");
	await git(tree, "push", "-q", "origin", "pushed");
	await git(tree, "checkout", "-q", "-b", "stacked");
	const stacked = await commit(tree, "stacked.txt", "on top\n");
	await git(tree, "checkout", "-q", "-b", "topic", "main");
	const head = await commit(tree, "work.txt", "unpushed\n");
	const into = join(folder(made, "scratch"), QUEST, "handover", "kestrel");
	return { origin, home, tree, into, main, side, pushed, stacked, head };
}
