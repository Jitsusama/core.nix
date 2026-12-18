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
 * first held, and the start and the count its want said it under,
 * so it is raised again saying the same, letter for letter, under
 * the name it had: the person's daemon knows an ask by its session,
 * its kind, its start and that count (modules/agents/src/wants.rs,
 * `known`), so it rings for the row no second time, keeps it put off
 * where they put it off, and hands on an answer given while its
 * session was away. A session whose log rolls onto a fresh one
 * carries on under another id, and takes the rows of the one it was
 * ({@link takeKeptRows}). A yes is never kept: their word
 * is given to a session that runs, and a file is no place to find
 * one. pi's state is read-only to a fenced command
 * (lib/internal/fence/fence-read-only.ts), so what lies here was
 * written by a pi and by no command a session ran.
 *
 * The file keeps one thing more, beside its rows: what a panel left
 * unanswered began in the session ({@link KeptUnanswered},
 * unanswered.ts). On 18 December a session whose panel had gone
 * unanswered was started on a new install, came back knowing nothing
 * of it, and its mark left the person's list with no act of theirs.
 * A write of the rows keeps it, and the file goes once it holds
 * neither.
 */

import { readdirSync, readFileSync, rmSync, utimesSync } from "node:fs";
import { join } from "node:path";
import { sweepUnwritten } from "../internal/files/swept-daily.ts";
import { stateDir } from "../internal/paths.ts";
import { isRecord } from "../internal/record.ts";
import { isRaising } from "../internal/session/wants.ts";
import { writeWhole } from "../internal/write-whole.ts";

/**
 * The furthest a time lies from 1970, in ms, and is still a date. It
 * is the language's own limit, and no clock of this package.
 */
const LAST_DATE = 8_640_000_000_000_000;

/** How long what a writer that died left staged is kept, in ms. */
const STAGED_FOR_MS = 60 * 1000;

/** How often the folder is swept, in ms: once a day for the machine. */
const SWEEP_EVERY_MS = 24 * 60 * 60 * 1000;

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
	/**
	 * Set with `left` where a line they typed left it, and no answer on
	 * its row, and with `back` where the row such a line left stands again.
	 */
	readonly line?: true;
	/** Set where it stands again after they left it, for their press. */
	readonly back?: true;
	/** What it asks, apart from why, where it is one ask however often tried. */
	readonly asks?: string;
	/** Set where its words say that what it asks changed since they left it. */
	readonly changed?: true;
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
	/**
	 * When the want it stood under began, as an ISO time, where its
	 * wants said: its own start, or that of a row or a look that
	 * stood before it and gave their want its name.
	 */
	readonly began?: string;
}

/** What a panel left unanswered began in a session, as its file holds it. */
export interface KeptUnanswered {
	/** When the panel went unanswered, in ms: nobody is taken to be here since. */
	readonly since: number;
	/** The start its mark was said under, as an ISO time, where one was said. */
	readonly began?: string;
	/** Set where a run's end brought the mark down, and `since` stays. */
	readonly lowered?: true;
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
	// A time that is no date can't be said as a row's start.
	if (typeof at !== "number" || !Number.isSafeInteger(at)) return undefined;
	if (Math.abs(at) > LAST_DATE) return undefined;
	const began = text(data.began);
	const more = text(data.more);
	const leave = text(data.leave);
	const since = text(data.since);
	const asks = text(data.asks);
	const { raised } = data;
	return {
		key,
		what,
		at,
		// One that doesn't say is taken by a typed yes, as a row is.
		typed: data.typed !== false,
		...(data.left === true ? { left: true as const } : {}),
		...((data.left === true || data.back === true) && data.line === true
			? { line: true as const }
			: {}),
		...(data.left !== true && data.back === true
			? { back: true as const }
			: {}),
		...(asks === undefined ? {} : { asks }),
		...(data.changed === true ? { changed: true as const } : {}),
		yes,
		...(more === undefined ? {} : { more }),
		...(leave === undefined ? {} : { leave }),
		...(since === undefined ? {} : { since }),
		// One that is no count is left out: the row then counts anew.
		...(isRaising(raised) ? { raised } : {}),
		// One that is no time is left out: the row then begins at `at`.
		...(began !== undefined && Number.isFinite(Date.parse(began))
			? { began }
			: {}),
	};
}

/** A file that lies there and can't be read: nothing is known of it. */
const UNREAD = Symbol("unread");

/**
 * What `session`'s file holds: nothing where it has none, and
 * {@link UNREAD} where one lies there that can't be read, as one
 * cut short or a disk that fails for a moment leaves it.
 */
