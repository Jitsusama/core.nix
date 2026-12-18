/**
 * A session's log laid for a carry as two files: the rolled log, which
 * holds what the session needs to go on, and its parent, the whole log
 * up to the roll, which follows it.
 *
 * An arrival waits for the log its done file names, and a log is as
 * long as its session is old: on 17 December a session left a machine
 * whose node paces what it sends, and its 10.7 MB log held its start
 * 43 seconds where it went. What a session needs to go on is far
 * less: all from its last compaction's first kept entry on, and each
 * extension's state before that, which is what a rollover's fresh log
 * holds (../session/rollover.ts). Fourteen logs of 7 to 110 MB rolled
 * to 0.2 to 0.65 MB gzipped. So a log that has compacted leaves
 * rolled, under its own name and header, since the session is the
 * same one, and the arrival starts on that. The whole log lies beside
 * it as its parent and crosses after, waited for by nothing
 * (crossing.ts), and is laid where `session_recall` reads it
 * (parent-laid.ts).
 *
 * The parent is always the session's whole log up to the roll, in one
 * file. A log an earlier carry rolled leaves with a parent made of
 * the parent that came with it and each line the log took since that
 * roll, from its record on: the record's own parent is the last entry
 * the parent holds, and every line after it was written here, so the
 * two joined are the log the session would have written had it never
 * been rolled.
 *
 * A log an earlier carry rolled never leaves without that parent,
 * whoever carries it: this machine holds the only copy laid where
 * the session reads it. So it is told by the log itself, whose
 * record of that roll names the place beside it, and not by the
 * session's branch, which a session that stepped back to before the
 * record no longer holds. Where no roll is given for it, as for a
 * session no pi runs, or the log is short, it goes as it is with the
 * parent that came beside it, as that lies here: its record still
 * names it. Where that parent hasn't been laid here yet, or the
 * machine it would go to says it lays none, it stays: sent on
 * without it, the whole log would be on no machine the session
 * could read it on.
 *
 * A log that goes whole to a machine that lays a parent goes gzipped
 * past {@link WHOLE_GZIPPED_PAST}, far under the size any log is
 * gzipped past (log-copy.ts): such a machine's harness unzips one,
 * and a log gzips about four to one.
 *
 * The parent is read once, as it is gzipped and summed, at the
 * fastest setting, and that is on the way of the session's leaving:
 * its done file says the bytes and the sum of the file as it lies
 * beside it, which is what the machine it lands on can hold it to,
 * so the done file waits for the gzip. In one stream that is one
 * thread's time for every byte, and on 18 December a log of 148 MB
 * held a handover 7.4 seconds. So it is gzipped a stretch at a time,
 * each a gzip of its own and a few under way at once
 * ({@link ZIPPED_ABREAST}): gzips one after another unzip as one,
 * and a log of 154 MB that took 2.5 seconds in one stream took 0.6
 * so, to the same 60 MB. It still takes longer the longer the log
 * is. What the gzip saves is the time the machine left must keep
 * the log for, since a share carries a large file slowly. Every
 * parent goes gzipped, the longest too: one past what the share
 * takes as it stands may be within it gzipped, and stays only where
 * it isn't.
 *
 * The parent's name is the log's with more after it, so it sorts
 * behind the log's: mycelium's share asks a handover's files by name
 * and gives the pieces of the first that comes the turns that are
 * free, so the rolled log crosses ahead of the parent beside it.
 *
 * It imports the rollover's types alone: `pi-carry` reads this file,
 * and may load none of pi's packages.
 */

import { createHash } from "node:crypto";
import {
	closeSync,
	createWriteStream,
	existsSync,
	openSync,
	readSync,
	rmSync,
	statSync,
	writeFileSync,
} from "node:fs";
import { basename, join } from "node:path";
import { pipeline } from "node:stream/promises";
import { promisify } from "node:util";
import { constants, gzip, gzipSync } from "node:zlib";
import { isRecord } from "../record.ts";
import type { Rolled } from "../session/rollover.ts";
import type { Handover } from "./handover.ts";
import { copyBeside, SHARE_TAKES, sized, ZIPPED } from "./log-copy.ts";

