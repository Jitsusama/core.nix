/**
 * The parent of a session's rolled log, laid where the session reads
 * it: beside the log in pi's store, under the log's name with
 * `.parent` after it.
 *
 * A session leaves with its log rolled and its whole log following
 * as its parent (log-rolled.ts), which nothing waits for
 * (crossing.ts). The rolled log holds the record of its roll, its
 * last line where it was rolled as it left and further back where
 * it took lines since, and that record names the parent where it
 * lay on the machine left. So as the log is placed that record, the
 * last of a roll it holds, is written to name the parent's place
 * here instead, and whatever reads a rolled log's parent, as
 * `session_recall` does, reads it there once it is laid, with no
 * reader taught where a carry lays one.
 *
 * The parent is laid whole or not at all: read once from beside its
 * done file, summed as it is read, unzipped where it came gzipped
 * and never past a bound, into a file beside its place that takes
 * the place's name only once its bytes and their sum are the ones
 * the done file names and its header names the session. A parent
 * that has yet to land is left for a later look (parent-late.ts).
 * One that stood at its place from an earlier stay here is taken
 * away as the rolled log is placed (place-session.ts): the one that
 * follows holds all it held, and a carry that left again before
 * then would join the old one to the new log's lines, leaving out
 * all between.
 *
 * What an arrival's record says of it is the done file's word and
 * the place, then when it was laid, or when it was read and why it
 * wasn't. The machine the session left holds the only whole log
 * until the first of those: whoever lets that machine go reads the
 * record's word home for it.
 *
 * The done file, the parent beside it and the arrival's record all
 * lie in a hypha's scratch, where a fenced command can write. What
 * such a command gains: a file of its choosing under a session's
 * log's name with `.parent` after it, in the folder pi keeps that
 * log in, read as that session's earlier log; which it could as well
 * put in the log it carries. A place a record names is held to that
 * before anything is written there ({@link placeHolds}).
 */

import { createHash } from "node:crypto";
import {
	closeSync,
	constants,
	createReadStream,
	createWriteStream,
	fstatSync,
	lstatSync,
	openSync,
	readSync,
	renameSync,
	rmSync,
	writeSync,
} from "node:fs";
import { basename, dirname, resolve, sep } from "node:path";
import { pipeline } from "node:stream/promises";
import { createGunzip } from "node:zlib";
import { syncFolder } from "../files/move-file.ts";
import { headerId } from "../quest/reopening/carried.ts";
import { isRecord } from "../record.ts";
import type { Handover } from "./handover.ts";
import { LARGEST_UNZIPPED, sized, ZIPPED } from "./log-copy.ts";
import {
	linesOf,
	PARENT,
	type ParentSaid,
	parentNamedIn,
	ROLL_RECORD,
} from "./log-rolled.ts";
import { messageOf } from "./message.ts";

/** A parent as an arrival's record names it: the done file's word, and where it is laid. */
export interface ParentRecorded extends ParentSaid {
	/** Where it lies in pi's store once laid. */
	readonly place: string;
}

/** What an arrival's record says of its session's parent. */
export interface ParentCame {
	readonly parent: ParentRecorded;
	/** When it was laid whole, by its bytes and their sum. */
	readonly parentLaid?: string;
	/** When it was read and not laid, and why. */
	readonly parentTried?: { readonly at: string; readonly why: string };
}

/** How a laying of a parent ended. */
export type ParentLaying =
	| { readonly laid: true }
	| {
			readonly laid: false;
			/** Whether the file its done file names has landed. */
			readonly landed: boolean;
			readonly why: string;
	  };

/** What a parent being laid is named with, after its place, until it is whole. */
const LAYING = ".laying";

/** What a log being written anew is named with, after its name, until it is whole. */
const NAMING = ".naming";

/** How much of a log is copied at a time. */
const COPIED_AT_ONCE = 1024 * 1024;

/** Where the parent of the log placed at `log` is laid. */
export const parentPlaceOf = (log: string): string => `${log}${PARENT}`;

/**
 * Writes the last record of a roll the log at `plain` holds to name
 * `place` as its parent, every other byte as it was, answering
 * whether it did: not where it holds no such record, so the log is
 * left as it came and its parent is read by nothing.
 */
export function namesParentAt(plain: string, place: string): boolean {
	let last:
		| { at: number; length: number; record: NonNullable<Recorded> }
		| undefined;
	for (const { at, line } of linesOf(plain)) {
		if (!line.includes(ROLL_RECORD)) continue;
		const record = recordIn(line.toString("utf8"));
		if (record !== undefined) last = { at, length: line.length, record };
	}
	if (last === undefined) return false;
	const { record } = last;
	const anew = { ...record, data: { ...record.data, parentSession: place } };
	const naming = `${plain}${NAMING}`;
	const from = openSync(plain, "r");
	const into = openSync(naming, "wx");
	try {
		copied(from, into, 0, last.at);
		writeSync(into, JSON.stringify(anew));
		copied(from, into, last.at + last.length, fstatSync(from).size);
	} finally {
		closeSync(from);
		closeSync(into);
	}
	renameSync(naming, plain);
	return true;
}

/** Copies the bytes of `from` between `start` and `end` onto the end of `into`. */
function copied(from: number, into: number, start: number, end: number): void {
	const buffer = Buffer.alloc(COPIED_AT_ONCE);
	for (let at = start; at < end; ) {
		const read = readSync(
			from,
			buffer,
			0,
			Math.min(buffer.length, end - at),
			at,
		);
		if (read === 0) return;
		writeSync(into, buffer, 0, read);
		at += read;
	}
}

