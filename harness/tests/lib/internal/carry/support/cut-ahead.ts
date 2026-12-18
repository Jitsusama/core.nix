/**
 * A session's trees cut ahead of its carry in a home it will arrive
 * in, through real git, for the tests of the cut
 * (trees-ahead-cut.test.ts) and of an arrival that finds them
 * (trees-ahead-arrive.test.ts), and the home they are named in, for
 * the tests of their naming (trees-ahead-named.test.ts) and of the
 * road a pass calls (trees-ahead-road.test.ts).
 */

import { join } from "node:path";
import type { Exec } from "../../../../../lib/core/exec/index.ts";
import type { HandedTree } from "../../../../../lib/internal/carry/handover.ts";
import type { AheadTree } from "../../../../../lib/internal/carry/trees-ahead.ts";
import {
	type CuttingAhead,
	treesCutAhead,
} from "../../../../../lib/internal/carry/trees-ahead-cut.ts";
import { git } from "../../../../support/git-fixture.ts";
import { SESSION } from "./arriving.ts";
import { bareOrigin, cloneAt, exec, folder, worktreesOf } from "./machines.ts";
import { TREES } from "./room.ts";

/** What a done file's `trees` say ahead of their carry: each less its head, bundle and patch. */
export const namedAhead = (trees: readonly HandedTree[]): AheadTree[] =>
	trees.map(({ path, origin, branch, needs }) => ({
		path,
		origin,
		branch,
		needs,
	}));

/**
 * A disk with room for any tree a case cuts. Every case that cuts
 * ahead is given one, this or its own: read from the system, what a
 * case says would turn on how full the room it runs on is, and past
 * 63 hundredths every tree is left.
 */
export const roomy = async () => ({ used: 1, free: 2 ** 50 });

/**
 * A home a session runs in, with a checkout of an origin and
 * `count` worktrees of it where the work tool cuts trees, each on a
 * branch with a commit no remote has and a change: the trees, the
 * folder they lie under and the commit origin's main stands at.
 */
export async function heldToName(made: string[], count: number) {
	const origin = await bareOrigin(made);
	const home = folder(made, "leaving");
	const checkout = await cloneAt(origin, join(home, "src", "origin"));
	const under = join(home, TREES);
	const { trees } = await worktreesOf(checkout, under, count);
	const main = await git(checkout, "rev-parse", "origin/main");
	return { origin, home, checkout, under, trees, main };
}

/** Cuts of a session's trees ahead in one home, written down in one record; `made` keeps its folder. */
export function cuttingAhead(made: string[], home: string, from: string) {
	const record = join(folder(made, "state"), "kestrel", `${SESSION}.json`);
	/** Cuts `named` ahead, as `more` says beyond what every cut here is given. */
	const cut = (
		named: readonly AheadTree[],
		more: Partial<CuttingAhead> & { readonly through?: Exec } = {},
	) => {
		const { through, ...given } = more;
		return treesCutAhead(named, {
			exec: through ?? exec,
			home,
			trees: join(home, TREES),
			handover: from,
			from: "kestrel",
			session: SESSION,
			record,
			now: Date.now(),
			disk: roomy,
			...given,
		});
	};
	return { cut, record };
}

/** How the tree `name` under `home` stands on no branch: its commit, what git says changed, and its files. */
export async function standingAhead(home: string, name: string) {
	const tree = join(home, TREES, name);
	const on = await exec("git", ["-C", tree, "symbolic-ref", "-q", "HEAD"]);
	return {
		branch: on.code === 0 ? on.stdout.trim() : "none",
		head: await git(tree, "rev-parse", "HEAD"),
		changed: await git(tree, "status", "--porcelain", "--untracked-files=all"),
	};
}
