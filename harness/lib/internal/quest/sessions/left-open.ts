/**
 * Which hyphae stand open with nobody alive on them, as one machine
 * reads it, for the hypha tool to count as a pain of the machine's own
 * where a watching cell once found it (K205V7's week to 16 December:
 * «Of eighteen quests the Mac counts as tree holders, thirteen open
 * with nobody alive», «Three quests with scratch on a cloud machine
 * are finished cells never concluded»).
 *
 * A hypha is named where all of these hold:
 *
 * - its status is `active`: one paused or blocked was put down by
 *   somebody's word, and a sealed one is no longer open;
 * - its growth is one of the working ones: one at `queued`, `bench` or
 *   `someday` was put down by a word as well and has nobody alive by
 *   design (all ten said at home on 17 December 2026 were so);
 * - this machine holds something for it, a tree or scratch, so the
 *   pain is this machine's to say and twenty machines that read one
 *   shared record don't each say it;
 * - no cell present on the mesh has it loaded, on any machine, nor a
 *   hypha under it: a parked cell is present, asleep and still at work;
 * - and it has had no living session for {@link NOBODY_ALIVE_MS}, by
 *   this machine's own records and its README (`last-living.ts`), so a
 *   session that ended a minute ago, one being carried, and a hypha
 *   made today are not read as left.
 *
 * Where it is wrong: a hypha somebody means to come back to in a week
 * reads as left after a day, since nothing in its record says the
 * difference; the count is what says how many a machine has, and no
 * single one is acted on by it. A cell alive on a machine whose
 * presence never reached this one reads as nobody. A cell that dies on
 * a hypha ranked `queued`, `bench` or `someday` is not said.
 */

import {
	type HyphaSessions,
	lastLivingSession,
	type RecordSeen,
} from "./last-living.ts";

/** How long a hypha is open with no living session before it is named. */
export const NOBODY_ALIVE_MS = 24 * 60 * 60 * 1000;

/** The growths a hypha is put down at by a word, below the working ones. */
const RESTED: ReadonlySet<string | undefined> = new Set([
	"queued",
	"bench",
	"someday",
]);

/** What of an open hypha the reading goes by. */
export interface HyphaOpen extends HyphaSessions {
	/** Its front matter's status. */
	readonly status: string;
	/** Its front matter's priority, where it has one. */
	readonly priority?: string;
	/** The hypha it branches from, by id. */
	readonly parent?: string | null;
	/** Whether this machine holds a tree or scratch of its. */
	readonly holdsHere: boolean;
}

/**
 * Every hypha a present cell has loaded, and each hypha above one, as
 * `hyphae` say what each branches from.
 */
function withAncestors(
	loaded: Iterable<string>,
	hyphae: readonly HyphaOpen[],
): Set<string> {
	const parents = new Map(hyphae.map((one) => [one.id, one.parent]));
	const alive = new Set<string>();
	for (const id of loaded) {
		let at: string | null | undefined = id;
		// A record that names itself above itself ends the walk.
		while (at && !alive.has(at)) {
			alive.add(at);
			at = parents.get(at);
		}
	}
	return alive;
}

/**
 * The ids of those of `hyphae` open with nobody alive at `now`, by the
 * rules this file opens with: `seen` are the session records this
 * machine holds, and `loaded` the hyphae the cells present on the mesh
 * have loaded.
 */
export function openWithNobodyAlive(
	hyphae: readonly HyphaOpen[],
	seen: readonly RecordSeen[],
	loaded: Iterable<string>,
	now: number,
): string[] {
	const alive = withAncestors(loaded, hyphae);
	const since = now - NOBODY_ALIVE_MS;
	return hyphae
		.filter(
			(one) =>
				one.status === "active" &&
				!RESTED.has(one.priority) &&
				one.holdsHere &&
				!alive.has(one.id) &&
				lastLivingSession(one, seen) < since,
		)
		.map((one) => one.id);
}
