/**
 * What a session's own sweep asks the holders of trees, and what it
 * hands the library of their answer.
 *
 * Both stood in the sweep's file, which four changes of one day each
 * grew toward its eight hundred lines. They are kept here, so a list
 * added to the question costs that file nothing.
 */

import type { TreeClaims } from "../../lib/core/work/events.ts";
import type { SweepHolds } from "./sweep.ts";

/**
 * The question a sweep that runs puts to the holders: each list they
 * may answer into, and `answering` for those that answer by a promise,
 * which the sweep waits on so a hypha answers from its trees as they
 * stand now.
 */
export function askedOfHolders(): TreeClaims {
	return {
		paths: [],
		untilSpent: [],
		idleMayTake: [],
		idleMayTakePinned: [],
		claimedBy: new Map(),
		answering: [],
	};
}

/**
 * The holders' answer as the library's sweep reads it. The trees whose
 * claim keeps no clean snapshot are handed on only where a holder named
 * one, since the library reads no list as none.
 */
export function holdsSaid(claims: TreeClaims): SweepHolds {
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
