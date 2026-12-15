/**
 * Whether a log that holds a roll's record is a fork of the fresh log
 * the roll wrote.
 *
 * A roll writes its record on the fresh log, whose header names the
 * log that rolled. A session forked from the fresh one copies the
 * record with the rest of its branch, and its header names the log it
 * was made of. The fresh log's session carries on as the peer the
 * rolled one was; a fork lives beside it, and were it read as carrying
 * on too, two sessions would each be the one the rolled log became.
 */

import { isRecord } from "../record.ts";
import { rolledFrom } from "./rollover.ts";

/**
 * Whether `header` names another log than the one the record on
 * `branch` says rolled, or names none. Not so where the branch holds
 * no record, and not so where the log says no header, which tells the
 * two apart for nobody.
 */
export function forkOfRolled(
	branch: readonly unknown[],
	header: unknown,
): boolean {
	if (!isRecord(header)) return false;
	const rolled = rolledFrom(branch);
	return rolled !== undefined && header.parentSession !== rolled.parentSession;
}
