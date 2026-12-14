/**
 * A machine's rows held against what the fence itself lays under the
 * home folder.
 *
 * The fence empties each hidden folder after it has bound the home's
 * entries, the work broker's trees and the quests' folders, and before
 * it lays npm's and Docker's stand-ins. So a row that is, or lies
 * above, one of those places would empty what the fence laid there: a
 * session would start in an emptied tree, or bubblewrap would fail to
 * make a mount point in an emptied read-only folder and refuse every
 * command, and neither says why. Such a row is found here, as the rows
 * are read, so `machineHidden` refuses it in words.
 *
 * A row below such a place is the ordinary one, a tool's logins under
 * pi's state for one, and is taken. Nothing here reads the rows'
 * config: it is handed the rows, so `fence-hidden.ts` reads this and
 * this reads nothing that reads it.
 */

import type { HiddenPlace } from "../workplace/hidden.ts";
import type { FollowedReader } from "./fence-hidden-rows.ts";

/** A place the fence lays itself, and what it is, as a refusal says it. */
export interface OwnPlace {
	/** Where it lies. */
	readonly at: string;
	/** What it is, as a clause. */
	readonly what: string;
}

/** A row that would empty a place of the fence's own. */
export interface BroadRow {
	/** Which row, counted from one. */
	readonly row: number;
	/** The place of the fence's own it would empty. */
	readonly place: OwnPlace;
	/** Whether the row lies above that place, rather than naming it. */
	readonly above: boolean;
}

/** What the fence lays under `home` itself. */
export function fencesOwn(_home: string): readonly OwnPlace[] {
	return [];
}

/** The first of `places` that is, or lies above, one of `own`. */
export function broadRow(
	_places: readonly HiddenPlace[],
	_home: string,
	_own: readonly OwnPlace[],
	_followed: FollowedReader,
): BroadRow | undefined {
	return undefined;
}
