/**
 * A tree catching up with origin as it arrives
 * ([`arrive-tree.ts`](arrive-tree.ts)): how long it has to, and the
 * commits its bundle left out brought from the remotes it names, then
 * the bundle's own.
 *
 * A tree cut beside others from one checkout
 * ([`cut-beside.ts`](cut-beside.ts)) shares that checkout's objects
 * with them, so each commit it needs is looked for and asked for in
 * the checkout's turn: git refuses two fetches of one name into one
 * repository, the tree before it may have brought the commit, and a
 * look made while that tree's fetch still wrote could find the commit
 * before the files it names. The time a tree has runs while it waits
 * that turn, as a tree's in a room's shared trees does at the room's
 * store: it bounds a fetch that never ends, and a turn is seconds.
 */

import type { HandedTree } from "./handover.ts";
import { BOUNDED, saidOf, type ViewGit, wasStopped } from "./origin-view.ts";
import { takeBundle } from "./settle-tree.ts";
import type { InTurn } from "./several-at-once.ts";

/**
 * How long a tree has to clone or fetch its origin and fetch the commits
 * it needs, all told, over any transport. A tree far
 * behind a big trunk on a slow link takes long, so this only stops a
 * fetch that would never end; `BOUNDED` stops an http link that stalls
 * well before.
 */
export const CATCHING_UP = 3600;

/** Why a call to origin isn't made: its tree's time ran out. */
export const OUT_OF_TIME = `the ${CATCHING_UP} seconds its tree had to reach origin all told ran out`;

/** Does `work` in its turn among the work that waits on the same thing. */
export type Turn = <T>(work: () => Promise<T>) => Promise<T>;

/** A turn that waits on nothing: the work goes as it is asked. */
export const AT_ONCE: Turn = (work) => work();

/** The turn work asked under `name` takes of `inTurn`; at once, where there is none. */
export function turnAt(inTurn: InTurn | undefined, name: string): Turn {
	return inTurn === undefined ? AT_ONCE : (work) => inTurn(name, work);
}

/**
 * Brings the commits the tree needs: what the bundle left out, from the
 * remote branch each was on, or failing that from that remote by the
 * commit itself, within the `left` seconds its tree has, then the
 * bundle's own. Answers why not, as the first asking that failed
 * went, or nothing once its head is here. Each commit is looked for
 * and, where it isn't here, asked for in the turn `fetching` gives.
 */
export async function takeCommits(
	git: ViewGit,
	tree: HandedTree,
	from: string,
	left: () => number,
	fetching: Turn,
): Promise<string | undefined> {
	const has = (commit: string) =>
		git.ok("cat-file", "-e", `${commit}^{commit}`);
	for (const need of tree.needs) {
		const why = await fetching(() => needTaken(git, need, has, left));
		if (why !== undefined) return why;
	}
	return takeBundle(git, tree, from);
}

/**
 * Brings the commit `need` names where it isn't here, from the remote
 * branch it was on, or failing that from that remote by the commit
 * itself; answers why not, or nothing once it is here.
 */
async function needTaken(
	git: ViewGit,
	need: HandedTree["needs"][number],
	has: (commit: string) => Promise<boolean>,
	left: () => number,
): Promise<string | undefined> {
	if (await has(need.commit)) return undefined;
	const needs = `It needs ${need.commit}${need.on ? ` from ${need.on}` : ""}`;
	const [remote, ...branch] = (need.on ?? "").split("/");
	if (
		!remote ||
		branch.length === 0 ||
		!(await git.ok("remote", "get-url", "--", remote))
	) {
		return `${needs}, which no remote here gave.`;
	}
	if (left() <= 0) {
		return `${needs}, but ${OUT_OF_TIME} before it was asked for.`;
	}
	// Past `--`, so neither reads as a flag, though arrival already
	// refuses a tree naming one that would.
	const asked = (what: string) =>
		git.within(left()).run(...BOUNDED, "fetch", "-q", "--", remote, what);
	const fetched = await asked(branch.join("/"));
	if (await has(need.commit)) return undefined;
	// The branch is named by the view the tree left with, and the
	// remote's may stand elsewhere or be gone since: one that still
	// holds the commit gives it when asked for the commit itself. A
	// remote that was stopped unanswered isn't asked again.
	const again =
		!wasStopped(fetched) && left() > 0 ? await asked(need.commit) : undefined;
	if (await has(need.commit)) return undefined;
	// Why its branch failed, else why the commit itself did.
	const failed = [fetched, again].find((one) => one && one.code !== 0);
	return failed === undefined
		? `${needs}, which no remote here gave.`
		: `${needs}, but git couldn't fetch it: ${saidOf(failed)}`;
}
