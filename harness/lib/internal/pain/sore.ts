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
 * - its own: the told session said the pain was its own doing and no
 *   cell's to mend ({@link painOwn}), as where a clock of its own cut
 *   its calls short. Only the session holds enough to tell that, and
 *   only of calls that were all its own, so its word is kept where no
 *   other session met the pain, and nothing more is said of the pain
 *   while the mark lasts.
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
 * ({@link programPainFor}), since only a session can put a need. What
 * a program says is paced where a session's calls pace themselves:
 * {@link PROGRAM_LINES_AN_HOUR} lines an hour are kept of all the
 * machine's programs, and {@link PROGRAM_SORE_A_DAY} of their pains a
 * day are marked, so a program that loops costs the sessions neither
 * their own count nor more than that many needs.
 *
 * A mark is written whole, so none is ever half one; a file there that
 * reads as no mark is nobody's, and the next finding is written over
 * it.
 *
 * Nothing here throws, and nothing here is a model's judgement.
 */

import { readdir, readFile, rm } from "node:fs/promises";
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

/**
 * How many lines an hour the machine's programs are kept, all of them
 * together: a week of that is under the file's bound, so no program's
 * loop turns the sessions' own lines out of it.
 */
export const PROGRAM_LINES_AN_HOUR = 30;

/**
 * How many of the programs' pains are marked sore in a day, and so
 * how many needs a day the programs can have the sessions put.
 */
export const PROGRAM_SORE_A_DAY = 3;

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
	/** In how many sessions; none where a program said it. */
	readonly sessions: number;
	/** When the first of those was met, as an ISO time. */
	readonly since: string;
	/** The newest of the window's lines, oldest first. */
	readonly lines: readonly Pain[];
	/** A program said it, and no session met it. */
	readonly program?: true;
	/** Its program counted it to a bar of its own, so one line is sore. */
	readonly counted?: true;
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
	/** Its program counted it to a bar of its own before saying it. */
	readonly counted?: true;
	/** When a program last said it and it was sore still. */
	readonly stillAt?: string;
	/** The send that put it to the network. */
	readonly put?: {
		readonly at: string;
		readonly session: string;
		readonly to: readonly string[];
		/**
		 * The hypha that held the pain already, where the mesh answered
		 * the send by naming it and sent it to nobody.
		 */
		readonly held?: string;
		/** The cell on that hypha then; none where no live cell was. */
		readonly cell?: string;
	};
	/** The told session's word that it was its own doing, and why. */
	readonly own?: {
		readonly at: string;
		readonly session: string;
		readonly why: string;
	};
}

/** What became of a session's word that a pain was its own doing. */
export type Owned =
	/** This word was written into the mark. */
	| "kept"
	/** A word before it stands, and this one changes nothing. */
	| "said"
	/** No mark of the pain lives: it was never found sore, or long ago. */
	| "unmarked"
	/** A session put it to the network already. */
	| "put"
	/** A program said it, so no session's doing made it. */
	| "program"
	/** Other sessions met it too, and one can't speak for their calls. */
	| "shared"
	/** The session saying so is not the one last told of it. */
	| "untold"
	/** The mark was there and could not be written. */
	| "unkept";

/** The file in `folder` that keeps what became of the pain `sign`. */
export function soreMark(folder: string, sign: string): string {
	return join(folder, `${sign}.sore`);
}

/**
 * The soreness of `sign` among `rows` at `now`, or nothing where it
 * was met fewer than `after` times in the window.
 */