/**
 * What a parent's name ends with after its log's: in a handover,
 * before the gzip's ending where it has one, and in pi's store, where
 * pi lists a file so named as no session's.
 */
export const PARENT = ".parent";

/**
 * The size a log is rolled past: a shorter one crosses in the time a
 * rolled one would, and stays in one file.
 */
export const ROLLED_PAST = 1024 * 1024;

/**
 * The size a log that goes whole is gzipped past, to a machine whose
 * harness is known to unzip one: what crosses in about a second
 * where the link is paced.
 */
export const WHOLE_GZIPPED_PAST = 256 * 1024;

/** The custom type of the record a roll writes in its fresh log (../session/rollover.ts). */
export const ROLL_RECORD = "session-rollover";

/** How far into a log its header is looked for. */
const HEADER_BYTES = 64 * 1024;

/** How much of a log is read at a time as its lines are looked through. */
const LOOKED_AT_ONCE = 1024 * 1024;

const NEWLINE = 0x0a;

/**
 * How much of a parent is gzipped at a time, each such stretch a
 * gzip of its own: short enough that a few of them and their gzips
 * are little to hold, and long enough that a gzip's own start and
 * end are nothing beside it.
 */
const ZIPPED_AT_ONCE = 4 * 1024 * 1024;

/**
 * How many stretches of a parent are gzipped at a time: Node gzips
 * each on one of the threads it keeps for such work, four of them
 * unless its process is told otherwise.
 */
const ZIPPED_ABREAST = 4;

/** One buffer gzipped, off the thread that asks. */
const zipped = promisify(gzip);

/** A parent as a done file names it. */
export interface ParentSaid {
	/** Its name beside the done file. */
	readonly file: string;
	/** How many bytes that file holds. */
	readonly bytes: number;
	/** Their SHA-256, in lower-case hex. */
	readonly sha256: string;
}

/** What a log that leaves with a parent is staged as. */
export interface RolledBeside {
	/** The rolled log, as it is or gzipped: the done file's `sessionFile`. */
	readonly sessionFile: string;
	/** The whole log up to the roll: the done file's `sessionParent`. */
	readonly sessionParent: ParentSaid;
}

/** How a session's log is rolled, as the session itself knows. */
export interface Rolls {
	/** The size its log is rolled past; {@link ROLLED_PAST} unless a test names less. */
	readonly past?: number;
	/**
	 * The fresh log a rollover would write of the session's branch, its
	 * record naming `parent`; nothing where the branch holds no
	 * compaction to start one from.
	 */
	roll(parent: string): Rolled | undefined;
}

/** The sizes a roll is held to; each its constant unless a test names one. */
export interface RollBounds {
	readonly rolledPast?: number;
	/** The largest file the share takes. */
	readonly largest?: number;
	/** How much of a parent is gzipped at a time. */
	readonly zippedAtOnce?: number;
	/**
	 * The machine the log goes to, where its own word says its arrival
	 * lays no parent: a log that has one stays.
	 */
	readonly laysNone?: string;
}

/**
 * Stages the log at `file` in `stage` with a parent beside it,
 * answering what each is named; nothing, with nothing staged, where
 * it goes whole: no carry rolled it before and it is no longer than
 * a log is rolled past, or `rolls` is none or rolls none of it.
 *
 * A log past that size that `rolls` rolls is staged rolled and
 * gzipped, its parent the whole log: itself, or, where an earlier
 * carry rolled it, the parent that came then and its lines since. A
 * log an earlier carry rolled that isn't rolled now is staged as it
 * is, with the parent that came beside it. Thrown, with nothing left
 * staged, where an earlier carry's parent isn't laid here, where
 * `bounds` names a machine that lays none, and where the parent is
 * past what the share takes.
 */
