/**
 * A change a queue landed has its branch ended as it lands.
 *
 * A merge made when asked ends the branch it merged, in the call that
 * merged it (tools/offer-merge.ts). One a queue accepted, or one
 * handed to another to merge, lands after that call has answered, and
 * nothing came back for its branch: on 16 December 2026 the forty
 * newest ended changes of one repository whose every merge is queued
 * had left twenty-two branches standing on its remote.
 *
 * So the look that finds such a change merged (queued.ts) ends its
 * branch then, by the same rule and in the same words, from the
 * checkout its merge was asked in, and tells the session in one line.
 * It is tried once: a branch that moved since, or a remote that won't
 * answer, leaves it standing and says so, for whatever keeps the
 * remote to find. Apart from queued.ts, which the merge imports.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import type { Queued } from "../../lib/internal/session/queued-notes.ts";
import { reviewEngine } from "./engine.ts";
import { endBranchOf } from "./tools/offer-ends-branch.ts";

/** The message that tells a session what became of a landed branch. */
export const LANDED_BRANCH = "review-landed-branch";

/**
 * What ends the branch of a queued change seen to have merged, and
 * tells the session of it. It does nothing for a note that names no
 * checkout, as one written before branches were ended, for a change
 * that reads as anything but merged now, or where the change's
 * provider doesn't say a merged branch is the merge's to end.
 */
export function endsLandedBranch(
	pi: ExtensionAPI,
): (one: Queued) => Promise<void> {
	return async (one) => {
		if (one.checkout === undefined) return;
		const { engine } = await reviewEngine(pi);
		const bound = await engine.bound(one.change);
		const read = await bound.proposal();
		if (read?.state !== "merged") return;
		const ending = await endBranchOf(bound, one.change, read, one.checkout);
		if (ending === undefined) return;
		try {
			pi.sendMessage(
				{
					customType: LANDED_BRANCH,
					content: `${one.change.label} landed. ${ending.said}`,
					display: true,
				},
				// Read with the session's next turn: it starts none.
				{ deliverAs: "nextTurn" },
			);
		} catch {
			// The session this was queued in was replaced: the branch is
			// ended all the same, and only the line of it is lost.
		}
	};
}
