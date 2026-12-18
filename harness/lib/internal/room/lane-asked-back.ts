/**
 * The file that keeps which sessions asked for which folders back:
 * read, added to, and its rows dropped once their folders lie
 * nowhere.
 *
 * A living session that asks for a folder set aside is given it
 * back, and is read from then on as a session of that folder, so the
 * folder stays while the asker lives (`lane-aside.ts`). Who asked is
 * kept here, a row a folder by where it stood, the sessions that
 * asked for it in the order they did. Until 18 December 2026 no row
 * was ever dropped, so the file kept one for every folder ever asked
 * back, long after the folder had gone.
 *
 * A row is dropped only where it is one a giving back wrote, a
 * folder of a session's shape right in the room's trees, and a
 * folder of that name lies neither there nor in any place a pass
 * moves one to: with no folder there is nothing left for its askers
 * to keep. One that can't be looked at counts as lying there. A file
 * that doesn't read is left as it is, since written anew it would
 * forget the living askers of other folders.
 *
 * Whoever writes it holds the pass's lock (`lanes-pass.ts`), so a
 * giving back and a pass never write it at once.
 */

import { readFileSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import { oneLine } from "../../mesh/one-line.ts";
import { messageOf } from "../carry/message.ts";
import { isRecord } from "../record.ts";
import { writeWhole } from "../write-whole.ts";
import { laneShaped, liesAt } from "./lane.ts";

/**
 * The sessions that asked for each folder back, as the file at
 * `path` keeps them: none where no file is there, and why where one
 * is there that doesn't read, since it may name a living session of
 * any folder.
 */
export function askedBackAt(path: string): Map<string, string[]> | string {
	let kept: unknown;
	try {
		kept = JSON.parse(readFileSync(path, "utf8"));
	} catch (error) {
		if (isRecord(error) && error.code === "ENOENT") return new Map();
		kept = undefined;
	}
	const unread = `the file of who asked for a folder back, ${path}, doesn't read, and it may name a living session of any folder; mending it lifts this`;
	if (!isRecord(kept)) return unread;
	const asked = new Map<string, string[]>();
	for (const [folder, ids] of Object.entries(kept)) {
		if (!Array.isArray(ids) || !ids.every((id) => typeof id === "string")) {
			return unread;
		}
		asked.set(folder, ids);
	}
	return asked;
}

/** Writes `asked` as the file at `path`, durably. */
const askedWritten = (path: string, asked: Map<string, string[]>): void =>
	writeWhole(path, `${JSON.stringify(Object.fromEntries(asked))}\n`, {
		durable: true,
	});

/**
 * Keeps in the file at `path` that `session` asked for the folder
 * that stood at `stood`. It throws where the file doesn't read:
 * written anew it would forget the living askers of other folders.
 */
export function askedBackKept(
	path: string,
	stood: string,
	session: string,
): void {
	const kept = askedBackAt(path);
	if (typeof kept === "string") throw new Error(kept);
	const ids = new Set([...(kept.get(stood) ?? []), session]);
	askedWritten(path, new Map([...kept, [stood, [...ids]]]));
}

/** What came of dropping the rows whose folders lie nowhere. */
export interface RowsDropped {
	/** Each folder whose row was dropped, by where it stood. */
	readonly dropped: readonly string[];
	/** Why none was dropped, where the file couldn't be read or written. */
	readonly why?: string;
}

/**
 * Drops from the file at `path` each row of a folder that lies
 * nowhere: one of a session's shape right in `trees`, with nothing
 * of its name there or in any of `places`, the folders a pass moves
 * one to. Answers the rows dropped; the file is written only where
 * one was. It never throws.
 */
export function staleRowsDropped(
	path: string,
	trees: string,
	places: readonly string[],
): RowsDropped {
	try {
		const kept = askedBackAt(path);
		if (typeof kept === "string") return { dropped: [], why: kept };
		const dropped = [...kept.keys()].filter((stood) => {
			const name = basename(stood);
			return (
				dirname(stood) === trees &&
				laneShaped(name) &&
				![trees, ...places].some((place) => liesAt(join(place, name)))
			);
		});
		if (dropped.length === 0) return { dropped };
		askedWritten(
			path,
			new Map([...kept].filter(([stood]) => !dropped.includes(stood))),
		);
		return { dropped };
	} catch (error) {
		return { dropped: [], why: oneLine(messageOf(error)) };
	}
}

/** What the pass's line says of the rows dropped. */
export function rowsSaid(rows: RowsDropped): string {
	const why = rows.why === undefined ? "" : `, none dropped since ${rows.why}`;
	const each = rows.dropped.length === 0 ? "" : `: ${rows.dropped.join(", ")}`;
	return `${rows.dropped.length} rows dropped of who asked back a folder that lies nowhere now${each}${why}`;
}
