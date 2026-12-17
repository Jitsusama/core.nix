/**
 * The one file a machine's pains are kept in: a line for each call
 * that was refused or failed, written by the session that met it.
 *
 * Every session on the machine adds to `pains.jsonl` in the folder, so
 * a program that reads no session can count what the machine's
 * sessions ran into, and a session can tell that what it just met has
 * been met before, by others. A machine in two realms keeps a folder
 * for each, as it keeps their meshes apart: a pain is put to the
 * network of the realm whose sessions met it. A line is added in one short append,
 * which lands whole among other writers'. Past {@link PAINS_MAX_BYTES}
 * the file moves aside to `pains.jsonl.1`, replacing the one there, so
 * no more than twice the bound stays on disk. Two sessions that pass
 * the bound together may each move it, and the second then replaces
 * the first's with a file of a line or two: counts are lost there,
 * nothing else.
 *
 * A line holds the pain's kind, its tool, its signature and the
 * signature's words (`met.ts`), the session and the time: nothing of
 * what the call was asked or what it answered past those words. A
 * line read back is held to the same shape, and to a signature that is
 * its own words': a session is told in the harness's voice what these
 * lines say, so a line something else wrote says nothing.
 *
 * A program with no session in it says its own pain into the same
 * file, a line under {@link PROGRAM} in a session's place and
 * {@link PROGRAM_NAMED} and its own name in a tool's, so one count
 * reads both and neither's lines count toward the other's pain.
 *
 * Nothing here throws. A line that can't be kept is lost, and its
 * caller told so: no call ever waits on its count.
 */

import { appendFile, mkdir, readFile, rename, stat } from "node:fs/promises";
import { join } from "node:path";
import { realmSegments } from "../machine/realm.ts";
import { stateDir } from "../paths.ts";
import { isRecord } from "../record.ts";
import {
	type Met,
	type PainKind,
	SIGN,
	signatureWords,
	signOf,
	TOOL,
	WORDS_MAX,
} from "./met.ts";

/** One pain a session met. */
export interface Pain extends Met {
	/** When the call ended, as an ISO time. */
	readonly at: string;
	readonly session: string;
}

/** What a program's own line is kept under, where a session's id is. */
export const PROGRAM = "program";

/**
 * What opens the name a program's line is kept under, where a tool's
 * is: no tool is named so, and the name is part of what a pain is
 * signed by, so a program's lines never count toward a tool's pain.
 */
export const PROGRAM_NAMED = "program:";

/** Past this size the file moves aside to `.1`, replacing the one there. */
export const PAINS_MAX_BYTES = 1024 * 1024;

/** What a session's id reads as, kept or read back. */
const SESSION = /^[A-Za-z0-9_-]{1,80}$/u;

/**
 * The folder the machine's pains are kept in: the session's realm's
 * own, inside the machine's, where the session is in another realm
 * than the machine's home one.
 */
export function painsFolder(): string {
	return join(stateDir("own-pain"), ...realmSegments());
}

/** The file in `folder` every pain is added to. */
export function painsFile(folder: string): string {
	return join(folder, "pains.jsonl");
}

/** The file the one before it was moved aside to. */
const movedAside = (folder: string) => `${painsFile(folder)}.1`;

/** `words` as one line of at most {@link WORDS_MAX} characters. */
function oneShortLine(words: string): string {
	return words
		.replace(/[\p{Cc}\s]+/gu, " ")
		.trim()
		.slice(0, WORDS_MAX)
		.trimEnd();
}

/** Whether `value` names a kind of pain. */
function isKind(value: unknown): value is PainKind {
	return value === "refused" || value === "failed";
}

/**
 * Whether `row` is a line this file keeps: a tool and a session that
 * read as ones, a program's name where and only where a program said
 * it, the signature of its own kind, tool and words, and words that
 * are six made alike as an answer's are. Anything of the account can
 * write the file and work a signature out, so a line written there
 * says no more to a session than a real one could.
 */
function isKept(row: Pain): boolean {
	return (
		TOOL.test(row.tool) &&
		SESSION.test(row.session) &&
		(row.session === PROGRAM) === row.tool.startsWith(PROGRAM_NAMED) &&
		SIGN.test(row.sign) &&
		row.sign === signOf(row.kind, row.tool, row.words) &&
		row.words === signatureWords(row.words)
	);
}

/**
 * Add `row` to the file in `folder`, answering whether it was kept.
 * The folder and the file are the account's alone: a line names a
 * session and what stopped it.
 */
export async function keepPain(folder: string, row: Pain): Promise<boolean> {
	const line = { ...row, words: oneShortLine(row.words) };
	// A signature that is not the line's own is never kept: a file is
	// named by it, and a session is told what the line says.
	if (!isKept(line)) return false;
	try {
		await mkdir(folder, { recursive: true, mode: 0o700 });
		const file = painsFile(folder);
		const size = await stat(file).then(
			(found) => found.size,
			() => 0,
		);
		if (size > PAINS_MAX_BYTES) await rename(file, movedAside(folder));
		await appendFile(file, `${JSON.stringify(line)}\n`, { mode: 0o600 });
		return true;
	} catch {
		// A full disk, a read-only home or a fence that keeps the folder
		// from being written: the line is lost, as the comment above says.
		return false;
	}
}

/** A line of the file as a pain, or nothing where it isn't one. */
function rowOf(line: string): Pain | undefined {
	let read: unknown;
	try {
		read = JSON.parse(line);
	} catch {
		// Half a line, or something else's: no pain.
		return undefined;
	}
	if (!isRecord(read)) return undefined;
	const { at, kind, tool, sign, words, session } = read;
	if (typeof at !== "string" || Number.isNaN(Date.parse(at))) return undefined;
	if (!isKind(kind)) return undefined;
	if (typeof tool !== "string" || typeof sign !== "string") return undefined;
	if (typeof words !== "string" || typeof session !== "string") {
		return undefined;
	}
	const row = { at, kind, tool, sign, words: oneShortLine(words), session };
	return isKept(row) ? row : undefined;
}

/**
 * Every pain kept in `folder` at or after `since`, in the order kept,
 * the file moved aside read first. A file that isn't there or won't
 * read, one grown far past the bound this keeps its own to, and a line
 * that is no pain, count for nothing.
 */
export async function painsSince(
	folder: string,
	since: number,
): Promise<Pain[]> {
	const rows: Pain[] = [];
	for (const file of [movedAside(folder), painsFile(folder)]) {
		const text = await stat(file)
			.then((found) =>
				found.size > 2 * PAINS_MAX_BYTES ? "" : readFile(file, "utf8"),
			)
			.catch(() => "");
		for (const line of text.split("\n")) {
			const row = rowOf(line);
			if (row !== undefined && Date.parse(row.at) >= since) rows.push(row);
		}
	}
	return rows;
}
