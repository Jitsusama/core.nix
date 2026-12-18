/**
 * How the changes a hypha proposed stand, as the desktop's list says
 * them of each open hypha: how many, how many are on trunk, and how
 * far those came against the machines the person works at.
 *
 * The launcher's row for a hypha said what its cell is for and what it
 * waits on, and not whether what it merged is on a machine he uses: a
 * merge is not a delivery, and he asked a cell to learn which it was.
 * The machine keeps both already, for a session's own reading and its
 * strip (`lib/mesh/own-record.ts`), so the list carries them to
 * where a hypha no session holds is read too.
 *
 * Nothing is said of a hypha that proposed no change still standing,
 * and how far its landings came is left out where no machine's build
 * is known or none is on trunk: unsaid, never counted as none.
 */

import { ownChanges, tallyOf } from "../../../lib/mesh/looks/own-landed.ts";
import { ownReach, type ReachKept } from "../../../lib/mesh/own-record.ts";

/** How a hypha's changes stand, as the list says them. */
export interface ListedChanges {
	/** The changes proposed, without those closed unmerged. */
	readonly proposed: number;
	/** Those on trunk. */
	readonly onMain: number;
	/** Of those on trunk, how many every machine the person works at holds. */
	readonly reached?: number;
	/** Of those on trunk, how many the build furthest behind lacks. */
	readonly notReached?: number;
	/** Of those on trunk, how many no build could be held against. */
	readonly notKnown?: number;
}

/**
 * What the list says of each hypha's changes, read from the records
 * in `dir` and held against `reach` where one is given. A record that
 * can't be read says nothing of its hypha.
 */
export function changesListed(
	dir: string,
	reach: ReachKept | undefined,
): (quest: string) => ListedChanges | undefined {
	return (quest) => {
		let tally: ReturnType<typeof tallyOf>;
		try {
			tally = tallyOf(ownChanges(dir, quest));
		} catch {
			// There and unreadable: unsaid, as a hypha that proposed none.
			return undefined;
		}
		if (tally === undefined) return undefined;
		const said = { proposed: tally.proposed, onMain: tally.onMain };
		if (reach === undefined || reach.built.length === 0) return said;
		if (tally.onMain === 0) return said;
		const landed = ownReach(dir, quest, reach);
		return {
			...said,
			reached: landed.reached,
			notReached: landed.mergedOnly,
			notKnown: landed.unknown,
		};
	};
}
