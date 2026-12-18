/**
 * The role each session was started under, read once from the head of
 * its log and kept on the session's row of the ledger.
 *
 * A log says the role in its first lines (the ledger's `role.ts` in
 * `lib/ledger`), so a pass reads those alone, for each session the
 * ledger holds no word of: a new session's, and on the first pass of a
 * harness that reads roles, every session whose log is still here. It
 * is not read by the scan of a log's turns. A scan carries on from
 * where the last pass stopped and never meets the head again, and any
 * idle pi on a machine runs passes on the harness it started with, so
 * an older one reads a new log's head and keeps no role. The row is
 * what says which logs are still to read, whichever harness read them.
 *
 * The role is on the session's row because that row is never shed. A
 * turn past sixty days is rolled into a row a day, session, model,
 * kind and quest, and a fact kept on the turn would be lost there.
 *
 * A session started under a role other than building may be moved up
 * to building at a compaction, once, and its log says so in an entry
 * written wherever the log then stands (lib/roles/drift.ts). So the
 * log of each such session the ledger holds no move of is read on,
 * each pass from where the last stopped, for that entry, and the move
 * is kept on the session's row beside the role: the turns stamped
 * from it on are booked to the role moved to. How far a log is read
 * is kept on the row too, for the reason the role is: whichever
 * harness ran the passes between, the row says what is still to read.
 */

import { closeSync, openSync, readSync, statSync } from "node:fs";
import type {
	MoveRead,
	TurnStore,
} from "../../lib/core/observability/index.ts";
import { moveSaid, roleStartedUnder } from "../../lib/ledger/index.ts";
import { DRIFT_ENTRY, MOVED_UP_TO } from "../../lib/roles/index.ts";
import type { StoreLog } from "./store-logs.ts";

/**
 * How much of a log is its head. pi writes what a session was started
 * on before anything a person sends, within the log's first kilobyte,
 * and a session handed a kind of work writes the entry of its start
 * before its first request, so a log that has not said by here was
 * started under no role. The
 * bound is what keeps a log that never says from being read whole on
 * every pass.
 */
export const HEAD_BYTES = 64 * 1024;

/** How much of a head is read at a time: most say within the first read. */
const CHUNK_BYTES = 4 * 1024;

/** The byte that ends a line. */
const NEWLINE = 0x0a;

/**
 * How much of a log is read at a time for a move: such a log is read
 * to its end, where a head mostly says within its first kilobytes.
 */
const MOVE_CHUNK_BYTES = 64 * 1024;

/**
 * How much of the logs one pass reads for moves. A pass runs in a
 * session's own process, between its turns, and reads a log in one
 * go; the first pass of a harness that reads moves meets every such
 * log unread. At this much a pass that reading is under a tenth of a
 * second each, by the 190 MiB a second a log was measured read at
 * (lib/internal/session/rollover.ts), and the pass after carries on
 * from where this one stopped.
 */
export const MOVES_PASS_BYTES = 16 * 1024 * 1024;

/** What every line that says a move holds, looked for before a line is read as an entry. */
const MOVE_WORD = Buffer.from(DRIFT_ENTRY, "utf8");

/** How many bytes a pass may still read. */
interface Fill {
	left: number;
}

/**
 * Each whole line of the file at `path` from the byte `from` to the
 * byte `until`, with where the line after it starts, read `chunkBytes`
 * at a time as the lines are asked for, so a reader that stops early
 * has read no more than it needed. A last line not yet ended is not
 * given: it may be a write still under way. Once `fill` is spent it
 * stops at the next line's end, and never within a line: a line
 * longer than a pass's fill is still read through.
 */
function* wholeLines(
	path: string,
	from: number,
	until: number,
	chunkBytes: number,
	fill: Fill = { left: Number.POSITIVE_INFINITY },
): Generator<{ bytes: Buffer; next: number }> {
	const fd = openSync(path, "r");
	try {
		const chunk = Buffer.alloc(chunkBytes);
		let unended: Buffer[] = [];
		for (let at = from; at < until; ) {
			if (fill.left <= 0 && unended.length === 0) return;
			const read = readSync(fd, chunk, 0, Math.min(chunkBytes, until - at), at);
			if (read === 0) return;
			fill.left -= read;
			const bytes = chunk.subarray(0, read);
			let line = 0;
			for (
				let end = bytes.indexOf(NEWLINE, line);
				end !== -1;
				end = bytes.indexOf(NEWLINE, line)
			) {
				yield {
					bytes: Buffer.concat([...unended, bytes.subarray(line, end)]),
					next: at + end + 1,
				};
				unended = [];
				line = end + 1;
				if (fill.left <= 0) return;
			}
			// Copied, since the next read writes over the chunk.
			if (line < read) unended.push(Buffer.from(bytes.subarray(line)));
			at += read;
		}
	} finally {
		closeSync(fd);
	}
}

