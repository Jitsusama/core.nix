/**
 * A pain gone sore: the same call refused or failed the same way, again
 * and again, on one machine. The session that meets it the time that
 * makes it sore is told, once, to put it to the network as a need.
 *
 * One refusal is a guard doing its work. {@link SORE_AFTER} of one
 * signature in {@link SORE_WINDOW_MS}, in whatever sessions, is the
 * machine's sessions paying for the same thing over and over: on one
 * cloud machine, 7 to 16 December 2026, a pull request's description
 * was refused for its shape 93 times in 15 sessions, and an edit was
 * held for another session's 188 times. Nobody was told of either.
 *
 * Every session on the machine counts into one file, so every session
 * would find the same soreness. The one that makes the pain's mark, a
 * file made only where none is there, is the one told. The mark then
 * keeps what became of the finding, which is what the machine's count
 * reads (`day.ts`):
 *
 * - told: which session was told, and when.
 * - put: that session put it to the network, to whom and when
 *   ({@link painPut}). Nothing more is said of the pain while the mark
 *   lasts.
 * - given back: its run ended with nothing put ({@link tellingBack}),
 *   so the next session to meet the pain is told in its place, until
 *   {@link TOLD_AT_MOST} have been: a pain no session will put is
 *   left, and counted as found and not put.
 *
 * A mark lasts {@link SAID_FOR_MS}. A pain still sore after that is
 * found afresh and said again, which is the check on whatever was done
 * about it: a mend that held leaves the signature under the bar.
 *
 * Nothing here throws, and nothing here is a model's judgement.
 */

import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { isRecord } from "../record.ts";
import { writeWholeOff } from "../write-whole.ts";
import { keepPain, type Pain, painsSince } from "./kept.ts";
import { type PainKind, SIGN } from "./met.ts";

/** How many times a signature is met in the window before it is sore. */
export const SORE_AFTER = 5;

/** How far back a soreness is looked for. */
export const SORE_WINDOW_MS = 24 * 60 * 60_000;

/** How long a mark keeps a pain from being said again. */
export const SAID_FOR_MS = 7 * 24 * 60 * 60_000;

/** How many sessions are told of one pain while its mark lasts. */
export const TOLD_AT_MOST = 3;

/**
 * How long a session told of a pain is left to put it before another
 * that meets it is told in its place: a session killed mid-run gives
 * nothing back.
 */
export const PUT_WITHIN_MS = 30 * 60_000;

/** How many of the window's lines a soreness carries, the newest. */
const LINES_SHOWN = 8;

/** A pain that is sore, as the session told of it hears it. */
export interface Sore {
	readonly sign: string;
	readonly kind: PainKind;
	readonly tool: string;
	readonly words: string;
	/** How many times it was met in the window. */
	readonly met: number;
	/** In how many sessions. */
	readonly sessions: number;
	/** When the first of those was met, as an ISO time. */
	readonly since: string;
	/** The newest of the window's lines, oldest first. */
	readonly lines: readonly Pain[];
}

/** One session told of a pain. */
export interface Telling {
	readonly at: string;
	readonly session: string;
	/** Its run ended with nothing put, so another may be told. */
	readonly back?: true;
}

/** What became of a pain found sore, as its mark keeps it. */
export interface Mark {
	readonly sign: string;
	readonly kind: PainKind;
	readonly tool: string;
	readonly words: string;
	/** When the first call of the window that made it sore was met. */
	readonly since: string;
	/** When it was found sore. */
	readonly soreAt: string;
	readonly met: number;
	readonly sessions: number;
	readonly told: readonly Telling[];
	/** The send that put it to the network. */
	readonly put?: {
		readonly at: string;
		readonly session: string;
		readonly to: readonly string[];
	};
}

/** The file in `folder` that keeps what became of the pain `sign`. */
export function soreMark(folder: string, sign: string): string {
	return join(folder, `${sign}.sore`);
}

/**
 * The soreness of `sign` among `rows` at `now`, or nothing where it
 * was met too seldom in the window to say.
 */
export function sorenessOf(
	rows: readonly Pain[],
	sign: string,
	now: number,
): Sore | undefined {
	const since = now - SORE_WINDOW_MS;
	const met = rows.filter(
		(row) => row.sign === sign && Date.parse(row.at) >= since,
	);
	const first = met[0];
	const last = met.at(-1);
	if (first === undefined || last === undefined) return undefined;
	if (met.length < SORE_AFTER) return undefined;
	return {
		sign,
		kind: last.kind,
		tool: last.tool,
		words: last.words,
		met: met.length,
		sessions: new Set(met.map((row) => row.session)).size,
		since: first.at,
		lines: met.slice(-LINES_SHOWN),
	};
}

/** A telling as a mark keeps it, or nothing where it isn't one. */
function tellingOf(value: unknown): Telling | undefined {
	if (!isRecord(value)) return undefined;
	const { at, session, back } = value;
	if (typeof at !== "string" || typeof session !== "string") return undefined;
	return { at, session, ...(back === true && { back }) };
}

/** The send a mark says put its pain, or nothing where it says none. */
function putOf(value: unknown): Mark["put"] {
	if (!isRecord(value)) return undefined;
	const { at, session, to } = value;
	if (typeof at !== "string" || typeof session !== "string") return undefined;
	const reached = Array.isArray(to)
		? to.filter((one): one is string => typeof one === "string")
		: [];
	return { at, session, to: reached };
}