export async function rolledBeside(
	file: string,
	stage: string,
	rolls: Rolls | undefined,
	bounds: RollBounds = {},
): Promise<RolledBeside | undefined> {
	const name = basename(file);
	const long = statSync(file).size > (bounds.rolledPast ?? ROLLED_PAST);
	const came = cameWith(file);
	if (came === undefined && (rolls === undefined || !long)) return undefined;
	if (came !== undefined) staysWithout(came.parent, bounds.laysNone);
	const rolled = long ? rolls?.roll(file) : undefined;
	if (rolled === undefined && came === undefined) return undefined;
	const before = came === undefined ? [] : [{ file: came.parent, from: 0 }];
	const since = { file, from: came?.since ?? 0 };
	const whole: Whole = {
		parts: rolled === undefined ? before : [...before, since],
	};
	const staged = [
		name,
		`${name}${ZIPPED}`,
		`${name}${PARENT}`,
		`${name}${PARENT}${ZIPPED}`,
	];
	try {
		const sessionParent = await parentStaged(whole, name, stage, bounds);
		if (rolled === undefined) {
			const sessionFile = await wholeBeside(file, stage, bounds.largest, true);
			return { sessionFile, sessionParent };
		}
		const sessionFile = `${name}${ZIPPED}`;
		const lines = [headerOf(file), ...rolled.entries.map(lineOf)];
		writeFileSync(join(stage, sessionFile), gzipSync(`${lines.join("\n")}\n`), {
			flag: "wx",
		});
		return { sessionFile, sessionParent };
	} catch (error) {
		for (const one of staged) rmSync(join(stage, one), { force: true });
		throw error;
	}
}

/**
 * Throws where a log an earlier carry rolled can't leave with the
 * parent that came with it: `parent`, where it is laid beside the
 * log, isn't there yet, or the machine it would go to, `laysNone`,
 * says its arrival lays no parent.
 */
function staysWithout(parent: string, laysNone: string | undefined): void {
	if (!existsSync(parent)) {
		throw new Error(
			`its whole log, which follows it from the machine it left, hasn't been laid here yet as ${basename(parent)}, so it stays here until that is, or that log would be whole on no machine`,
		);
	}
	if (laysNone !== undefined) {
		throw new Error(
			`its whole log lies here as ${basename(parent)}, and ${laysNone} says nothing of laying one where a session lands, so it stays here until that machine's harness does, or the session would land where it can't read its own log`,
		);
	}
}

/**
 * Stages the log at `file` in `stage` whole, answering its name
 * there: gzipped past {@link WHOLE_GZIPPED_PAST} where the machine
 * it goes to `unzips` one for sure, and otherwise past the size any
 * log is (log-copy.ts's `copyBeside`).
 */
function wholeBeside(
	file: string,
	stage: string,
	largest = SHARE_TAKES,
	unzips = false,
): Promise<string> {
	return unzips
		? copyBeside(file, stage, largest, Math.min(largest, WHOLE_GZIPPED_PAST))
		: copyBeside(file, stage, largest);
}

/** A session's log as a carry stages it: whole, or rolled with its parent. */
export interface LogBeside {
	readonly sessionFile: string;
	readonly sessionParent?: ParentSaid;
}

/** What a carry knows of the machine its session's log goes to. */
export interface LogGoes {
	/**
	 * How the log is rolled, given only where that machine says its
	 * arrival lays a parent.
	 */
	readonly rolls?: Rolls | undefined;
	/** That machine, where its own word says its arrival lays none. */
	readonly laysNone?: string | undefined;
}

/**
 * Stages the log at `file` in `stage` for a carry: with a parent
 * beside it where it leaves with one ({@link rolledBeside}), and
 * otherwise whole, each held to `largest`, the largest file the
 * share takes.
 */
export async function logBeside(
	file: string,
	stage: string,
	largest: number,
	goes: LogGoes = {},
): Promise<LogBeside> {
	const { rolls, laysNone } = goes;
	const rolled = await rolledBeside(file, stage, rolls, {
		largest,
		...(rolls?.past === undefined ? {} : { rolledPast: rolls.past }),
		...(laysNone === undefined ? {} : { laysNone }),
	});
	if (rolled !== undefined) return rolled;
	const unzips = rolls !== undefined;
	return { sessionFile: await wholeBeside(file, stage, largest, unzips) };
}