export function sorenessOf(
	rows: readonly Pain[],
	sign: string,
	now: number,
	after: number = SORE_AFTER,
): Sore | undefined {
	const since = now - SORE_WINDOW_MS;
	const met = rows.filter(
		(row) => row.sign === sign && Date.parse(row.at) >= since,
	);
	const first = met[0];
	const last = met.at(-1);
	if (first === undefined || last === undefined) return undefined;
	if (met.length < after) return undefined;
	return {
		sign,
		kind: last.kind,
		tool: last.tool,
		words: last.words,
		met: met.length,
		sessions: new Set(
			met.flatMap((row) => (row.session === PROGRAM ? [] : row.session)),
		).size,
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

/** Whether `value` reads as a hypha's tag. */
function tagged(value: unknown): value is string {
	return typeof value === "string" && /^[A-Z0-9]{6}$/u.test(value);
}

/** Whether `value` reads as a cell's address: a hypha's six or a session's eight. */
function addressed(value: unknown): value is string {
	return typeof value === "string" && /^[A-Za-z0-9]{6,8}$/u.test(value);
}

/**
 * The send a mark says put its pain, or nothing where it says none.
 * One that names a holding hypha by no tag is read as no put at all:
 * counted as put, it would give the day minutes that measure nothing.
 */
function putOf(value: unknown): Mark["put"] {
	if (!isRecord(value)) return undefined;
	const { at, session, to, held, cell } = value;
	if (typeof at !== "string" || typeof session !== "string") return undefined;
	if (held !== undefined && !tagged(held)) return undefined;
	const reached = Array.isArray(to)
		? to.filter((one): one is string => typeof one === "string")
		: [];
	return {
		at,
		session,
		to: reached,
		...(tagged(held) && { held, ...(addressed(cell) && { cell }) }),
	};
}

/** The word a mark says called its pain a session's own, or nothing. */
function ownOf(value: unknown): Mark["own"] {
	if (!isRecord(value)) return undefined;
	const { at, session, why } = value;
	if (typeof at !== "string" || typeof session !== "string") return undefined;
	return typeof why === "string" ? { at, session, why } : undefined;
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
	const own = ownOf(read.own);
	const program = read.program === true;
	const counted = read.counted === true;
	const stillAt = typeof read.stillAt === "string" ? read.stillAt : undefined;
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
		...(counted && { counted }),
		...(stillAt !== undefined && { stillAt }),
		...(put !== undefined && { put }),
		...(own !== undefined && { own }),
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
 * it was put or said a session's own doing, as many sessions were told
 * as ever are, this session was told already, or the one last told
 * still has its time to put it. A mark past its life keeps nothing
 * from anyone.
 */
function quiet(mark: Mark, session: string, now: number): boolean {
	if (!lives(mark, now)) return false;
	if (mark.put !== undefined || mark.own !== undefined) return true;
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

/** What became of a line a program said of itself. */
export interface ProgramSaid {
	/** Whether the line is in the file. */
	readonly kept: boolean;
	/** It was not kept because the programs' hour was already full. */
	readonly paced?: true;
	/** Its pain went sore with this line, and is marked for a session. */
	readonly sore?: Sore;
	/** Its pain is sore and not marked: the programs' day was full. */
	readonly unmarked?: true;
}

/** How many program pains' marks in `folder` were made in the day to `now`. */
async function programsSoreToday(folder: string, now: number): Promise<number> {
	return (await marksKept(folder)).filter(
		(mark) =>
			mark.program === true && now - Date.parse(mark.soreAt) < SORE_WINDOW_MS,
	).length;
}

/**
 * Keep `row`, a program's own pain, in `folder`, and answer what
 * became of it. Where this line is the one that makes its pain sore
 * with no mark of it living, the mark is made with no session told,
 * for the next session on the machine to be told of
 * ({@link programPainFor}); where the pain's mark lives and nothing
 * has put it, the mark is told the pain is sore still. A line past
 * the programs' hour is not kept, and a pain past their day is not
 * marked. A row that is not a program's is not kept. Never throws.
 *
 * A program that says its line only once it has counted the pain to
 * a bar of its own, as the node does a kind of refusal, passes
 * `counted`: its one line is sore, since five such lines would be
 * five days of it. The hour and the day bind it as they do the rest,
 * and a line they turn away is not said again by anything here: its
 * program says it once a day.
 */
export async function countProgramPain(
	folder: string,
	row: Pain,
	counted = false,
): Promise<ProgramSaid> {
	let kept = false;
	try {
		if (row.session !== PROGRAM) return { kept };
		const now = Date.parse(row.at);
		const rows = await painsSince(folder, now - SORE_WINDOW_MS);
		const hourAgo = now - SORE_WINDOW_MS / 24;
		const inHour = rows.filter(
			(one) => one.session === PROGRAM && Date.parse(one.at) > hourAgo,
		);
		if (inHour.length >= PROGRAM_LINES_AN_HOUR) return { kept, paced: true };
		kept = await keepPain(folder, row);
		if (!kept) return { kept };
		const found = sorenessOf(
			[...rows, row],
			row.sign,
			now,
			counted ? 1 : SORE_AFTER,
		);
		if (found === undefined) return { kept };
		const sore = { ...found, ...(counted && { counted: true as const }) };
		return await alone(folder, row.sign, async () => {
			// Read alone: the program may be saying it twice at once.
			const mark = await markKept(folder, row.sign);
			if (mark !== undefined && lives(mark, now)) {
				if (mark.put === undefined) {
					await keepMark(folder, {
						...mark,
						met: sore.met,
						stillAt: row.at,
						// A program that came to count for itself: said so from now.
						...(counted && { counted: true as const }),
					});
				}
				return { kept };
			}
			if ((await programsSoreToday(folder, now)) >= PROGRAM_SORE_A_DAY) {
				return { kept, unmarked: true as const };
			}
			await keepMark(folder, {
				...foundAfresh(sore, row.at),
				program: true,
				...(counted && { counted: true as const }),
			});
			return {
				kept,
				sore: { ...sore, program: true as const, fresh: true as const },
			};
		});
	} catch {
		// The mark was held too long by another, or the folder stopped
		// taking writes: where the line was kept, the next finds it sore.
		return { kept };
	}
}

/**
 * Take away those of `marks`, read from `folder`, that nothing reads
 * any more: one found sore two of a mark's lives before `now` is past
 * its own life and past the days a count of the week reads back. So
 * the marks a look reads stay those of a fortnight. Never throws.
 */
async function forgetMarks(
	folder: string,
	marks: readonly Mark[],
	now: number,
): Promise<void> {
	try {
		for (const seen of marks) {
			const old = (mark: Mark | undefined) =>
				mark !== undefined && now - Date.parse(mark.soreAt) >= 2 * SAID_FOR_MS;
			if (!old(seen)) continue;
			await alone(folder, seen.sign, async () => {
				// Read again, alone: the pain may have been found afresh since.
				if (old(await markKept(folder, seen.sign))) {
					await rm(soreMark(folder, seen.sign), { force: true });
				}
			});
		}
	} catch {
		// A mark that can't be taken away is read again, and counts for
		// nothing: it is past its life.
	}
}

/**
 * A program's pain for `session` to be told of at `now`, where one
 * stands: said by a program and sore when it last said it, within the
 * day, and kept quiet for this session by nothing. The session is
 * written into its mark as the one told, so of sessions that look in
 * the same moment one is. A look lists the folder and reads each
 * mark, a small file each; the pains file is read only for the
 * session that is told, for the lines its telling shows. Never throws,
 * and answers nothing where none stands.
 */
export async function programPainFor(
	folder: string,
	session: string,
	now: number,
): Promise<Sore | undefined> {
	try {
		// A pain its program has not said sore for a day is told to nobody.
		const waits = (mark: Mark | undefined): mark is Mark =>
			mark?.program === true &&
			lives(mark, now) &&
			!quiet(mark, session, now) &&
			now - Date.parse(mark.stillAt ?? mark.soreAt) < SORE_WINDOW_MS;
		const marks = await marksKept(folder);
		await forgetMarks(folder, marks, now);
		for (const seen of marks.filter(waits)) {
			const telling: Telling = { at: new Date(now).toISOString(), session };
			const told = await alone(folder, seen.sign, async () => {
				// Read again, alone: another session may have been told since.
				const mark = await markKept(folder, seen.sign);
				if (!waits(mark)) return undefined;
				await keepMark(folder, { ...mark, told: [...mark.told, telling] });
				return mark;
			});
			if (told === undefined) continue;
			const rows = await painsSince(folder, now - SORE_WINDOW_MS);
			return {
				sign: told.sign,
				kind: told.kind,
				tool: told.tool,
				words: told.words,
				met: told.met,
				sessions: 0,
				since: told.since,
				lines: rows.filter((row) => row.sign === told.sign).slice(-LINES_SHOWN),
				program: true,
				...(told.counted === true && { counted: true as const }),
			};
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
 * it. Nor is a send of a session the mark never told: cells name a
 * pain to each other in talk of it, and the first pain to go sore on
 * a machine read as put for that, when the session told had rightly
 * put nothing. Never throws.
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
			if (!mark.told.some((one) => one.session === put.session)) return false;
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
 * Keep the word of `own.session` that the pain `sign` was its own
 * doing, said at `own.at` with why, and answer what became of the
 * word. It is kept only from the session last told of the pain, and
 * only where every line of the pain in the day is that session's: one
 * session can speak for no other's calls, and a program's pain was no
 * session's doing. The first such word stands, and none is kept of a
 * pain put already or one with no living mark. Never throws.
 */
export async function painOwn(
	folder: string,
	sign: string,
	own: NonNullable<Mark["own"]>,
): Promise<Owned> {
	const now = Date.parse(own.at);
	/** Why `mark` takes no such word, or nothing where it takes it. */
	const refused = (mark: Mark | undefined): Owned | undefined => {
		if (mark === undefined || !lives(mark, now)) return "unmarked";
		if (mark.put !== undefined) return "put";
		if (mark.own !== undefined) return "said";
		if (mark.program === true) return "program";
		return mark.told.at(-1)?.session === own.session ? undefined : "untold";
	};
	try {
		const seen = refused(await markKept(folder, sign));
		if (seen !== undefined) return seen;
		const rows = await painsSince(folder, now - SORE_WINDOW_MS);
		if (rows.some((row) => row.sign === sign && row.session !== own.session)) {
			return "shared";
		}
		return await alone(folder, sign, async () => {
			// Read again, alone: a put or another's telling may have landed.
			const mark = await markKept(folder, sign);
			const settled = refused(mark);
			if (mark === undefined || settled !== undefined) {
				return settled ?? "unmarked";
			}
			await keepMark(folder, { ...mark, own });
			return "kept";
		});
	} catch {
		// The mark was held too long by another, or the folder stopped
		// taking writes: the word is not kept, and the pain is told on.
		return "unkept";
	}
}

/**
 * Keep that `session`, told of the pain `sign`, ended its run with
 * nothing put, so the next session to meet the pain is told. Where
 * the telling never reached the session (`unread`), it is taken out
 * of the mark as if never made: it uses none of the pain's tellings,
 * and the same session may be told at its next meeting. Nothing where
 * the pain was put or said the session's own doing, or the session
 * was not the one last told. Answers
 * whether the telling was given back or unmade. Never throws.
 */
export async function tellingBack(
	folder: string,
	sign: string,
	session: string,
	unread?: "unread",
): Promise<boolean> {
	try {
		if ((await markKept(folder, sign)) === undefined) return false;
		return await alone(folder, sign, async () => {
			const mark = await markKept(folder, sign);
			const last = mark?.told.at(-1);
			if (mark === undefined || last === undefined) return false;
			if (mark.put !== undefined || last.session !== session) return false;
			if (mark.own !== undefined || last.back === true) return false;
			const before = mark.told.slice(0, -1);
			const given: Telling = { ...last, back: true };
			const told = unread ? before : [...before, given];
			await keepMark(folder, { ...mark, told });
			return true;
		});
	} catch {
		// A folder that stopped taking writes: the telling stays as it is,
		// and its time to be put runs out by itself.
		return false;
	}
}
