/**
 * What a log of a session holds that the log a carry brought lacks
 * ([`older-logs.ts`](older-logs.ts) asks it of each log it would put
 * aside or write over).
 *
 * A log is only added to, and placing one rewrites its header alone,
 * so a log that came whole begins with all an older one holds unless
 * that one took more here. The two are held against each other byte
 * for byte past their headers, and where they part the older one's
 * lines from there on are read for a message, the one kind of entry
 * that says the session ran (went.ts).
 *
 * A log that came rolled (log-rolled.ts) begins with none of it: it
 * holds the session's entries from its last compaction's first kept
 * one on, and its whole log up to the roll follows as its parent. So
 * every older log parted from it at its first line and read as
 * holding a message the one that came lacks. A session moved back to
 * a machine it had left had its log there kept under another name at
 * each return, a whole copy nothing removes, and was told each time
 * that the log held turns in no other copy, to say so to the person
 * (18 December).
 *
 * So where the two part, the older log's last message is looked for
 * in the one that came, by the entry's id: a rollover keeps each
 * entry's id, and its record names the last entry its parent holds.
 * Entries are only added at a log's end, so where that message, or
 * an entry after it, is one the log that came holds or names as its
 * parent's last, every line before it was in the session's log when
 * that entry was written, and the log that came was rolled from it:
 * the older log holds no message the session's whole log lacks. It
 * is then said to be {@link Beyond held} there, not to hold more.
 *
 * It reads the older log from its end, a few lines for most, and
 * the log that came once, for those few ids as bytes. Only a line
 * that holds one is read as an entry. No more than
 * {@link MOST_SOUGHT} entries after the last message are looked
 * for, and no line of either log past
 * {@link MOST_OF_A_LINE} is held: a log past either reads as holding
 * a message still, or as never held against the other.
 *
 * What it doesn't do: tell an older log whose last message lies
 * before the entries a rolled log kept and before its parent's last.
 * That is every return after the session compacted where it went,
 * which a working stay of any length brings: this reaches the quick
 * move there and back, not the long stay. Its
 * messages are in the parent, which crosses after the log and may
 * not have landed: such a log reads as holding a message still. And
 * the ids are a log's own word, which a fenced command can write
 * where the log lies in its reach, as every line of it is.
 */

import { closeSync, fstatSync, openSync, readSync } from "node:fs";
import { linesOf, ROLL_RECORD } from "./log-rolled.ts";

/** How much of two logs is held to compare them, at a time. */
const COMPARED_AT_ONCE = 2 ** 20;

/**
 * What a log holds past what it shares with the one that came:
 * nothing; entries that are no message; a message, in no other copy
 * as far as can be read; or messages `held` in the whole log the one
 * that came was rolled from.
 */
export type Beyond = "nothing" | "entries" | "a message" | "held";

/**
 * What the log at `older` holds, past its header, beyond what the log
 * at `came` begins with past its own: a log is only added to, and
 * placing one rewrites its header alone, so where `came` begins with
 * all of it, `older` holds nothing `came` lacks. Where it doesn't,
 * the lines of `older` from the first the two differ on are read for
 * a message, the one kind of entry that says the session ran
 * (went.ts), and where one is found, its last message is looked for
 * in `came` as the note above says. Nothing where either can't be
 * read, or has no whole header: the two were then never held against
 * each other.
 */
