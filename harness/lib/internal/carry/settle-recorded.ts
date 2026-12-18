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
 * it holds no such word until its node hands one, with the asking
 * that lets the scratch go (settle-landed-recorded.ts), and its
 * record says so.
 *
 * That asking and this one come in either order and neither knows
 * what the other said, so each keeps what it was told and what it
 * said (left-kept.ts), and the record is made of both: what became
 * of the trees by the newest settle of the whole carry, and what
 * the landing said and what of the scratch stays by the newest
 * letting-go, whose word of the landing stands over any other.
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
import { stateDir } from "../paths.ts";
import { landingSaidHome } from "./arrival-home.ts";
import { doneFileOf, type Handover, readHandover } from "./handover.ts";
import { keepLeft, keptOf, type LeftKept, settledRead } from "./left-kept.ts";
import { ownHandover } from "./left-own-handover.ts";
import {
	type LandingHanded,
	type Recording,
	type RecordLine,
	recordLine,
	recordOf,
	writeLeftRecord,
} from "./left-record.ts";
import { messageOf } from "./message.ts";
import { writtenAt } from "./record-reads.ts";
import type { SettleLine } from "./settle.ts";
import { handoverHere, type SettleAsked, settledHere } from "./settle-here.ts";

/** The folder of this machine's state its settles keep what they said in. */
const STATE = "carry-settle";

/** One ask to settle a session's carry here and record how it left. */
export interface RecordedAsked extends Omit<SettleAsked, "say"> {
	readonly say: (line: SettleLine | RecordLine) => void;
	/** What its landing said, where the asker was handed it. */
	readonly landing?: LandingHanded | undefined;
	/** This machine's clock, in milliseconds, where a test names one. */
	readonly now?: number;
	/** Where what the asks of a carry said is kept, where a test names it. */
	readonly state?: string;
}

/** Whose carry an ask records, and where what is kept of it lies. */
export type CarryAsked = Pick<
	RecordedAsked,
	"workspaces" | "hypha" | "session" | "state"
>;

/** A carry of a session that this machine holds the done file of. */
export interface Carried {
	readonly from: string;
	readonly here: string;
	readonly file: string;
	readonly done: Handover;
	/** What the asks of it said before, where its done file bears a stamp. */
	readonly kept: LeftKept | undefined;
}

/** The carry of `session` this machine's records name, with what is kept of it. */
export function carriedHere(
	asked: CarryAsked,
	names: NonNullable<RecordedAsked["names"]>,
): Carried | undefined {
	const { workspaces, hypha, session } = asked;
	const found = handoverHere(workspaces, hypha, session, names);
	if ("untold" in found) return undefined;
	const file = doneFileOf(found.from, session);
	const done = readHandover(file);
	if (done === undefined) return undefined;
	const kept =
		typeof done.at === "string"
			? keptOf(asked.state ?? stateDir(STATE), hypha, session, done.at)
			: undefined;
	return { ...found, file, done, kept };
}

/**
 * Writes the record `recording` comes to beside the done file in
 * `carried.from`, keeps `said`, what this ask adds to what is kept
 * of the carry, and answers the record's line. Never throws: a
 * record that can't be made or written is one that isn't whole.
 */
export function recorded(
	asked: CarryAsked,
	carried: Carried,
	recording: Recording,
	said: Omit<LeftKept, "carry">,
): RecordLine {
	const { hypha, session } = asked;
	const { done, kept } = carried;
	try {
		const record = recordOf(recording);
		writeLeftRecord(carried.from, record);
		if (typeof done.at === "string") {
			try {
				const state = asked.state ?? stateDir(STATE);
				keepLeft(state, hypha, session, { ...kept, ...said, carry: done.at });
			} catch {
				// Not kept: the other ask reads this half as unknown, and says so.
			}
		}
		return recordLine(record);
	} catch (error) {
		return {
			kind: "record",
			session,
			whole: false,
			lacks: [
				`This machine's record of how it left couldn't be written: ${messageOf(error)}`,
			],
		};
	}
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
	const carried = carriedHere(asked, names);
	if (carried === undefined) return code;
	const { done, file, kept } = carried;
	const now = asked.now ?? Date.now();
	const scratch = join(asked.workspaces, asked.hypha);
	const landed = kept?.landed;
	asked.say(
		recorded(
			asked,
			carried,
			{
				done,
				landing:
					landed?.handed ??
					asked.landing ??
					landingSaidHome(scratch, asked.session, writtenAt(file) ?? now, now),
				shed: landed?.shed,
				settled,
				own: ownHandover(scratch),
				now,
			},
			{ settled: settledRead(settled) },
		),
	);
	return code;
}