/** Each whole line in the head of the file at `path`, from its top. */
function* headLines(path: string): Generator<string> {
	for (const { bytes } of wholeLines(path, 0, HEAD_BYTES, CHUNK_BYTES)) {
		yield bytes.toString("utf8");
	}
}

/**
 * What the log at `path` says its session was started under; nothing
 * where it doesn't say yet or can't be read.
 */
function roleOfLog(path: string): string | null | undefined {
	try {
		const log = statSync(path);
		// Opening anything but a plain file could wait on it for good.
		if (!log.isFile()) return undefined;
		const said = roleStartedUnder(headLines(path));
		return said === undefined && log.size >= HEAD_BYTES ? null : said;
	} catch {
		// A log gone since it was listed, or one that can't be opened,
		// says nothing this pass: its session stays unread for the next.
		return undefined;
	}
}

/**
 * Read the role of each session among `logs` that the ledger holds no
 * word of, and keep what each log says. A log that doesn't yet say is
 * read again by the next pass. It reads each log to its first answer
 * and at most its head, so it is not stopped part way.
 */
export async function keepRoles(
	store: Pick<TurnStore, "rolesUnread" | "recordRoles">,
	logs: readonly StoreLog[],
): Promise<void> {
	const unread = new Set(await store.rolesUnread());
	const started = new Map<string, string | null>();
	for (const { path, name } of logs) {
		if (!unread.has(name)) continue;
		const role = roleOfLog(path);
		if (role !== undefined) started.set(name, role);
	}
	await store.recordRoles(started);
}

/**
 * What the log at `path`, read for a move to the byte `from` already,
 * says from there: how far it is read now, and the move where a line
 * says one. Nothing where it holds no whole line past `from`, or
 * can't be read.
 */
function moveOfLog(
	path: string,
	from: number,
	fill: Fill,
): Omit<MoveRead, "sessionId"> | undefined {
	try {
		const log = statSync(path);
		// Opening anything but a plain file could wait on it for good.
		if (!log.isFile()) return undefined;
		// Nothing added since it was read: not opened, as most are not,
		// since every such session's log is asked after at every pass.
		if (from === log.size) return undefined;
		// A log shorter than what was read of it is another under its
		// name, and is read from its top.
		const start = from <= log.size ? from : 0;
		let read = start;
		const lines = wholeLines(path, start, log.size, MOVE_CHUNK_BYTES, fill);
		for (const { bytes, next } of lines) {
			read = next;
			if (!bytes.includes(MOVE_WORD)) continue;
			const moved = moveSaid(bytes.toString("utf8"));
			if (moved !== undefined) return { read, moved };
		}
		return read === from ? undefined : { read };
	} catch {
		// A log gone since it was listed, or one that can't be opened,
		// says nothing this pass: the next reads it from where it stood.
		return undefined;
	}
}

/** Order two logs newest first, by the names their sessions' starts gave them. */
function newestFirst(one: StoreLog, other: StoreLog): number {
	if (one.name === other.name) return 0;
	return one.name < other.name ? 1 : -1;
}

/**
 * Read on, for a move up, the log of each session among `logs` that
 * was started under a role it could be moved up from and that the
 * ledger holds no move of, and keep how far each is read and the move
 * where its log says one. It reads `pass.bytes` of them at most, to
 * the end of the line that takes it there: the pass after reads on.
 * The newest logs are read first, a log being named for when its
 * session began, so a move made today is kept ahead of the logs from
 * before moves were read, which hold none. Between two logs it lets
 * the session's own work in, and it reads no further once
 * `pass.signal` fires, keeping what it had read.
 */
export async function keepMoves(
	store: Pick<TurnStore, "movesUnread" | "recordMoves">,
	logs: readonly StoreLog[],
	pass: { readonly bytes?: number; readonly signal?: AbortSignal } = {},
): Promise<void> {
	const unread = new Map<string, number>();
	for (const { sessionId, role, read } of await store.movesUnread()) {
		if (role !== MOVED_UP_TO) unread.set(sessionId, read);
	}
	const fill: Fill = { left: pass.bytes ?? MOVES_PASS_BYTES };
	const kept: MoveRead[] = [];
	const toRead = logs.filter(({ name }) => unread.has(name)).sort(newestFirst);
	for (const { path, name } of toRead) {
		if (fill.left <= 0 || pass.signal?.aborted) break;
		const before = fill.left;
		const said = moveOfLog(path, unread.get(name) ?? 0, fill);
		if (said !== undefined) kept.push({ sessionId: name, ...said });
		// Only after a log that was read: one not opened held nothing up.
		if (fill.left < before) await new Promise((next) => setImmediate(next));
	}
	await store.recordMoves(kept);
}