/** The files `log` is staged as: its session's file, and its parent where it has one. */
export function filesOfLog(log: LogBeside | undefined): string[] {
	if (log === undefined) return [];
	const parent = log.sessionParent?.file;
	return [log.sessionFile, ...(parent === undefined ? [] : [parent])];
}

/**
 * Each other name a carry of the same session may have left `log`'s
 * files under in a handover: its log whole or gzipped, and its
 * parent as it is or gzipped. A carry that places `log` takes those
 * out, so no done file is left beside a form it doesn't name.
 */
export function otherFormsOf(log: LogBeside): string[] {
	const name = log.sessionFile.endsWith(ZIPPED)
		? log.sessionFile.slice(0, -ZIPPED.length)
		: log.sessionFile;
	const forms = [
		name,
		`${name}${ZIPPED}`,
		`${name}${PARENT}`,
		`${name}${PARENT}${ZIPPED}`,
	];
	const placed = filesOfLog(log);
	return forms.filter((form) => !placed.includes(form));
}

/** One entry as a line of a log. */
const lineOf = (entry: unknown): string => JSON.stringify(entry);

/** A whole log, as the files it is read from in turn, each from a byte on. */
interface Whole {
	readonly parts: readonly { readonly file: string; readonly from: number }[];
}

/** How many bytes `whole` holds. */
function bytesOf(whole: Whole): number {
	return whole.parts.reduce(
		(sum, part) => sum + Math.max(0, statSync(part.file).size - part.from),
		0,
	);
}

/**
 * Stages `whole` in `stage` as the parent of the log named `name`,
 * gzipped a stretch at a time, and summed as it is written. Thrown
 * where gzipped it is past what the share takes.
 */
async function parentStaged(
	whole: Whole,
	name: string,
	stage: string,
	bounds: RollBounds,
): Promise<ParentSaid> {
	const largest = bounds.largest ?? SHARE_TAKES;
	const bytes = bytesOf(whole);
	const file = `${name}${PARENT}${ZIPPED}`;
	const sum = createHash("sha256");
	let written = 0;
	const summed = async function* (source: AsyncIterable<Buffer>) {
		for await (const chunk of source) {
			sum.update(chunk);
			written += chunk.length;
			yield chunk;
		}
	};
	await pipeline(
		() => zippedOf(whole, bounds.zippedAtOnce ?? ZIPPED_AT_ONCE),
		summed,
		createWriteStream(join(stage, file), { flags: "wx" }),
	);
	if (written > largest) {
		throw new Error(
			`the whole of its log ${name} is ${sized(bytes)}, and ${sized(written)} gzipped, still over the ${sized(largest)} the share carries, so it stays here until the share takes larger files`,
		);
	}
	return { file, bytes: written, sha256: sum.digest("hex") };
}

/**
 * `whole` gzipped at the fastest setting, in the log's order: each
 * stretch of at most `atOnce` bytes a gzip of its own, with
 * {@link ZIPPED_ABREAST} of them under way at a time.
 */
async function* zippedOf(whole: Whole, atOnce: number): AsyncGenerator<Buffer> {
	const under: Promise<Buffer>[] = [];
	try {
		for (const stretch of stretchesOf(whole, atOnce)) {
			under.push(zipped(stretch, { level: constants.Z_BEST_SPEED }));
			if (under.length < ZIPPED_ABREAST) continue;
			const first = under.shift();
			if (first !== undefined) yield await first;
		}
		for (let next = under.shift(); next !== undefined; next = under.shift()) {
			yield await next;
		}
	} finally {
		// Where it ends early, each gzip under way ends unheard, not unhandled.
		await Promise.allSettled(under);
	}
}

/** Every byte of `whole`, a file after another, in stretches of `atOnce` bytes and a last of what is left. */
function* stretchesOf(whole: Whole, atOnce: number): Generator<Buffer> {
	for (const part of whole.parts) {
		const fd = openSync(part.file, "r");
		try {
			for (let at = part.from; ; ) {
				const stretch = Buffer.allocUnsafe(atOnce);
				let held = 0;
				while (held < atOnce) {
					const read = readSync(fd, stretch, held, atOnce - held, at + held);
					if (read === 0) break;
					held += read;
				}
				if (held === 0) break;
				yield stretch.subarray(0, held);
				at += held;
				if (held < atOnce) break;
			}
		} finally {
			closeSync(fd);
		}
	}
}