function lyingIn(
	dir: string,
	session: string,
): Record<string, unknown> | typeof UNREAD | undefined {
	let text: string;
	try {
		text = readFileSync(fileOf(dir, session), "utf8");
	} catch (error) {
		return isRecord(error) && error.code === "ENOENT" ? undefined : UNREAD;
	}
	try {
		const read: unknown = JSON.parse(text);
		return isRecord(read) ? read : UNREAD;
	} catch {
		return UNREAD;
	}
}

/** What `session`'s file holds, or nothing where it has none that reads. */
function heldIn(
	dir: string,
	session: string,
): Record<string, unknown> | undefined {
	const lying = lyingIn(dir, session);
	// No file, or one cut short: nothing is known to stand.
	return lying === UNREAD ? undefined : lying;
}

/**
 * The rows `session`'s file holds, one an act, the last said of it:
 * none where it has no file, or one nothing can be read from, since
 * a row that can't be said as it was is raised anew when its act is
 * next tried.
 */
export function readKeptRows(session: string, dir = keptRowsDir()): KeptRow[] {
	const read = heldIn(dir, session);
	if (!Array.isArray(read?.rows)) return [];
	const rows = new Map<string, KeptRow>();
	for (const one of read.rows) {
		const row = rowFrom(one);
		if (row) rows.set(row.key, row);
	}
	return [...rows.values()];
}

/** What a file's entry says a panel left unanswered began, or nothing. */
function unansweredFrom(data: unknown): KeptUnanswered | undefined {
	if (!isRecord(data)) return undefined;
	const { since } = data;
	// A time that is no date says nothing of when nobody was here.
	if (typeof since !== "number" || !Number.isSafeInteger(since)) {
		return undefined;
	}
	if (Math.abs(since) > LAST_DATE) return undefined;
	const began = text(data.began);
	return {
		since,
		// One that is no time is left out: the mark is then not said again.
		...(began !== undefined && Number.isFinite(Date.parse(began))
			? { began }
			: {}),
		...(data.lowered === true ? { lowered: true as const } : {}),
	};
}

/**
 * What `session`'s file says a panel left unanswered began there:
 * nothing where it has no file, says none or says one that can't be
 * read, since a session that knows of none asks its next call.
 */
export function readKeptUnanswered(
	session: string,
	dir = keptRowsDir(),
): KeptUnanswered | undefined {
	return unansweredFrom(heldIn(dir, session)?.unanswered);
}

/**
 * Write `session`'s file as holding `rows` and `unanswered`, for its
 * owner alone to read, or take it away where it would hold neither.
 */
function writeHeld(
	dir: string,
	session: string,
	rows: readonly unknown[],
	unanswered: KeptUnanswered | undefined,
): void {
	const file = fileOf(dir, session);
	const held = { rows, ...(unanswered === undefined ? {} : { unanswered }) };
	try {
		if (rows.length === 0 && unanswered === undefined) {
			rmSync(file, { force: true });
		} else writeWhole(file, `${JSON.stringify(held)}\n`, { mode: 0o600 });
	} catch {
		// A disk that takes no write: what it held lives with its process.
	}
}

/**
 * Write the rows that stand for `session`, for its owner alone to
 * read, or take its file away where none does and it keeps nothing
 * else. A file that can't be written costs the session nothing but
 * the row's return after a start: the row stands in its process all
 * the same.
 */
export function writeKeptRows(
	session: string,
	rows: readonly KeptRow[],
	dir = keptRowsDir(),
): void {
	writeHeld(dir, session, rows, readKeptUnanswered(session, dir));
}

/**
 * Write what a panel left unanswered began in `session`, or that
 * nothing stands of it, beside the rows its file holds, which are
 * left as they lie. A file that lies there unread is left whole,
 * as a start leaves it: written from a read that failed, it would
 * lose every row it holds. A file that can't be written costs the
 * session what it knew after a start, so its next call then asks;
 * one that can't be written as the person is seen keeps what it
 * held, and a later start refuses until they are seen again.
 */
export function writeKeptUnanswered(
	session: string,
	unanswered: KeptUnanswered | undefined,
	dir = keptRowsDir(),
): void {
	const lying = lyingIn(dir, session);
	if (lying === UNREAD) return;
	const rows = lying?.rows;
	writeHeld(dir, session, Array.isArray(rows) ? rows : [], unanswered);
}

/**
 * Say that `session` started at `now` and found its rows as they
 * are kept, so nothing was written: its file is dated from then, as
 * a write would date it, since a sweep takes a file by when it was
 * last written ({@link sweepKeptRows}) and a session that parks and
 * wakes for a month writes none. Nothing where it keeps no file.
 */
