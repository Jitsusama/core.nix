/**
 * The one file a mechanism's holdings are kept in: a line each time its
 * condition held, saying how often it fired.
 *
 * A mechanism that stops running leaves no trace of its own: a proof,
 * a bound or a log of what it did can't show an act that never
 * happened. A study of 15 December 2026 found that in ten days of one
 * cloud machine's sessions neither cache warmer had kept an idle
 * session's cache, and each rest's wake wrote its whole conversation
 * to the cache again; nothing said so. So the times a mechanism
 * should have run are written down beside the times it did, where a
 * program that reads no session can count them.
 *
 * One file, `firings.jsonl` in the folder, for every mechanism and
 * every session on the machine. A line is added in one short append,
 * which lands whole among other writers'. Past {@link FIRINGS_MAX_BYTES}
 * the file moves aside to `firings.jsonl.1`, replacing the one there,
 * so no more than twice the bound stays on disk. Two sessions that
 * pass the bound together may each move it, and the second then
 * replaces the first's with a file of a line or two: counts are lost
 * there, nothing else.
 *
 * Nothing here throws. A line that can't be kept is lost, and its
 * caller told so: what a mechanism does never waits on its count.
 */

import { appendFile, mkdir, readFile, rename, stat } from "node:fs/promises";
import { join } from "node:path";
import { stateDir } from "../paths.ts";
import { isRecord } from "../record.ts";

/** One time a mechanism's condition held. */
export interface Held {
	/** When it was judged, as an ISO time. */
	readonly at: string;
	/** The mechanism, by its name here: lower-case words joined by dashes. */
	readonly mechanism: string;
	/** How often the mechanism fired for this holding; 0 when it did not. */
	readonly fired: number;
	readonly session: string;
	/** What the mechanism said of itself where it did not fire, in a line. */
	readonly why?: string;
	/**
	 * What it held for, where a count is matched against another record:
	 * a sum or an id, never words. A line the person typed is named by
	 * the sha256 of its words, so the lines kept can be counted against
	 * the lines judged and carried with no word of them kept here.
	 */
	readonly ref?: string;
}

/** Past this size the file moves aside to `.1`, replacing the one there. */
export const FIRINGS_MAX_BYTES = 1024 * 1024;

/** The longest reason a line keeps. */
const WHY_MAX = 160;

/** What a mechanism's name may be: it is also a file's name. */
const MECHANISM = /^[a-z][a-z-]{0,39}$/;

/** The longest session id a line is read with. */
const SESSION_MAX = 80;

/** What a holding's reference may be: a sum or an id, and no words. */
const REF = /^[A-Za-z0-9][A-Za-z0-9:._-]{0,79}$/;

/** The folder the machine's holdings are kept in. */
export function firingsFolder(): string {
	return stateDir("firings");
}

/** The file in `folder` every holding is added to. */
export function firingsFile(folder: string): string {
	return join(folder, "firings.jsonl");
}

/** The file the one before it was moved aside to. */
const movedAside = (folder: string) => `${firingsFile(folder)}.1`;

/**
 * `why` as one line of at most {@link WHY_MAX} characters, with no
 * control character in it: a reason can quote a provider's error, and
 * it is shown in a notice and a window.
 */
function oneShortLine(why: string): string {
	return why
		.replace(/[\p{Cc}\s]+/gu, " ")
		.trim()
		.slice(0, WHY_MAX);
}

/**
 * Add `row` to the file in `folder`, answering whether it was kept.
 * The folder and the file are the account's alone: a line names a
 * session and what its mechanisms did.
 */
export async function keepHeld(folder: string, row: Held): Promise<boolean> {
	// A name that is no mechanism's is never kept: a file is named by it.
	if (!MECHANISM.test(row.mechanism)) return false;
	try {
		await mkdir(folder, { recursive: true, mode: 0o700 });
		const file = firingsFile(folder);
		const size = await stat(file).then(
			(found) => found.size,
			() => 0,
		);
		if (size > FIRINGS_MAX_BYTES) await rename(file, movedAside(folder));
		const { why, ref, ...rest } = row;
		const line = {
			...rest,
			...(why !== undefined && { why: oneShortLine(why) }),
			// A reference that could hold words is dropped, never the line.
			...(ref !== undefined && REF.test(ref) && { ref }),
		};
		await appendFile(file, `${JSON.stringify(line)}\n`, { mode: 0o600 });
		return true;
	} catch {
		// A full disk, a read-only home or a fence that keeps the folder
		// from being written: the line is lost, as the comment above says.
		return false;
	}
}

/** A line of the file as a holding, or nothing where it isn't one. */
function rowOf(line: string): Held | undefined {
	let read: unknown;
	try {
		read = JSON.parse(line);
	} catch {
		// Half a line, or something else's: no holding.
		return undefined;
	}
	if (!isRecord(read)) return undefined;
	const { at, mechanism, fired, session, why, ref } = read;
	if (typeof at !== "string" || Number.isNaN(Date.parse(at))) return undefined;
	if (typeof mechanism !== "string" || !MECHANISM.test(mechanism)) {
		return undefined;
	}
	if (typeof fired !== "number" || !Number.isInteger(fired) || fired < 0) {
		return undefined;
	}
	if (typeof session !== "string" || session.length > SESSION_MAX) {
		return undefined;
	}
	return {
		at,
		mechanism,
		fired,
		session,
		...(typeof why === "string" && { why: oneShortLine(why) }),
		...(typeof ref === "string" && REF.test(ref) && { ref }),
	};
}

/**
 * Every holding kept in `folder` at or after `since`, in the order
 * kept, the file moved aside read first. A file that isn't there or
 * won't read, one grown far past the bound this keeps its own to, and
 * a line that is no holding, count for nothing.
 */
export async function heldSince(
	folder: string,
	since: number,
): Promise<Held[]> {
	const rows: Held[] = [];
	for (const file of [movedAside(folder), firingsFile(folder)]) {
		const text = await stat(file)
			.then((found) =>
				found.size > 2 * FIRINGS_MAX_BYTES ? "" : readFile(file, "utf8"),
			)
			.catch(() => "");
		for (const line of text.split("\n")) {
			const row = rowOf(line);
			if (row !== undefined && Date.parse(row.at) >= since) rows.push(row);
		}
	}
	return rows;
}