/** The header line of the log at `file`, as it stands. */
function headerOf(file: string): string {
	const fd = openSync(file, "r");
	try {
		const buffer = Buffer.alloc(HEADER_BYTES);
		const read = readSync(fd, buffer, 0, buffer.length, 0);
		const end = buffer.subarray(0, read).indexOf(NEWLINE);
		if (end === -1) {
			throw new Error(
				`${basename(file)} holds no header line in its first ${HEADER_BYTES} bytes, so it is no session's log to roll`,
			);
		}
		return buffer.subarray(0, end).toString("utf8");
	} finally {
		closeSync(fd);
	}
}

/**
 * The parent an earlier carry rolled the log at `file` from, where
 * one did: the place beside the log that a record of a roll in it
 * names, as an arrival writes it (parent-laid.ts), and the byte the
 * last such record starts at, every line from there on written
 * after that roll. Nothing for a log no carry rolled.
 */
function cameWith(
	file: string,
): { readonly parent: string; readonly since: number } | undefined {
	const parent = `${file}${PARENT}`;
	let since: number | undefined;
	for (const { at, line } of linesOf(file)) {
		if (!line.includes(ROLL_RECORD)) continue;
		if (recordsParent(line.toString("utf8"), parent)) since = at;
	}
	return since === undefined ? undefined : { parent, since };
}

/** Whether `line` is the record of a roll that names `parent`. */
function recordsParent(line: string, parent: string): boolean {
	let entry: unknown;
	try {
		entry = JSON.parse(line);
	} catch {
		// A line cut short or not JSON is no record.
		return false;
	}
	return (
		isRecord(entry) &&
		entry.type === "custom" &&
		entry.customType === ROLL_RECORD &&
		isRecord(entry.data) &&
		entry.data.parentSession === parent
	);
}

/**
 * Each whole line of the log at `file`, with the byte it starts at.
 * Throws where one runs past `most` bytes, for a reader that holds a
 * log a fenced command may have written.
 */
export function* linesOf(
	file: string,
	most = Number.POSITIVE_INFINITY,
): Generator<{ readonly at: number; readonly line: Buffer }> {
	const fd = openSync(file, "r");
	try {
		const buffer = Buffer.alloc(LOOKED_AT_ONCE);
		let held: Buffer = Buffer.alloc(0);
		let at = 0;
		for (;;) {
			const read = readSync(fd, buffer, 0, buffer.length, null);
			if (read === 0) return;
			held = Buffer.concat([held, buffer.subarray(0, read)]);
			for (;;) {
				const end = held.indexOf(NEWLINE);
				if (end === -1 || end > most) break;
				yield { at, line: held.subarray(0, end) };
				at += end + 1;
				held = held.subarray(end + 1);
			}
			if (held.length > most) {
				throw new Error(`a line of ${file} runs past ${most} bytes`);
			}
		}
	} finally {
		closeSync(fd);
	}
}

/**
 * The parent `handover` names beside it, or nothing: where it names
 * none, as a session that went whole and an older harness's do, or
 * says one in another shape. A parent is named for the session's
 * file, so a done file can name no other file as one.
 */
export function parentNamedIn(handover: Handover): ParentSaid | undefined {
	const { sessionFile, sessionParent: said } = handover;
	if (sessionFile === undefined || !isRecord(said)) return undefined;
	const log = sessionFile.endsWith(ZIPPED)
		? sessionFile.slice(0, -ZIPPED.length)
		: sessionFile;
	const { file, bytes, sha256 } = said;
	if (file !== `${log}${PARENT}` && file !== `${log}${PARENT}${ZIPPED}`) {
		return undefined;
	}
	if (typeof bytes !== "number" || !Number.isSafeInteger(bytes) || bytes < 0) {
		return undefined;
	}
	if (typeof sha256 !== "string" || !/^[0-9a-f]{64}$/.test(sha256)) {
		return undefined;
	}
	return { file, bytes, sha256 };
}
