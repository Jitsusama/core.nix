/**
 * Which of a provider's keeps are no judgement of the tree: it only
 * waits its turn to be judged.
 *
 * A provider that reads its trees a few a run, as one whose read of a
 * large checkout costs minutes must, answers the rest that they wait.
 * A sweep remembers a keep so the tree is asked nothing while it reads
 * the same, a week for a snapshot left unasked: remembered so, a tree
 * told once to wait was never asked again, and on one machine on 11
 * December all 24 snapshots a live session held were told so once and
 * stood unread from then on. Only the provider knows which of its
 * reasons is a wait, and a sweep never guesses it from the words, so
 * the provider says: such a keep is said as any other and remembered
 * by nothing, and the tree is asked of again at the next run.
 */

import type { TreeProvider } from "./broker.ts";

/**
 * Whether `provider` says `why`, a reason its `whyKept` gave, only
 * waits a turn. No for a provider that doesn't say, says it by
 * anything but a function, as one from another package whose types
 * nothing checked may, or throws saying it.
 */
export function onlyWaits(provider: TreeProvider, why: string): boolean {
	if (typeof provider.waitsItsTurn !== "function") return false;
	try {
		return provider.waitsItsTurn(why) === true;
	} catch {
		// A provider that can't say keeps its keep remembered, as before
		// it could say anything: the tree stays either way.
		return false;
	}
}
