/**
 * What `tree-release` says of a tree that was moved to this machine
 * and stands here under the record of the machine it left
 * (tree-place.ts's `standsHereUnrecorded`).
 *
 * Such a tree is known to be the quest's by its path alone: nothing
 * on this machine says the quest cut the folder that stands here. So
 * it gets a plain release and no more. Its provider is never told its
 * work has ended (tree-ended.ts's `whyWithheld`), and force isn't
 * taken for it, since either may discard work that only this folder
 * holds. A release its provider refuses is answered with two ways on
 * that are a session's own and need nobody's word.
 */

import { machinesNaming } from "../../../lib/internal/quest/workspace/tree-place.ts";
import { setPendingPrune } from "../../../lib/internal/quest/workspace/trees.ts";
import type { QuestTree } from "../../../lib/quest/index.ts";
import { displayPath } from "../../../lib/ui/path.ts";
import { logHarnessEntry } from "../lifecycle.ts";
import type { QuestState } from "../state.ts";
import { ok, type QuestResult, refuse } from "./shared.ts";

/** The ways on for a moved tree that a plain release doesn't take. */
const WAYS_ON =
	"Record and push the work it holds and release it again, or leave it standing for the machine's sweep of trees to take by its own rules.";

/** Why a moved tree gets no more than a plain release. */
export function onPathAlone(tree: QuestTree): string {
	return `the quest's record of it names another machine, ${tree.host}, so only its path says the folder here is the tree it cut`;
}

/** What stands in place of an offer of force, for a moved tree. */
export function noForce(tree: QuestTree): string {
	return `Force isn't taken for it: ${onPathAlone(tree)}.`;
}

/** Why a forced release of a moved tree is refused, or nothing unforced. */
export function forceUntaken(
	tree: QuestTree,
	force: boolean,
): string | undefined {
	return force
		? `Tree at ${displayPath(tree.path)} isn't released by force: ${onPathAlone(tree)}. Release it without force, which takes a tree with nothing in it to lose. ${WAYS_ON}`
		: undefined;
}

/** What a moved tree's release says where its provider refused it. */
export function blockedMoved(tree: QuestTree, message: string): string {
	return `Tree release blocked: ${message} ${WAYS_ON} ${noForce(tree)}`;
}

/**
 * What is said of a tree released here that only other machines'
 * records name: its folder went and every record stays, since only
 * the machine a record names drops it. A record that stays is not
 * word that a folder stands there, since the tree may have been moved
 * from it, so the answer says that too, for whoever reads the quest's
 * trees next. It promises no release there: that machine may be gone.
 */
export function releasedFromHere(
	state: QuestState,
	{ path }: QuestTree,
	trees: readonly QuestTree[],
	also: string,
	said: readonly object[],
): QuestResult {
	if (!state.questDir) return refuse("Load a quest first.");
	const machines = machinesNaming(path, trees);
	const named =
		machines.length > 1
			? `${machines.slice(0, -1).join(", ")} and ${machines.at(-1)}`
			: machines[0];
	const stay =
		machines.length === 1
			? `record of it on ${named} stays, for ${named} alone to drop, though the folder it names`
			: `records of it on ${named} stay, each for its own machine alone to drop, though the folder each names`;
	setPendingPrune(state.questDir, null, { clearPath: path });
	logHarnessEntry(
		state,
		`Released tree at ${path} from this machine; the quest's ${stay} may no longer stand there.`,
	);
	return ok(
		`Tree at ${displayPath(path)} released from this machine, where its folder stood with no record of this machine's. The quest's ${stay} may no longer stand there.${also}`,
		{ path, prunesSaid: said, recordedOn: machines },
	);
}