export function beyond(
	came: string,
	older: string,
	chunk = COMPARED_AT_ONCE,
	longest?: number,
): Beyond | undefined {
	const open: number[] = [];
	try {
		const [its, their] = [older, came].map((path) => {
			const fd = openSync(path, "r");
			open.push(fd);
			return { fd, at: pastHeader(fd), size: fstatSync(fd).size };
		});
		if (its?.at === undefined || their?.at === undefined) return undefined;
		const shared = Math.min(its.size - its.at, their.size - their.at);
		// Where the line the two first differ on begins, in the older log.
		let line = its.at;
		let differ = its.size - its.at > shared;
		const one = Buffer.alloc(chunk);
		const other = Buffer.alloc(chunk);
		for (let done = 0; done < shared; ) {
			const most = Math.min(shared - done, chunk);
			const read = readSync(its.fd, one, 0, most, its.at + done);
			// Shorter than it was a moment ago: no longer the log looked at.
			if (read === 0) return undefined;
			if (!filled(their.fd, other, read, their.at + done)) return undefined;
			const mine = one.subarray(0, read);
			const same = sameUntil(mine, other.subarray(0, read));
			const ended = mine.subarray(0, same).lastIndexOf(0x0a);
			if (ended !== -1) line = its.at + done + ended + 1;
			if (same < read) {
				differ = true;
				break;
			}
			done += read;
		}
		if (!differ) return "nothing";
		const message = messageFrom(its.fd, line, its.size, chunk, longest);
		if (message === undefined) return undefined;
		if (!message) return "entries";
		const last = fromLastMessage(its.fd, line, its.size, chunk, longest);
		if (last === undefined) return "a message";
		return holdsOne(came, last, longest) ? "held" : "a message";
	} catch {
		// One that can't be read isn't known to hold nothing more.
		return undefined;
	} finally {
		for (const fd of open) closeSync(fd);
	}
}

/** How many bytes `one` and `other`, of one length, begin alike with. */
function sameUntil(one: Buffer, other: Buffer): number {
	if (one.equals(other)) return one.length;
	let same = 0;
	while (one[same] === other[same]) same += 1;
	return same;
}

/**
 * The most of one line that is held to read it: far past any entry pi
 * writes, a tool's whole output among them. A log's lines are a
 * fenced command's to write where it lies in a folder one can reach,
 * and a line is held whole to be read.
 */
const MOST_OF_A_LINE = 64 * 2 ** 20;

/** The entry the log line `line` is, or nothing for a line cut short or no entry. */
function entryOf(line: string): Record<string, unknown> | undefined {
	let entry: unknown;
	try {
		entry = JSON.parse(line);
	} catch {
		// A line cut short, or no entry.
		return undefined;
	}
	if (typeof entry !== "object" || entry === null) return undefined;
	return entry as Record<string, unknown>;
}

/**
 * Whether the log line `line` is a message that shows the session
 * ran, as a start reads one (went.ts), but for its time, which
 * nothing here asks: any entry of that kind but one whose run was
 * aborted, which only an assistant's says.
 */
function isMessage(line: string): boolean {
	const { type, message } = entryOf(line) ?? {};
	if (type !== "message") return false;
	const said = (message ?? {}) as { stopReason?: unknown };
	return said.stopReason !== "aborted";
}

/**
 * Whether a line of the log open as `fd`, from `from` to `size`, is a
 * message. Its last line counts though nothing ends it: a line cut
 * short reads as no entry. Nothing where a line runs past
 * {@link MOST_OF_A_LINE}: it was never read, so it isn't known to be
 * none.
 */
function messageFrom(
	fd: number,
	from: number,
	size: number,
	chunk: number,
	most = MOST_OF_A_LINE,
): boolean | undefined {
	const held = Buffer.alloc(chunk);
	let parts: Buffer[] = [];
	let length = 0;
	const isMessageHeld = () => isMessage(Buffer.concat(parts).toString("utf8"));
	for (let at = from; at < size; ) {
		const read = readSync(fd, held, 0, Math.min(chunk, size - at), at);
		if (read === 0) break;
		const had = held.subarray(0, read);
		let start = 0;
		for (
			let end = had.indexOf(0x0a);
			end !== -1;
			end = had.indexOf(0x0a, start)
		) {
			parts.push(Buffer.from(had.subarray(start, end)));
			if (isMessageHeld()) return true;
			parts = [];
			length = 0;
			start = end + 1;
		}
		parts.push(Buffer.from(had.subarray(start)));
		length += read - start;
		if (length > most) return undefined;
		at += read;
	}
	return isMessageHeld();
}

/**
 * The lines of the log open as `fd` between `from` and `size`, the
 * last first, one cut short at its end among them; nothing in place
 * of a line that runs past `most`, after which no more are given.
 */
