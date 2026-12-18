/**
 * Whether a main checkout is a tree this session asked the work tool
 * for, which `tree-adopt` and `tree-expand` then adopt without force.
 *
 * Where the work tool's tree is a clone of its own, as on a cloud
 * machine, git reads it as a repository's main working tree: the shape
 * the two verbs guard, since several hyphae may bind to a shared
 * checkout. The session that asked for the tree shares it with nobody,
 * and the guard only cost it a second call with force: 5 refusals in 2
 * sessions in a day on one machine, to 17 December.
 *
 * Only the working layer knows whose a tree is, and this package must
 * not import it, so the question goes over the bus. Asked, the working
 * layer announces itself again (lib/core/work/events.ts), at once,
 * since the bus calls its listeners as it emits. What it answers is
 * what a `work` call that names no tree chooses among: the session's
 * own worktrees, never a snapshot, a carried tree or another
 * session's, and never every tree the machine's records hold. Where
 * nothing answers, the answer fails, or the session can't be named,
 * the tree is taken as nobody's and the guard stands.
 *
 * Asked for a branch another session's worktree stands on, the work
 * tool hands that folder over, and it is then this session's too: own
 * here means asked for, as it does there, not cut first.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import {
	WORK_READY,
	WORK_REQUEST,
	type WorkApi,
} from "../../../lib/core/work/events.ts";
import {
	canonicalPath,
	gitTreeRootOf,
	hasNoCommits,
	isMainWorkingTree,
} from "../../../lib/internal/quest/workspace/git-signals.ts";
import { currentSessionId } from "../verbs/shared.ts";

/** Answers whether the git tree holding a path is the session's own. */
export type OwnTree = (start: string) => Promise<boolean>;

/** No working layer to ask: no tree is taken as the session's own. */
export const NOBODYS: OwnTree = async () => false;

/**
 * The working layer on this bus, or nothing where none is loaded. One
 * from before it could say whose a tree is has no `ownWorktrees`.
 */
function workLayer(
	events: ExtensionAPI["events"] | undefined,
): Partial<WorkApi> | undefined {
	const heard: { api?: Partial<WorkApi> } = {};
	const stop = events?.on(WORK_READY, (api: unknown) => {
		heard.api = api as Partial<WorkApi>;
	});
	events?.emit(WORK_REQUEST, {});
	stop?.();
	return heard.api;
}

/**
 * Whether the main checkout holding `start` is a worktree this session
 * asked the work tool for. Only a tree the main-checkout guard would
 * refuse is asked about, so every other adoption reads no tree record.
 */
export function ownTreeOf(
	pi: Pick<ExtensionAPI, "events">,
	ctx: ExtensionContext,
): OwnTree {
	return async (start) => {
		const root = gitTreeRootOf(start);
		if (!root || !isMainWorkingTree(root) || hasNoCommits(root)) return false;
		// Unnamed, a plain pi's every conversation in this process would
		// read as this one (the work tool's held.ts).
		const session = currentSessionId(ctx, undefined);
		const work = workLayer(pi.events);
		if (session === undefined || work?.ownWorktrees === undefined) {
			return false;
		}
		try {
			const own = await work.ownWorktrees(session);
			const at = canonicalPath(root);
			return own.some((tree) => canonicalPath(tree.path) === at);
		} catch {
			// Records that can't be read say nothing of whose the tree is,
			// so it is refused unforced, as before the question was asked.
			return false;
		}
	};
}