/** The mark `text` holds, or nothing where it holds none. */
export function markOf(text: string): Mark | undefined {
	let read: unknown;
	try {
		read = JSON.parse(text);
	} catch {
		// Half a mark, or something else's: none.
		return undefined;
	}
	if (!isRecord(read)) return undefined;
	const { sign, kind, tool, words, since, soreAt, met, sessions, told } = read;
	if (typeof sign !== "string" || !SIGN.test(sign)) return undefined;
	if (kind !== "refused" && kind !== "failed") return undefined;
	if (typeof tool !== "string" || typeof words !== "string") return undefined;
	if (typeof since !== "string" || typeof soreAt !== "string") return undefined;
	if (Number.isNaN(Date.parse(soreAt))) return undefined;
	if (typeof met !== "number" || typeof sessions !== "number") return undefined;
	const put = putOf(read.put);
	return {
		sign,
		kind,
		tool,
		words,
		since,
		soreAt,
		met,
		sessions,
		told: Array.isArray(told)
			? told.flatMap((one) => tellingOf(one) ?? [])
			: [],
		...(put !== undefined && { put }),
	};
}

/** The mark kept in `folder` for `sign`, or nothing where none reads. */
export async function markKept(
	folder: string,
	sign: string,
): Promise<Mark | undefined> {
	if (!SIGN.test(sign)) return undefined;
	const text = await readFile(soreMark(folder, sign), "utf8").catch(() => "");
	return text === "" ? undefined : markOf(text);
}

/** Write `mark` over the one kept in `folder`. */
async function keepMark(folder: string, mark: Mark): Promise<void> {
	await writeWholeOff(
		soreMark(folder, mark.sign),
		`${JSON.stringify(mark)}\n`,
		{ mode: 0o600 },
	);
}

/**
 * Whether `mark` still keeps its pain quiet at `now`: it was put, as
 * many sessions were told as ever are, or the one last told still has
 * its time to put it. A mark past its life keeps nothing quiet.
 */
function quiet(mark: Mark, now: number): boolean {
	if (now - Date.parse(mark.soreAt) >= SAID_FOR_MS) return false;
	if (mark.put !== undefined) return true;
	if (mark.told.length >= TOLD_AT_MOST) return true;
	const last = mark.told.at(-1);
	if (last === undefined || last.back === true) return false;
	return now - Date.parse(last.at) < PUT_WITHIN_MS;
}

/**
 * Keep `row` in `folder`, and answer its pain's soreness where this
 * session is the one to be told of it: the signature is sore with this
 * call, and no mark keeps it quiet. A session that could put nothing
 * to the network (`canPut` false) is never the one: its line is kept,
 * and the pain is left for a session that can. Never throws, and
 * answers nothing where the row could not be kept.
 */
export async function countPain(
	folder: string,
	row: Pain,
	canPut: boolean,
): Promise<Sore | undefined> {
	try {
		if (!(await keepPain(folder, row))) return undefined;
		if (!canPut) return undefined;
		const now = Date.parse(row.at);
		const mark = await markKept(folder, row.sign);
		if (mark !== undefined && quiet(mark, now)) return undefined;
		const rows = await painsSince(folder, now - SORE_WINDOW_MS);
		const sore = sorenessOf(rows, row.sign, now);
		if (sore === undefined) return undefined;
		const telling: Telling = { at: row.at, session: row.session };
		const lives =
			mark !== undefined && now - Date.parse(mark.soreAt) < SAID_FOR_MS;
		if (mark !== undefined && lives) {
			// Told before, and given back or left too long: this one is next.
			await keepMark(folder, { ...mark, told: [...mark.told, telling] });
			return sore;
		}
		const found: Mark = {
			sign: sore.sign,
			kind: sore.kind,
			tool: sore.tool,
			words: sore.words,
			since: sore.since,
			soreAt: row.at,
			met: sore.met,
			sessions: sore.sessions,
			told: [telling],
		};
		if (mark !== undefined) {
			// Past its life: the pain is found afresh, over the old mark.
			await keepMark(folder, found);
			return sore;
		}
		// Made only where none is there, so one session of many is told.
		await writeFile(soreMark(folder, row.sign), `${JSON.stringify(found)}\n`, {
			flag: "wx",
			mode: 0o600,
		});
		return sore;
	} catch {
		// The mark is there, so another session was told, or the folder
		// stopped taking writes: either way this one is told nothing.
		return undefined;
	}
}

/**
 * Keep that `session` put the pain `sign` to the network at `at`, to
 * the peers `to`. Answers whether a mark now says so; a pain with no
 * mark was never found sore, so nothing is kept of a send that names
 * it. Never throws.
 */
export async function painPut(
	folder: string,
	sign: string,
	put: NonNullable<Mark["put"]>,
): Promise<boolean> {
	try {
		const mark = await markKept(folder, sign);
		if (mark === undefined) return false;
		// The first send stands: a second says nothing new of when it went.
		if (mark.put === undefined) await keepMark(folder, { ...mark, put });
		return true;
	} catch {
		// A folder that stopped taking writes: the put goes uncounted.
		return false;
	}
}

/**
 * Keep that `session`, told of the pain `sign`, ended its run with
 * nothing put, so the next session to meet the pain is told. Nothing
 * where the pain was put, or the session was not the one last told.
 * Never throws.
 */
export async function tellingBack(
	folder: string,
	sign: string,
	session: string,
): Promise<void> {
	try {
		const mark = await markKept(folder, sign);
		const last = mark?.told.at(-1);
		if (mark === undefined || last === undefined) return;
		if (mark.put !== undefined || last.session !== session) return;
		if (last.back === true) return;
		await keepMark(folder, {
			...mark,
			told: [...mark.told.slice(0, -1), { ...last, back: true }],
		});
	} catch {
		// A folder that stopped taking writes: the telling stays as it is,
		// and its time to be put runs out by itself.
	}
}
