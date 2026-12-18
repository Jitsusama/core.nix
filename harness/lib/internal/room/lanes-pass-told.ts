/**
 * Telling a living session, once, that the folder it began in is
 * left where it stands: the part of the machine's sweep of session
 * folders (`lanes-pass.ts`) that says anything to a session.
 *
 * Of several living sessions that began in one folder, the one the
 * folder is named for is told, else the oldest. Who was told of a
 * folder is kept in a file beside the list while the folder is
 * listed, however it is judged, so a session isn't told again after
 * a pass that couldn't say whether it lives.
 */

import { readFileSync } from "node:fs";
import { basename } from "node:path";
import { sessionAddress } from "../../mesh/address.ts";
import { oneLine } from "../../mesh/one-line.ts";
import { messageOf } from "../carry/message.ts";
import { isRecord } from "../record.ts";
import { writeWhole } from "../write-whole.ts";
import type { LaneRow } from "./lanes-listed.ts";

/** What telling reads of the pass that asks. */
export interface Telling {
	/** The file that keeps which sessions were told of which folders. */
	readonly toldAt: string;
	/** This machine, as a line names it. */
	readonly machine: string;
	/** Says `text` to the session at `address`; answers why it wasn't said, or nothing. */
	readonly say: (address: string, text: string) => Promise<string | undefined>;
}

/** The sessions told of each folder, as the file at `path` keeps them. */
function toldBefore(path: string): Map<string, string[]> {
	try {
		const kept: unknown = JSON.parse(readFileSync(path, "utf8"));
		if (!isRecord(kept)) return new Map();
		return new Map(
			Object.entries(kept).flatMap(([folder, ids]) =>
				Array.isArray(ids)
					? [[folder, ids.filter((id) => typeof id === "string")]]
					: [],
			),
		);
	} catch {
		// None kept, or none this reads: a session may then be told twice,
		// which costs it a line.
		return new Map();
	}
}

/** What a living session is told of the folder it began in. */
function toldText(ask: Telling, row: LaneRow, id: string, by: string) {
	const bytes = row.bytes === undefined ? "" : `, holding ${row.bytes} bytes`;
	return `${ask.machine}: the folder ${row.folder} is left where it stands${bytes}, since session ${id} began in it and ${by}. This machine's sweep takes such a folder only once every session that began in it has ended and nobody stands in it, after a capture of what is only in it. Where your work in it is done, giving back its trees and ending the session lets it go; where it is still needed, nothing is asked of you. This is said once.`;
}

/** The living session of `row` that is told of it: the one its folder is named for, else the oldest. */
function toldOf(row: LaneRow): LaneRow["sessions"][number] | undefined {
	const living = row.sessions
		.filter((one) => one.is === "lives")
		.sort((one, other) => one.id.localeCompare(other.id));
	const tail = basename(row.folder).slice(-8);
	return living.find((one) => one.id.toLowerCase().endsWith(tail)) ?? living[0];
}

/** Why `text` wasn't said to `address`, a throw read as why, or nothing. */
async function unsaid(
	ask: Telling,
	address: string,
	text: string,
): Promise<string | undefined> {
	try {
		return await ask.say(address, text);
	} catch (error) {
		return oneLine(messageOf(error));
	}
}

/**
 * Tells a living session of each folder one began in, once; answers
 * how many it told now. A line a session didn't get is said at the
 * next pass.
 */
export async function tellLiving(
	ask: Telling,
	rows: readonly LaneRow[],
): Promise<number> {
	const before = toldBefore(ask.toldAt);
	const told = new Map<string, string[]>();
	let now = 0;
	for (const row of rows) {
		const ids = [...(before.get(row.folder) ?? [])];
		const one = row.is === "lives" ? toldOf(row) : undefined;
		if (one !== undefined && !ids.includes(one.id)) {
			const text = toldText(ask, row, one.id, one.by);
			if ((await unsaid(ask, sessionAddress(one.id), text)) === undefined) {
				ids.push(one.id);
				now += 1;
			}
		}
		if (ids.length > 0) told.set(row.folder, ids);
	}
	try {
		writeWhole(ask.toldAt, `${JSON.stringify(Object.fromEntries(told))}\n`);
	} catch {
		// Not kept: a session told now is told again at the next pass.
	}
	return now;
}
