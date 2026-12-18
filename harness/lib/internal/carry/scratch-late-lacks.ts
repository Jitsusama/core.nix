/**
 * What an arrival's record says its scratch still lacks for want of
 * its archive, which `pi-carry lays` then takes up (scratch-late.ts),
 * and the carry that brought no archive at all and is taken up the
 * same way.
 *
 * Three whys are mended by asking again, and are what a session's
 * own pi asks for as a run begins: an archive that wasn't there, a
 * scratch sent ahead whose folder another process held as its carry
 * arrived, and one whose placing was stopped part-way
 * (scratch-ahead-placed.ts). The last two are said under the
 * archive's name whether or not the carry brought one: a carry that
 * follows a pass sent ahead brings none where nothing changed
 * since, and its scratch is then placed from the passes alone.
 */

import { isRecord } from "../record.ts";
import type { Handover } from "./handover.ts";
import { HELD_BY_ANOTHER } from "./scratch-ahead-held.ts";
import { lastNamedIn, PLACING_CUT } from "./scratch-ahead-placed.ts";
import { ARCHIVE_ABSENT, archiveNamedIn } from "./scratch-laid.ts";

/** How a why opens that asking again mends. */
const MENDED_BY_ASKING = [ARCHIVE_ABSENT, HELD_BY_ANOTHER, PLACING_CUT];

/** Whether `why` is one asking again mends. */
const mends = (why: string): boolean =>
	MENDED_BY_ASKING.some((opens) => why.startsWith(opens));

/**
 * Whether `scratch`, as a record says one, wasn't laid for want of
 * `archive`: one that wasn't there, or a placing asking again
 * mends, or with `any` one unlaid for whatever its why.
 */
export function lacksArchive(
	scratch: unknown,
	archive: string,
	any: boolean,
): boolean {
	if (!isRecord(scratch) || scratch.laid !== false) return false;
	if (!Array.isArray(scratch.stayed)) return false;
	return scratch.stayed.some(
		(one: unknown) =>
			isRecord(one) &&
			one.path === archive &&
			typeof one.why === "string" &&
			(any || mends(one.why)),
	);
}

/**
 * Whether `handover` says its scratch follows a pass sent ahead and
 * names no archive: nothing is to land for it, and its scratch is
 * placed from the folder its passes stand in.
 */
export function placedAlone(handover: Handover): boolean {
	if (archiveNamedIn(handover) !== undefined) return false;
	return typeof lastNamedIn(handover) === "object";
}