export function touchKeptRows(
	session: string,
	now: number,
	dir = keptRowsDir(),
): void {
	try {
		utimesSync(fileOf(dir, session), now / 1000, now / 1000);
	} catch {
		// No file, or one that takes no date: it is swept by its last write.
	}
}

/**
 * Give the session `to` the rows the session `from` kept, as a
 * session does whose log rolled onto a fresh one: it carries on
 * under another id, and the one it was is started no more. A row
 * `to` keeps of the same act stands over the one taken, and `from`'s
 * file goes, so they are taken once. What a panel left unanswered
 * began in `from` goes with them, where `to` keeps none of its own,
 * so a log that rolls keeps its mark.
 */
export function takeKeptRows(
	from: string,
	to: string,
	dir = keptRowsDir(),
): void {
	if (fileOf(dir, from) === fileOf(dir, to)) return;
	const taken = readKeptRows(from, dir);
	const unanswered = readKeptUnanswered(from, dir);
	if (taken.length === 0 && unanswered === undefined) return;
	const own = readKeptRows(to, dir);
	const held = new Set(own.map((row) => row.key));
	writeHeld(
		dir,
		to,
		[...taken.filter((row) => !held.has(row.key)), ...own],
		readKeptUnanswered(to, dir) ?? unanswered,
	);
	writeHeld(dir, from, [], undefined);
}

/** The sessions that keep a file of rows in `dir`, by the ids their files are named for. */
function sessionsKept(dir: string): string[] {
	try {
		return readdirSync(dir)
			.filter((name) => name.endsWith(".json"))
			.map((name) => name.slice(0, -".json".length));
	} catch {
		// No session kept a row on this machine.
		return [];
	}
}

/**
 * Take the rows of the acts `keys` name out of every session's file,
 * as what did such an act by another road than its session does:
 * the act is done, so no start of a session that held a row for it
 * raises one over it. It is for acts whose sessions have ended: a
 * session that runs holds its rows in its process and writes its
 * file anew from what it holds. A file its session wrote between
 * the reading and the writing here is left as that session wrote it.
 */
export function dropKeptRowsOf(
	keys: readonly string[],
	dir = keptRowsDir(),
): void {
	for (const session of sessionsKept(dir)) {
		const rows = readKeptRows(session, dir);
		const stand = rows.filter(({ key }) => !keys.includes(key));
		if (stand.length === rows.length) continue;
		const now = JSON.stringify(readKeptRows(session, dir));
		if (now === JSON.stringify(rows)) writeKeptRows(session, stand, dir);
	}
}

/**
 * How the row of the act `key` is kept by the sessions of this
 * machine, past the end of the one that held it: `left` where a
 * file says the person left it undone on its row, `stands` where one
 * holds it unanswered, and nothing where none holds it.
 */
export function keptRowOf(
	key: string,
	dir = keptRowsDir(),
): "left" | "stands" | undefined {
	let stands = false;
	for (const session of sessionsKept(dir)) {
		const row = readKeptRows(session, dir).find((one) => one.key === key);
		if (row?.left === true) return "left";
		stands ||= row !== undefined;
	}
	return stands ? "stands" : undefined;
}

/**
 * A row a session other than `but` keeps of one of the acts `keys`,
 * one the person left before one that waits on them, or nothing
 * where no other session keeps one. An act is held by the session
 * that raised its row, so what would do the act from another session
 * asks here first: their answer on that row is the word for it, and
 * a second row would ask them the same thing twice.
 */
export function keptElsewhere(
	keys: readonly string[],
	but: string | undefined,
	dir = keptRowsDir(),
): KeptRow | undefined {
	const own = but === undefined ? undefined : fileOf(dir, but);
	let waits: KeptRow | undefined;
	for (const session of sessionsKept(dir)) {
		if (fileOf(dir, session) === own) continue;
		for (const row of readKeptRows(session, dir)) {
			if (!keys.includes(row.key)) continue;
			if (row.left) return row;
			waits ??= row;
		}
	}
	return waits;
}

/**
 * Take away each file nothing wrote to in `forMs`, but the one of
 * the session `but` names, and what a writer that died left staged:
 * a session whose rows nothing wrote for that long, and which has
 * not started in it ({@link touchKeptRows}), is taken for one that
 * is gone, whose rows no start will raise. Once a day for the
 * machine, since each start of a session asks.
 */
export function sweepKeptRows(
	now: number,
	forMs: number,
	but: string,
	dir = keptRowsDir(),
): void {
	sweepUnwritten(dir, now, {
		every: SWEEP_EVERY_MS,
		staged: STAGED_FOR_MS,
		unwritten: forMs,
		but: fileOf(dir, but),
	});
}
