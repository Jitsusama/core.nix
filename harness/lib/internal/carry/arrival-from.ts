/**
 * The machine a session was last carried here from, as this machine's
 * own record of its arrival says ([`arrival-record.ts`](arrival-record.ts)).
 *
 * A session's log is carried whole and says what it likes of where it
 * has been. The record of an arrival is written on the machine arrived
 * at, by the arrival itself, before the session's pi starts there: so
 * it is this machine's word for where the session came from, and what
 * a start holds a carried log's own word against.
 *
 * The record lies in the scratch of the quest the session was carried
 * under, which a start may not know yet, so every quest's is looked
 * in. It is read only where a start needs it.
 *
 * A quest's scratch is a folder its own commands can write to, so the
 * record is this machine's word only as far as nothing else wrote
 * there. An arrival dates its record by this machine's clock as it
 * ends, so one dated ahead of that clock is no arrival's and is not
 * taken: written so, it would outrank every arrival after it. One
 * dated in the past can still be written beside the true ones; that
 * closes only where the record is kept out of a quest's reach.
 */

import { readdirSync } from "node:fs";
import { join } from "node:path";
import { isMachineName } from "../machine/machine.ts";
import { isRecord } from "../record.ts";
import { recordRead } from "./arrival-record.ts";

/**
 * How far ahead of this machine's clock a record may be dated and
 * still be read: room for a clock set back since, a bound chosen and
 * not one measured.
 */
const AHEAD_MS = 60_000;

/** A session's id as a file is named by it: plain, with no path in it. */
const PLAIN = /^[A-Za-z0-9][A-Za-z0-9._-]*$/;

/**
 * The machine `session` last arrived here from, by the newest record
 * of its arrival under any quest's scratch in `workspaces`; nothing
 * where none holds one that reads as a record and is dated no more
 * than a minute ahead of `now`, or the session's id is no plain name.
 */
export function arrivedFrom(
	session: string,
	workspaces: string,
	now: number = Date.now(),
): string | undefined {
	return newestArrival(session, workspaces, now)?.from;
}

/** An arrival of a session here, as its record says it. */
export interface Arrived {
	/** The folder of `workspaces` its record lies under. */
	readonly under: string;
	readonly at: number;
	/** The machine it came from. */
	readonly from: string;
	/** The record whole, as it was read. */
	readonly record: Readonly<Record<string, unknown>>;
}

/**
 * `session`'s newest arrival here, by the same records and the same
 * care as {@link arrivedFrom}.
 */
export function newestArrival(
	session: string,
	workspaces: string,
	now: number = Date.now(),
): Arrived | undefined {
	if (!PLAIN.test(session)) return undefined;
	let newest: Arrived | undefined;
	for (const under of questsIn(workspaces)) {
		const arrival = arrivalIn(join(workspaces, under), session);
		if (
			arrival !== undefined &&
			arrival.at <= now + AHEAD_MS &&
			(newest === undefined || arrival.at > newest.at)
		) {
			newest = { under, ...arrival };
		}
	}
	return newest;
}

/** The folders of `workspaces`, by name; none where it can't be listed. */
function questsIn(workspaces: string): string[] {
	try {
		return readdirSync(workspaces);
	} catch {
		// No workspaces here, so no arrival was recorded here.
		return [];
	}
}

/** When `session` arrived and from where, by its record under `scratch`. */
function arrivalIn(
	scratch: string,
	session: string,
): Omit<Arrived, "under"> | undefined {
	let record: unknown;
	try {
		record = recordRead(scratch, session);
	} catch {
		// No record of it under this quest, or none that reads as one.
		return undefined;
	}
	if (!isRecord(record) || !isMachineName(record.from)) return undefined;
	const at = typeof record.at === "string" ? Date.parse(record.at) : Number.NaN;
	return Number.isNaN(at) ? undefined : { at, from: record.from, record };
}
