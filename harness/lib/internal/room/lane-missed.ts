/**
 * The folders set aside as ones no record spoke for that a living
 * session then asked back: kept in a file, and said by every pass
 * while the folder stands again.
 *
 * A folder no record speaks for is set aside on the reading that
 * nobody's work is in it (`lane-unrecorded.ts`). A living session
 * that asks for one back shows that reading wrong: a record of a
 * living session was missed. The folder comes back whole, so nothing
 * is lost, but whoever keeps the rule is owed word of it, and the
 * session that asked says it only to itself. So that it asked is
 * kept here, a row a giving back, and the sweep's journal says a
 * line for each at every pass while the folder stands under its
 * name, where whoever reads a machine's journal meets it.
 *
 * A file that is there and doesn't read is left as it is: written
 * anew it would forget every sign it held. A giving back then says
 * why its own sign couldn't be kept, and every pass says one line
 * of the file, until it is mended or removed.
 *
 * Known wrong: no row is ever dropped, so the file grows by one for
 * each such folder asked back, and a row whose folder has gone is
 * only passed over.
 */

import { existsSync, readFileSync } from "node:fs";
import { oneLine } from "../../mesh/one-line.ts";
import { messageOf } from "../carry/message.ts";
import { isRecord } from "../record.ts";
import { writeWhole } from "../write-whole.ts";

/** A folder set aside as one no record spoke for that a session asked back. */
export interface Missed {
	/** Where it stood, and stands again. */
	readonly folder: string;
	/** The session that asked for it. */
	readonly asker: string;
	/** When it was set aside, and when it was given back. */
	readonly movedAt: string;
	readonly backAt: string;
}

const text = (value: unknown): value is string => typeof value === "string";

/**
 * The rows the file at `path` keeps, none where no file is there;
 * why it doesn't read, where one is there that doesn't.
 */
function missedAt(path: string): Missed[] | string {
	let kept: unknown;
	try {
		kept = JSON.parse(readFileSync(path, "utf8"));
	} catch (error) {
		const gone =
			error instanceof Error && "code" in error && error.code === "ENOENT";
		return gone ? [] : oneLine(messageOf(error));
	}
	if (!Array.isArray(kept)) return "it holds no list of rows";
	const rows: Missed[] = [];
	for (const one of kept as unknown[]) {
		const { folder, asker, movedAt, backAt } = isRecord(one) ? one : {};
		if (!(text(folder) && text(asker) && text(movedAt) && text(backAt))) {
			return "a row of it names no folder, asker or time";
		}
		rows.push({ folder, asker, movedAt, backAt });
	}
	return rows;
}

/**
 * Keeps `one` in the file at `path`, after the rows it holds;
 * answers why it couldn't be kept, or nothing. A file there that
 * doesn't read is left as it is.
 */
export function missedKept(path: string, one: Missed): string | undefined {
	const before = missedAt(path);
	if (typeof before === "string") {
		return `${path}, which keeps such folders, doesn't read (${before}) and is left as it is`;
	}
	try {
		writeWhole(path, `${JSON.stringify([...before, one])}\n`, {
			durable: true,
		});
		return undefined;
	} catch (error) {
		return oneLine(messageOf(error));
	}
}

/**
 * A line for each folder the file at `path` keeps that stands again
 * under its name: the sign that a living session's folder was set
 * aside, for the sweep's journal at every pass. One line of the
 * file itself where it doesn't read.
 */
export function missedLines(path: string): string[] {
	const kept = missedAt(path);
	if (typeof kept === "string") {
		return [
			`session folders: ${path}, which keeps each folder set aside as one no record spoke for that a living session asked back, doesn't read (${kept}), so none of them is said: mending or removing it lifts this`,
		];
	}
	return kept
		.filter((one) => existsSync(one.folder))
		.map(
			(one) =>
				`session folders: ${one.folder} was set aside on ${one.movedAt} as a folder no record spoke for, and session ${one.asker} asked for it back on ${one.backAt}: a living session's folder was set aside, which whoever keeps the rule that set it aside is owed word of`,
		);
}
