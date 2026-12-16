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
 * would find the same soreness. The one that writes its telling into
 * the pain's mark is the one told, and a mark is read and written by
 * one session at a time (a lock file beside it, `file-lock.ts`), so of
 * sessions that meet the pain in the same moment one is told, and no
 * telling or put is written over. The mark then keeps what became of
 * the finding, which is what the machine's count reads (`day.ts`):
 *
 * - told: which session was told, and when. A session is told of a
 *   pain once while its mark lasts, however often it meets it.
 * - put: a session put it to the network, to whom and when
 *   ({@link painPut}). Nothing more is said of the pain while the mark
 *   lasts.
 * - given back: the told session's run ended with nothing put
 *   ({@link tellingBack}), so the next other session to meet the pain
 *   is told in its place, until {@link TOLD_AT_MOST} have been: a pain
 *   no session will put is left, and counted as found and not put.
 *
 * A mark lasts {@link SAID_FOR_MS}. A pain still sore after that is
 * found afresh and said again, which is the check on whatever was done
 * about it: a mend that held leaves the signature under the bar.
 *
 * A program's pain has no session in it: a unit that failed, an
 * update's try that did not take, a gate red for a reason not its
 * change's. The program says each as it happens ({@link
 * countProgramPain}, by `scripts/own-pain.ts met`), and one gone sore
 * is kept as a mark that names no session told. The next session on
 * the machine to end a call is then told of it in the first's place
 * ({@link programPainFor}), since only a session can put a need.
 *
 * A mark is written whole, so none is ever half one; a file there that
 * reads as no mark is nobody's, and the next finding is written over
 * it.
 *
 * Nothing here throws, and nothing here is a model's judgement.
 */

import { readdir, readFile } from "node:fs/promises";
import { join } from "node:path";
import { withFileLock } from "../../core/internal/file-lock.ts";
import { isRecord } from "../record.ts";
import { writeWholeOff } from "../write-whole.ts";
import { keepPain, type Pain, PROGRAM, painsSince } from "./kept.ts";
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
	/** A program said it, and no session met it. */
	readonly program?: true;
	/** It was found sore just now, with no mark of it living. */
	readonly fresh?: true;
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
	/** A program said it, so a session that never met it is told. */
	readonly program?: true;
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
	const program = read.program === true;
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
		...(program && { program }),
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

/** Every mark kept in `folder` that reads as one, by its signature. */
export async function marksKept(folder: string): Promise<Mark[]> {
	const names = await readdir(folder).catch(() => [] as string[]);
	const marks: Mark[] = [];
	for (const name of names.sort()) {
		if (!name.endsWith(".sore")) continue;
		const mark = await markKept(folder, name.slice(0, -".sore".length));
		if (mark !== undefined) marks.push(mark);
	}
	return marks;
}

/** The mark of a pain found sore at `soreAt`, with nothing yet become of it. */
function foundAfresh(sore: Sore, soreAt: string): Mark {
	return {
		sign: sore.sign,
		kind: sore.kind,
		tool: sore.tool,
		words: sore.words,
		since: sore.since,
		soreAt,
		met: sore.met,
		sessions: sore.sessions,
		told: [],
	};
}

/** Write `mark` over the one kept in `folder`. */
async function keepMark(folder: string, mark: Mark): Promise<void> {
	await writeWholeOff(
		soreMark(folder, mark.sign),
		`${JSON.stringify(mark)}\n`,
		{ mode: 0o600 },
	);
}

/** Whether `mark` is still within its life at `now`. */
function lives(mark: Mark, now: number): boolean {
	return now - Date.parse(mark.soreAt) < SAID_FOR_MS;
}

/**
 * Whether `mark` keeps its pain from being told to `session` at `now`:
 * it was put, as many sessions were told as ever are, this session was
 * told already, or the one last told still has its time to put it. A
 * mark past its life keeps nothing from anyone.
 */
function quiet(mark: Mark, session: string, now: number): boolean {
	if (!lives(mark, now)) return false;
	if (mark.put !== undefined) return true;
	if (mark.told.length >= TOLD_AT_MOST) return true;
	if (mark.told.some((telling) => telling.session === session)) return true;
	const last = mark.told.at(-1);
	if (last === undefined || last.back === true) return false;
	return now - Date.parse(last.at) < PUT_WITHIN_MS;
}

/**
 * Run `change` on the mark of `sign` with no other session reading or
 * writing it meanwhile. Rejects where the lock can't be had.
 */
