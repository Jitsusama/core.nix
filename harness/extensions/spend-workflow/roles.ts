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
 */

import { closeSync, openSync, readSync, statSync } from "node:fs";
import type { TurnStore } from "../../lib/core/observability/index.ts";
import { roleStartedUnder } from "../../lib/ledger/index.ts";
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
 * Each whole line in the head of the file at `path`, from its top,
 * read a chunk at a time as the lines are asked for, so a reader that
 * stops early has read no more than it needed. A last line not yet
 * ended is not given: it may be a write still under way.
 */
function* headLines(path: string): Generator<string> {
	const fd = openSync(path, "r");
	try {
		const chunk = Buffer.alloc(CHUNK_BYTES);
		let unended: Buffer[] = [];
		for (let at = 0; at < HEAD_BYTES; at += CHUNK_BYTES) {
			const read = readSync(fd, chunk, 0, CHUNK_BYTES, at);
			if (read === 0) return;
			const bytes = chunk.subarray(0, read);
			let from = 0;
			for (
				let end = bytes.indexOf(NEWLINE, from);
				end !== -1;
				end = bytes.indexOf(NEWLINE, from)
			) {
				yield Buffer.concat([...unended, bytes.subarray(from, end)]).toString(
					"utf8",
				);
				unended = [];
				from = end + 1;
			}
			// Copied, since the next read writes over the chunk.
			if (from < read) unended.push(Buffer.from(bytes.subarray(from)));
		}
	} finally {
		closeSync(fd);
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
