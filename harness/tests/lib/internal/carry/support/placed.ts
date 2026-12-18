/**
 * A hypha's own tree, cut in a checkout's hidden folder of trees as
 * `tree-add` cuts one, and its session's carry from the machine it
 * stands on, which names the tree at a place of its own in the work
 * tool's trees; for the tests of what that machine's settle then
 * lets go.
 */

import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { carryAway } from "../../../../../lib/internal/carry/carry-away.ts";
import { nameFor } from "../../../../../lib/internal/carry/handed-name.ts";
import {
	doneFileOf,
	withinHome,
} from "../../../../../lib/internal/carry/handover.ts";
import { git } from "../../../../support/git-fixture.ts";
import { bareOrigin, cloneAt, commit, exec, folder } from "./machines.ts";
import { SESSION } from "./settling.ts";

/** The hypha whose tree is cut. */
export const HYPHA = "QEST-20261218-PLACED";

/** The branch its tree is on. */
export const BRANCH = "placed-topic";

/** The folder the work tool cuts trees in, under a home. */
const TREES = "trees";

/** A machine holding a hypha's own tree, and where its carry names it. */
export interface Cut {
	readonly home: string;
	/** The checkout the tree was cut from, at `~/src/origin`. */
	readonly checkout: string;
	/** The tree where it stands: `~/src/origin/.worktrees/<hypha>`. */
	readonly tree: string;
	/** Where it stands, as a done file names a folder: within home. */
	readonly stood: string;
	/** Where its carry names it: `<home>/trees/<name>`. */
	readonly placed: string;
	/** That place as a done file names it, within home. */
	readonly place: string;
	/** The handover folder its machine writes its carries in. */
	readonly from: string;
}

/**
 * A machine where the hypha cut a tree of its own on {@link BRANCH}
 * in its checkout's hidden folder, under its own id as `tree-add`
 * names one, with a commit no remote has and a change no commit has.
 */
export async function cutByHypha(made: string[]): Promise<Cut> {
	const home = folder(made, "home");
	const checkout = await cloneAt(
		await bareOrigin(made),
		join(home, "src", "origin"),
	);
	const tree = join(checkout, ".worktrees", HYPHA.toLowerCase());
	await git(checkout, "worktree", "add", "-q", "-b", BRANCH, tree);
	await commit(tree, "work.txt", "unpushed\n");
	writeFileSync(join(tree, "README.md"), "changed, never committed\n");
	const placed = join(home, TREES, nameFor(tree, HYPHA));
	return {
		home,
		checkout,
		tree,
		stood: withinHome(tree, home),
		placed,
		place: withinHome(placed, home),
		from: join(folder(made, "scratch"), HYPHA, "handover", "kestrel"),
	};
}

/**
 * Carries the hypha's last session away from `at` with that tree, as
 * a cloud room's carry does: named at its place, nothing made there.
 * Answers the done file it wrote.
 */
export async function carriedPlaced(at: Cut): Promise<string> {
	await carryAway({
		exec,
		into: at.from,
		home: at.home,
		quest: HYPHA,
		session: { id: SESSION, cwd: at.home },
		trees: [at.tree],
		placed: [{ folder: at.tree, place: at.placed }],
	});
	return doneFileOf(at.from, SESSION);
}