function alone<T>(
	folder: string,
	sign: string,
	change: () => Promise<T>,
): Promise<T> {
	return withFileLock(soreMark(folder, sign), change);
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
		// Read once with no lock: most calls stop here, at a quiet mark.
		const seen = await markKept(folder, row.sign);
		if (seen !== undefined && quiet(seen, row.session, now)) return undefined;
		const rows = await painsSince(folder, now - SORE_WINDOW_MS);
		const sore = sorenessOf(rows, row.sign, now);
		if (sore === undefined) return undefined;
		const telling: Telling = { at: row.at, session: row.session };
		return await alone(folder, row.sign, async () => {
			// Read again, alone: another session may have been told since.
			const mark = await markKept(folder, row.sign);
			if (mark !== undefined && quiet(mark, row.session, now)) {
				return undefined;
			}
			if (mark !== undefined && lives(mark, now)) {
				// Told before, and given back or left too long: this one is next.
				await keepMark(folder, { ...mark, told: [...mark.told, telling] });
				return sore;
			}
			// No mark, one that reads as none or one past its life: the pain
			// is found afresh.
			await keepMark(folder, { ...foundAfresh(sore, row.at), told: [telling] });
			return { ...sore, fresh: true as const };
		});
	} catch {
		// The mark was held too long by another, or the folder stopped
		// taking writes: either way this session is told nothing.
		return undefined;
	}
}

/**
 * Keep `row`, a program's own pain, in `folder`, and answer its
 * soreness where this line is the one that makes it sore with no mark
 * of it living: the mark is then made with no session told, for the
 * next session on the machine to be told of ({@link programPainFor}).
 * A row kept under any session but {@link PROGRAM} is refused. Never
 * throws, and answers nothing where the row could not be kept.
 */
export async function countProgramPain(
	folder: string,
	row: Pain,
): Promise<Sore | undefined> {
	try {
		if (row.session !== PROGRAM) return undefined;
		if (!(await keepPain(folder, row))) return undefined;
		const now = Date.parse(row.at);
		const seen = await markKept(folder, row.sign);
		if (seen !== undefined && lives(seen, now)) return undefined;
		const rows = await painsSince(folder, now - SORE_WINDOW_MS);
		const sore = sorenessOf(rows, row.sign, now);
		if (sore === undefined) return undefined;
		return await alone(folder, row.sign, async () => {
			// Read again, alone: the program may be saying it twice at once.
			const mark = await markKept(folder, row.sign);
			if (mark !== undefined && lives(mark, now)) return undefined;
			await keepMark(folder, { ...foundAfresh(sore, row.at), program: true });
			return { ...sore, program: true as const, fresh: true as const };
		});
	} catch {
		// The mark was held too long by another, or the folder stopped
		// taking writes: the line is kept and the next one finds it sore.
		return undefined;
	}
}

/**
 * A program's pain for `session` to be told of at `now`, where one
 * stands: still sore in the window, said by a program, and kept quiet
 * for this session by nothing. The session is written into its mark as
 * the one told, so of sessions that look in the same moment one is.
 * Never throws, and answers nothing where none stands.
 */
export async function programPainFor(
	folder: string,
	session: string,
	now: number,
): Promise<Sore | undefined> {
	try {
		const waits = (mark: Mark | undefined): mark is Mark =>
			mark?.program === true && lives(mark, now) && !quiet(mark, session, now);
		for (const seen of (await marksKept(folder)).filter(waits)) {
			const rows = await painsSince(folder, now - SORE_WINDOW_MS);
			// A pain that fell under the bar since is told to nobody.
			const sore = sorenessOf(rows, seen.sign, now);
			if (sore === undefined) continue;
			const telling: Telling = { at: new Date(now).toISOString(), session };
			const told = await alone(folder, seen.sign, async () => {
				// Read again, alone: another session may have been told since.
				const mark = await markKept(folder, seen.sign);
				if (!waits(mark)) return false;
				await keepMark(folder, { ...mark, told: [...mark.told, telling] });
				return true;
			});
			if (told) return { ...sore, program: true };
		}
		return undefined;
	} catch {
		// A mark held too long by another, or a folder that stopped taking
		// writes: this session is told nothing, and the next one looks.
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
		if ((await markKept(folder, sign)) === undefined) return false;
		return await alone(folder, sign, async () => {
			const mark = await markKept(folder, sign);
			if (mark === undefined) return false;
			// The first send stands: a second says nothing new of when it went.
			if (mark.put === undefined) await keepMark(folder, { ...mark, put });
			return true;
		});
	} catch {
		// A folder that stopped taking writes: the put goes uncounted.
		return false;
	}
}

/**
 * Keep that `session`, told of the pain `sign`, ended its run with
 * nothing put, so the next session to meet the pain is told. Where
 * the telling never reached the session (`unread`), it is taken out
 * of the mark as if never made: it uses none of the pain's tellings,
 * and the same session may be told at its next meeting. Nothing where
 * the pain was put, or the session was not the one last told. Never
 * throws.
 */
export async function tellingBack(
	folder: string,
	sign: string,
	session: string,
	unread?: "unread",
): Promise<void> {
	try {
		if ((await markKept(folder, sign)) === undefined) return;
		await alone(folder, sign, async () => {
			const mark = await markKept(folder, sign);
			const last = mark?.told.at(-1);
			if (mark === undefined || last === undefined) return;
			if (mark.put !== undefined || last.session !== session) return;
			if (last.back === true) return;
			const before = mark.told.slice(0, -1);
			const given: Telling = { ...last, back: true };
			const told = unread ? before : [...before, given];
			await keepMark(folder, { ...mark, told });
		});
	} catch {
		// A folder that stopped taking writes: the telling stays as it is,
		// and its time to be put runs out by itself.
	}
}