/** The record of a roll as a line of a log holds one, or nothing. */
type Recorded =
	| (Record<string, unknown> & { readonly data: Record<string, unknown> })
	| undefined;

/** `line` as the record of a roll, or nothing where it is none. */
function recordIn(line: string): Recorded {
	let entry: unknown;
	try {
		entry = JSON.parse(line);
	} catch {
		// A line that is no JSON is no record.
		return undefined;
	}
	if (!isRecord(entry) || entry.customType !== ROLL_RECORD) return undefined;
	const { data } = entry;
	return entry.type === "custom" && isRecord(data)
		? { ...entry, data }
		: undefined;
}

/**
 * Whether `place` is where a parent of `session`'s is laid in pi's
 * store `sessions`: a whole path under it as written, named for a
 * log that stands beside it as a plain file whose header names the
 * session.
 */
export function placeHolds(
	place: unknown,
	session: string,
	sessions: string,
): place is string {
	if (typeof place !== "string" || !place.endsWith(`.jsonl${PARENT}`)) {
		return false;
	}
	if (resolve(place) !== place) return false;
	if (!place.startsWith(`${resolve(sessions)}${sep}`)) return false;
	const log = place.slice(0, -PARENT.length);
	try {
		if (!lstatSync(log).isFile()) return false;
	} catch {
		// No log stands there, so no parent of one is laid there.
		return false;
	}
	return headerId(log) === session;
}

/**
 * Lays `parent`, which landed in the handover folder `from`, at its
 * place for `session`, whole or not at all: not where the file isn't
 * there or holds other bytes than its done file names, which is one
 * still to land; nor where its sum is another, it unzips past
 * `largestUnzipped`, or its header names another session, each said
 * with why and nothing left at its place.
 */
export async function layParent(
	from: string,
	session: string,
	parent: ParentRecorded,
	largestUnzipped: number = LARGEST_UNZIPPED,
): Promise<ParentLaying> {
	const source = `${from}${sep}${parent.file}`;
	let fd: number;
	try {
		// Never through a link: a handover lies where a fenced command writes.
		fd = openSync(source, constants.O_RDONLY | constants.O_NOFOLLOW);
	} catch (error) {
		return {
			laid: false,
			landed: false,
			why: `${parent.file} isn't beside its done file to be read (${messageOf(error)})`,
		};
	}
	const laying = `${parent.place}${LAYING}`;
	// The stream that reads it closes it; until one does, this does.
	let read: ReturnType<typeof createReadStream> | undefined;
	try {
		const stood = fstatSync(fd);
		if (!stood.isFile() || stood.size !== parent.bytes) {
			return {
				laid: false,
				landed: false,
				why: `${parent.file} holds ${sized(stood.size)} of the ${sized(parent.bytes)} its done file names`,
			};
		}
		const sum = createHash("sha256");
		const summed = async function* (source: AsyncIterable<Buffer>) {
			for await (const chunk of source) {
				sum.update(chunk);
				yield chunk;
			}
		};
		rmSync(laying, { force: true });
		read = createReadStream(source, { fd });
		const into = createWriteStream(laying, { flags: "wx", mode: 0o600 });
		const bounded = atMost(
			largestUnzipped,
			`it holds more than ${sized(largestUnzipped)} unzipped, the most arriving unzips`,
		);
		await (parent.file.endsWith(ZIPPED)
			? pipeline(read, summed, createGunzip(), bounded, into)
			: pipeline(read, summed, bounded, into));
		if (sum.digest("hex") !== parent.sha256) {
			throw new Error(
				"its bytes aren't the ones its done file names, by their sum",
			);
		}
		if (headerId(laying) !== session) {
			throw new Error(`its header doesn't name session ${session}`);
		}
		renameSync(laying, parent.place);
		syncFolder(dirname(parent.place));
		return { laid: true };
	} catch (error) {
		rmSync(laying, { force: true });
		return {
			laid: false,
			landed: true,
			why: `${parent.file} wasn't laid as ${basename(parent.place)}: ${messageOf(error)}`,
		};
	} finally {
		if (read === undefined) closeSync(fd);
	}
}

/**
 * A step of a pipeline that passes on what it is given until that
 * passes `largest` bytes, and then fails, saying `over`.
 */
export function atMost(
	largest: number,
	over: string,
): (source: AsyncIterable<Buffer>) => AsyncGenerator<Buffer> {
	return async function* (source) {
		let passed = 0;
		for await (const chunk of source) {
			passed += chunk.length;
			if (passed > largest) throw new Error(over);
			yield chunk;
		}
	};
}

/**
 * What the arrival that placed a log at `placed` says of the parent
 * its done file `handover` names in the handover folder `from`, or
 * nothing where it names none: laid, where it has landed already,
 * as it has between machines no pace holds; and otherwise only
 * named, to be laid once it lands (parent-late.ts).
 */
export async function parentArrives(
	from: string,
	handover: Handover,
	placed: string,
	at: {
		readonly now: number;
		readonly largestUnzipped?: number | undefined;
	},
): Promise<ParentCame | undefined> {
	const said = parentNamedIn(handover);
	if (said === undefined) return undefined;
	const parent = { ...said, place: parentPlaceOf(placed) };
	const laying = await layParent(
		from,
		handover.session,
		parent,
		at.largestUnzipped,
	);
	return cameAs(parent, laying, at.now);
}

/** What a record says of `parent` once a `laying` of it ended at `now`. */
export function cameAs(
	parent: ParentRecorded,
	laying: ParentLaying,
	now: number,
): ParentCame {
	const when = new Date(now).toISOString();
	if (laying.laid) return { parent, parentLaid: when };
	if (!laying.landed) return { parent };
	return { parent, parentTried: { at: when, why: laying.why } };
}
