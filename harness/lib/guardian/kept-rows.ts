/**
 * The rows a session holds for its person's word, kept on disk, one
 * file a session, under this machine's state.
 *
 * A row lived with the process that raised it (wanted.ts), and a
 * session started again is another process. On 16 December a close
 * held for the person's yes left their list a minute after a new
 * harness was laid on its machine, with no key of theirs, and
 * nothing raised it again; a look standing beside it on another
 * session came back ten seconds on, since a look's record lies on
 * disk and each start raises it anew. So a row is written here as it
 * is raised, answered or lowered, and the start that follows raises
 * again what the file holds.
 *
 * Only what says the row is kept: its act, its words, when it was
 * first held and the count its raising had, so it is raised again
 * saying the same, letter for letter, under the name it had: the
 * person's daemon knows an ask by its session, its kind, its start
 * and that count (modules/agents/src/wants.rs, `known`), so it rings
 * for the row no second time, keeps it put off where they put it
 * off, and hands on an answer given while its session was away. A
 * yes is never kept: their word
 * is given to a session that runs, and a file is no place to find
 * one. pi's state is read-only to a fenced command
 * (lib/internal/fence/fence-read-only.ts), so what lies here was
 * written by a pi and by no command a session ran.
 */

import { readdirSync, readFileSync, rmSync, statSync } from "node:fs";
import { join } from "node:path";
import { stateDir } from "../internal/paths.ts";
import { isRecord } from "../internal/record.ts";
import { isRaising } from "../internal/session/wants.ts";
import { writeWhole } from "../internal/write-whole.ts";

/** A row as its session's file holds it while its act waits. */
export interface KeptRow {
	/** The act it holds, as its guard names it. */
	readonly key: string;
	/** What it says is held. */
	readonly what: string;
	/** When the act was first held, in ms: the row's start and its mark. */
	readonly at: number;
	/** Whether a yes typed in the session's own window takes it too. */
	readonly typed: boolean;
	/** Set once they left it on its row: it is kept, and no row stands. */
	readonly left?: true;
	/** What its yes is called. */
	readonly yes: string;
	/** What else its yes covers, where it covers more. */
	readonly more?: string;
	/** What the answer that leaves it undone is called, where it has a name. */
	readonly leave?: string;
	/** Why it is held, where that is not that no line asks for the act. */
	readonly since?: string;
	/** The count its row was raised under, where its wants said one. */
	readonly raised?: number;
}

/** Where sessions' kept rows are, one file a session. */
export function keptRowsDir(): string {
	return stateDir("held-rows");
}

/** The file of `session`'s kept rows; its id is a name, never a path. */
function fileOf(dir: string, session: string): string {
	return join(dir, `${session.replace(/[^A-Za-z0-9._-]/g, "_")}.json`);
}

/** `value` where it is text, else nothing. */
const text = (value: unknown): string | undefined =>
	typeof value === "string" ? value : undefined;

/** A kept row read from a file's entry, or nothing when it isn't one. */
function rowFrom(data: unknown): KeptRow | undefined {
	if (!isRecord(data)) return undefined;
	const { key, what, at, yes } = data;
	if (typeof key !== "string" || typeof what !== "string") return undefined;
	if (typeof yes !== "string") return undefined;
	if (typeof at !== "number" || !Number.isSafeInteger(at)) return undefined;
	const more = text(data.more);
	const leave = text(data.leave);
	const since = text(data.since);
	const { raised } = data;
	return {
		key,
		what,
		at,
		// One that doesn't say is taken by a typed yes, as a row is.
		typed: data.typed !== false,
		...(data.left === true ? { left: true as const } : {}),
		yes,
		...(more === undefined ? {} : { more }),
		...(leave === undefined ? {} : { leave }),
		...(since === undefined ? {} : { since }),
		// One that is no count is left out: the row then counts anew.
		...(isRaising(raised) ? { raised } : {}),
	};
}

/**
 * The rows `session`'s file holds, one an act, the last said of it:
 * none where it has no file, or one nothing can be read from, since
 * a row that can't be said as it was is raised anew when its act is
 * next tried.
 */
export function readKeptRows(session: string, dir = keptRowsDir()): KeptRow[] {
	let read: unknown;
	try {
		read = JSON.parse(readFileSync(fileOf(dir, session), "utf8"));
	} catch {
		// No file, or one cut short: nothing is known to stand.
		return [];
	}
	if (!isRecord(read) || !Array.isArray(read.rows)) return [];
	const rows = new Map<string, KeptRow>();
	for (const one of read.rows) {
		const row = rowFrom(one);
		if (row) rows.set(row.key, row);
	}
	return [...rows.values()];
}

/**
 * Write the rows that stand for `session`, for its owner alone to
 * read, or take its file away where none does. A file that can't be
 * written costs the session nothing but the row's return after a
 * start: the row stands in its process all the same.
 */
export function writeKeptRows(
	session: string,
	rows: readonly KeptRow[],
	dir = keptRowsDir(),
): void {
	const file = fileOf(dir, session);
	try {
		if (rows.length === 0) rmSync(file, { force: true });
		else writeWhole(file, `${JSON.stringify({ rows })}\n`, { mode: 0o600 });
	} catch {
		// A disk that takes no write: the row lives with its process.
	}
}

/**
 * Take away each file nothing wrote to in `forMs`, but the one of
 * the session `but` names: a session whose rows nothing touched for
 * that long is taken for one that is gone, whose rows no start will
 * raise.
 */
export function sweepKeptRows(
	now: number,
	forMs: number,
	but: string,
	dir = keptRowsDir(),
): void {
	const own = fileOf(dir, but);
	let names: string[];
	try {
		names = readdirSync(dir);
	} catch {
		// No folder yet: nothing was ever kept.
		return;
	}
	for (const name of names) {
		const file = join(dir, name);
		if (!name.endsWith(".json") || file === own) continue;
		try {
			if (now - statSync(file).mtimeMs >= forMs) rmSync(file, { force: true });
		} catch {
			// Gone meanwhile, by another session's sweep.
		}
	}
}
