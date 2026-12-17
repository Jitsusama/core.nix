/**
 * A change a carry brought, read as the machine it left said it
 * stands until this machine has asked its host.
 *
 * A carry keeps each change its quest's record named in this machine's
 * own record (../../internal/carry/proposed-along.ts), and how a
 * change stands is not carried: its host is asked again here, fifty a
 * turn. A change this machine keeps was read as this machine read it
 * and no other way, so until its turn came each one read as never
 * read, though the machine left had said how it stood beside the
 * quest's record (changes-shared.ts) and that word lay here. On 17
 * December a session carried with 305 of 305 on main read «45 of 331
 * on main, 286 not yet read» minutes later, 286 things open and two
 * landings where it had nineteen, and nothing of its work had changed.
 *
 * So a change of this machine's record that a carry's mark lies
 * beside (carried.ts), and that no ask here has read, stands as the
 * quest's other machines said, and says so (`asLeft`). It is known
 * here by another machine's word either way, the done file's or the
 * file beside the record, as a change only another machine keeps is,
 * which already stands so.
 *
 * What stays as it was: a change this machine's own tool proposed is
 * never read by another's word, nothing is written into this
 * machine's record or its file beside the quest's from it, and every
 * such change is still asked of its host from here in its turn, the
 * ones said settled too ({@link asReadHere}), whose answer then
 * stands in place of what was said. Until that answer a merge the
 * machine left said is counted on its word alone.
 */

import { carriedOf } from "./carried.ts";
import { proposedKey } from "./own-changes.ts";
import type { OwnChange, Stands } from "./own-landed.ts";

/** `stands` with when the carry's mark says it merged, where it says no time. */
function mergedWhen(stands: Stands, merged: number | undefined): Stands {
	return stands.state === "merged" &&
		stands.mergedAt === undefined &&
		merged !== undefined
		? { ...stands, mergedAt: merged }
		: stands;
}

/**
 * `here`, this machine's own changes, each a carry brought and no ask
 * here has read standing as `said`, what the quest's other machines
 * said of it, where they said how it stands. The rest are as given.
 */
export function standingAsLeft(
	here: readonly OwnChange[],
	said: readonly OwnChange[],
): OwnChange[] {
	const left = new Map<string, Stands>();
	for (const one of said) {
		if (one.stands !== undefined) left.set(proposedKey(one.url), one.stands);
	}
	return here.map((one) => {
		if (one.stands !== undefined) return one;
		const stands = left.get(proposedKey(one.url));
		const carried = stands === undefined ? undefined : carriedOf(one.file);
		if (stands === undefined || carried === undefined) return one;
		return {
			...one,
			stands: mergedWhen(stands, carried.merged),
			asLeft: true,
		};
	});
}

/**
 * `change` as this machine itself read it: without the standing
 * another machine said, where it stands by one. What asks a host goes
 * by this, so a change is asked of from here whatever was said of it.
 */
export function asReadHere(change: OwnChange): OwnChange {
	if (!change.asLeft) return change;
	const { stands: _said, asLeft: _mark, ...read } = change;
	return read;
}