function* linesBack(
	fd: number,
	from: number,
	size: number,
	chunk: number,
	most: number,
): Generator<string | undefined> {
	// The line being gathered, its later pieces first.
	let pieces: Buffer[] = [];
	let length = 0;
	const gathered = () => Buffer.concat(pieces.reverse()).toString("utf8");
	/** Takes `piece` into the line being gathered; whether it is still within `most`. */
	const took = (piece: Buffer) => {
		pieces.push(piece);
		length += piece.length;
		return length <= most;
	};
	for (let end = size; end > from; ) {
		const start = Math.max(from, end - chunk);
		const had = Buffer.alloc(end - start);
		// Shorter than it was a moment ago: no longer the log looked at.
		if (!filled(fd, had, had.length, start)) {
			yield undefined;
			return;
		}
		let until = had.length;
		for (
			let cut = had.lastIndexOf(0x0a, until - 1);
			cut !== -1;
			cut = cut === 0 ? -1 : had.lastIndexOf(0x0a, cut - 1)
		) {
			if (!took(had.subarray(cut + 1, until))) {
				yield undefined;
				return;
			}
			yield gathered();
			pieces = [];
			length = 0;
			until = cut;
		}
		if (!took(had.subarray(0, until))) {
			yield undefined;
			return;
		}
		end = start;
	}
	yield gathered();
}

/**
 * The most entries after a log's last message that are looked for:
 * a closing pi writes a few, and each one's id is looked for in
 * every line of the log that came.
 */
const MOST_SOUGHT = 64;

/**
 * The ids of the last message in the log open as `fd`, between `from`
 * and `size`, and of each entry after it, the last first: the
 * entries one of which the log that came must hold for all before
 * them to have been its session's. Nothing where a line couldn't be
 * read for its length or more than {@link MOST_SOUGHT} entries
 * follow the message, and none where no message is found.
 */
function fromLastMessage(
	fd: number,
	from: number,
	size: number,
	chunk: number,
	most = MOST_OF_A_LINE,
): string[] | undefined {
	const ids: string[] = [];
	for (const line of linesBack(fd, from, size, chunk, most)) {
		if (line === undefined) return undefined;
		const { id } = entryOf(line) ?? {};
		if (typeof id === "string" && id !== "") ids.push(id);
		if (isMessage(line)) return ids;
		// More since than are looked for: not known to be held.
		if (ids.length > MOST_SOUGHT) return undefined;
	}
	return [];
}

/**
 * Whether the log at `came` holds an entry whose id is one of `ids`,
 * or the record of a roll that names one as the last entry its
 * parent holds. Each of its lines is looked through as bytes, and
 * only one that holds an id is read as an entry. Throws where a line
 * of it runs past `most`.
 */
function holdsOne(
	came: string,
	ids: readonly string[],
	most = MOST_OF_A_LINE,
): boolean {
	const sought = ids.map((id) => Buffer.from(JSON.stringify(id)));
	if (sought.length === 0) return false;
	for (const { line } of linesOf(came, most)) {
		if (!sought.some((id) => line.includes(id))) continue;
		const entry = entryOf(line.toString("utf8")) ?? {};
		if (typeof entry.id === "string" && ids.includes(entry.id)) return true;
		const { parentLeaf } = (entry.data ?? {}) as { parentLeaf?: unknown };
		const rolled = entry.type === "custom" && entry.customType === ROLL_RECORD;
		if (rolled && typeof parentLeaf === "string" && ids.includes(parentLeaf)) {
			return true;
		}
	}
	return false;
}

/** The most of a log read for its header: far past any pi writes. */
const HEADER_LIMIT = 64 * 1024;

/** Where the log open as `fd` goes on past its header's line, or nothing where that line isn't whole. */
function pastHeader(fd: number): number | undefined {
	const start = Buffer.alloc(HEADER_LIMIT);
	const read = readSync(fd, start, 0, HEADER_LIMIT, 0);
	const end = start.subarray(0, read).indexOf(0x0a);
	return end === -1 ? undefined : end + 1;
}

/** Whether `count` bytes of the file open as `fd`, from `at`, were read into `into`. */
function filled(fd: number, into: Buffer, count: number, at: number): boolean {
	for (let had = 0; had < count; ) {
		const read = readSync(fd, into, had, count - had, at + had);
		if (read === 0) return false;
		had += read;
	}
	return true;
}
