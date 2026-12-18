/**
 * `pi-carry settle` of a whole carry, with the record this machine
 * keeps of the session that left it (left-record.ts) written as it
 * ends, and one line said of that record after the settle's own.
 *
 * The record is made of what this machine reads for itself, its own
 * done file, what its settle said and what lies under the scratch's
 * own `handover`, and of the one thing it can't: what the session's
 * landing said. That word is handed in where the asker holds it, and
 * read from what a worker said home (arrival-home.ts) where this
 * machine is the session's home. A machine left for a worker beside
 * it holds no such word until its node hands one, and its record
 * says so.
 *
 * A settle asked of one tree writes none: it judges that tree alone
 * and says nothing of the carry. Nor does one that finds no done
 * file, which has no carry to record. Whatever becomes of the
 * record, the settle ends as it would have: a record that can't be
 * written is said as one that isn't whole, with why, so whoever
 * reads the line stops no machine on it.
 */

import { join } from "node:path";
import { namesHere } from "../machine/machine.ts";
import { landingSaidHome } from "./arrival-home.ts";
import { doneFileOf, readHandover } from "./handover.ts";
import { ownHandover } from "./left-own-handover.ts";
import {
	type LandingHanded,
	type RecordLine,
	recordLine,
	recordOf,
	writeLeftRecord,
} from "./left-record.ts";
import { messageOf } from "./message.ts";
import { writtenAt } from "./record-reads.ts";
import type { SettleLine } from "./settle.ts";
import { handoverHere, type SettleAsked, settledHere } from "./settle-here.ts";

/** One ask to settle a session's carry here and record how it left. */
export interface RecordedAsked extends Omit<SettleAsked, "say"> {
	readonly say: (line: SettleLine | RecordLine) => void;
	/** What its landing said, where the asker was handed it. */
	readonly landing?: LandingHanded | undefined;
	/** This machine's clock, in milliseconds, where a test names one. */
	readonly now?: number;
}

/**
 * Settles the carry asked of as {@link settledHere} does, answering
 * its code, and where it was asked of the whole carry and a done
 * file names the session, writes this machine's record of it and
 * says the record's line last.
 */
export async function settledRecorded(asked: RecordedAsked): Promise<number> {
	const names = asked.names ?? namesHere();
	const settled: SettleLine[] = [];
	const code = await settledHere({
		...asked,
		names,
		say: (line) => {
			settled.push(line);
			asked.say(line);
		},
	});
	if (asked.tree !== undefined) return code;
	const { workspaces, hypha, session } = asked;
	const found = handoverHere(workspaces, hypha, session, names);
	if ("untold" in found) return code;
	const file = doneFileOf(found.from, session);
	const done = readHandover(file);
	if (done === undefined) return code;
	const now = asked.now ?? Date.now();
	const scratch = join(workspaces, hypha);
	try {
		const record = recordOf({
			done,
			landing:
				asked.landing ??
				landingSaidHome(scratch, session, writtenAt(file) ?? now, now),
			settled,
			own: ownHandover(scratch),
			now,
		});
		writeLeftRecord(found.from, record);
		asked.say(recordLine(record));
	} catch (error) {
		asked.say({
			kind: "record",
			session,
			whole: false,
			lacks: [
				`This machine's record of how it left couldn't be written: ${messageOf(error)}`,
			],
		});
	}
	return code;
}
