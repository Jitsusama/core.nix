/**
 * What a session's own sweep asks the holders of trees, and what it
 * hands the library of their answer.
 *
 * Both stood in the sweep's file, which four changes of one day each
 * grew toward its eight hundred lines. They are kept here, so a list
 * added to the question costs that file nothing.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import {
	type TreeClaims,
	WORK_TREE_CLAIMS,
} from "../../lib/core/work/events.ts";
import type { SweepHolds } from "./sweep.ts";

/**
 * Asks the holders on `events` which trees they claim and hands back
 * their answer as the library's sweep reads it. Each list a holder may
 * answer into is offered, and `answering` for those that answer by a
 * promise, which is waited on so a hypha answers from its trees as
 * they stand now. The trees whose claim keeps no clean snapshot are
 * handed on only where a holder named one, since the library reads no
 * list as none.
 */
export async function holdsAsked(
	events: Pick<ExtensionAPI["events"], "emit">,
): Promise<SweepHolds> {
	const claims: TreeClaims = {
		paths: [],
		untilSpent: [],
		idleMayTake: [],
		idleMayTakePinned: [],
		claimedBy: new Map(),
		answering: [],
	};
	events.emit(WORK_TREE_CLAIMS, claims);
	await Promise.all(claims.answering ?? []);
	return {
		held: claims.paths,
		untilSpent: claims.untilSpent ?? [],
		idleMayTake: claims.idleMayTake ?? [],
		claimedBy: claims.claimedBy ?? new Map(),
		...(claims.idleMayTakePinned?.length
			? { idleMayTakePinned: claims.idleMayTakePinned }
			: {}),
		...(claims.unread === undefined ? {} : { unread: claims.unread }),
	};
}
