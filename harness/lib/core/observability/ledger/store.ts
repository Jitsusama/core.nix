/**
 * The ledger's store of billable turns: opening it, writing each kind
 * of record once, and reading the records back.
 *
 * The shape it writes is in `shape.ts`, what it reports in
 * `reports.ts`, and the free read-only query in `reader.ts`. The
 * public names they hold are said here too, so the ledger's index reads
 * them from one place.
 */

import { type Db, openDb } from "../../internal/sqlite/db.ts";
import { sqlFile } from "../../internal/sqlite/sql-file.ts";
import { turnedToWal } from "../../internal/sqlite/wal.ts";
import {
	type DayElsewhere,
	daysToWrite,
	type ElsewhereDimension,
	type ElsewhereTotal,
	elsewhereBy,
	elsewhereTotal,
	type HeardElsewhere,
	writeDays,
} from "./elsewhere.ts";
import { NUMBERED_SHAPE, shapeNumbered, shapeOf } from "./numbered.ts";
import {
	type CostDimension,
	type CostSlice,
	costBy,
	type LedgerTotal,
	paybackReplay,
	regret,
	repeatedCalls,
	total,
	verifierOutcomes,
} from "./reports.ts";
import { addColumns, SESSION_COLUMNS, shapeLedger } from "./shape.ts";
import { type ShedMarks, shedMarks } from "./shed.ts";
import { type LedgerPages, LOG_BYTES } from "./shrink.ts";
import type {
	CallScope,
	DeclarationRecord,
	DroppedCallRecord,
	InnerCallRecord,
	InnerCallVia,
	PaybackReplay,
	RegretReport,
	RepeatedCall,
	SessionRecord,
	ToolCallRecord,
	TurnRecord,
	VerifierOutcome,
} from "./types.ts";
import { type LedgerWrites, writesOf } from "./writes.ts";

export type {
	DayElsewhere,
	ElsewhereDimension,
	ElsewhereTotal,
	HeardElsewhere,
} from "./elsewhere.ts";
export { NUMBERED_SUFFIX, numberLedger } from "./number.ts";
export {
	LEDGER_QUERY_ROW_CAP,
	type LedgerReader,
	openLedgerReader,
} from "./reader.ts";
export type { CostDimension, CostSlice, LedgerTotal } from "./reports.ts";
export {
	type GivesBack,
	givesBack,
	oldRows,
	SHED_SUFFIX,
	type ShedMarks,
	type ShedTable,
	type ShedTableName,
	shedLedger,
} from "./shed.ts";
export {
	type LedgerPages,
	SHRINK_STOPPED,
	type Shrunk,
	shrinkLedger,
} from "./shrink.ts";

/** How many turns a write added, and how many it had already seen. */
export interface RecordOutcome {
	readonly inserted: number;
	readonly duplicates: number;
}

/** A content-addressed store of billable turns. */
export interface TurnStore {
	recordTurns(turns: readonly TurnRecord[]): Promise<RecordOutcome>;
	recordSession(session: SessionRecord): Promise<void>;
	/**
	 * The sessions the ledger holds no word of a role for: no log of
	 * theirs has been read for the role each was started under.
	 */
	rolesUnread(): Promise<string[]>;
	/**
	 * Keep the role each of these sessions was started under, as its
	 * log says: the role's name, or null where it was started under
	 * none. Kept once, on the session's own row, which no shedding
	 * takes: a session that has its word keeps it, and one the ledger
	 * has no row for is given one.
	 */
	recordRoles(started: ReadonlyMap<string, string | null>): Promise<void>;
	recordCalls(calls: readonly ToolCallRecord[]): Promise<RecordOutcome>;
	queryCalls(): Promise<ToolCallRecord[]>;
	/** Arguments asked more than once in one session, heaviest first. */
	repeatedCalls(scope?: CallScope): Promise<RepeatedCall[]>;
	recordDropped(dropped: readonly DroppedCallRecord[]): Promise<RecordOutcome>;
	queryDropped(): Promise<DroppedCallRecord[]>;
	/** Record the calls tools made to other tools, once each. */
	recordInnerCalls(inner: readonly InnerCallRecord[]): Promise<RecordOutcome>;
	/** Every call a tool made to another, oldest first. */
	queryInnerCalls(): Promise<InnerCallRecord[]>;
	/** Record what system messages declared or took away, once each. */
	recordDeclarations(
		declarations: readonly DeclarationRecord[],
	): Promise<RecordOutcome>;
	/** Every declaration change, oldest first. */
	queryDeclarations(): Promise<DeclarationRecord[]>;
	/** Dropped calls asked again after the drop, with how many could have been. */
	regret(scope?: CallScope): Promise<RegretReport>;
	/** Pass, fail and unknown counts per verifier kind that ran at all. */
	verifierOutcomes(): Promise<VerifierOutcome[]>;
	/** How real compactions compare against the payback test. */
	paybackReplay(): Promise<PaybackReplay>;
	total(): Promise<LedgerTotal>;
	/**
	 * Spend by a dimension, costliest first; or by it and `within`
	 * together, each key then naming both, as `find on claude-opus-5`.
	 */
	costBy(
		dimension: CostDimension,
		within?: CostDimension,
	): Promise<CostSlice[]>;
	/**
	 * Take in what sessions on other machines said they took, a row a
	 * session and day, heard at this ISO time. Only a day that is new or
	 * has grown is written.
	 */
	hearElsewhere(
		days: readonly DayElsewhere[],
		heardAt: string,
	): Promise<HeardElsewhere>;
	/** Everything counted of other machines' sessions. */
	elsewhereTotal(): Promise<ElsewhereTotal>;
	/** Spend on other machines by a dimension, heaviest first. */
	elsewhereBy(dimension: ElsewhereDimension): Promise<CostSlice[]>;
	/** Every session the ledger holds, for another store to join to. */
	sessions(): Promise<SessionRecord[]>;
	/**
	 * The top row of the table older code made and nothing reads
	 * (schema.sql), nought for one with no row; nothing where the
	 * ledger holds no such table. It only ever rises, and only by a
	 * session still on that code, so one that stands still says none
	 * writes to it.
	 */
	unreadTop(): Promise<number | undefined>;
	/**
	 * Drop that table and answer how many pages it freed; nothing
	 * where the ledger holds none. The pages are freed as they are,
	 * not written over first: at home the table was gigabytes, and a
	 * drop that wiped it would have written them all again.
	 */
	dropUnread(): Promise<number | undefined>;
	/**
	 * How many pages the ledger's file holds and how many of them are
	 * free: what a drop or a delete left, which only a shrink gives
	 * back to the disk (shrink.ts).
	 */
	pages(): Promise<LedgerPages>;
	/**
	 * The times before which a shedding took rows (shed.ts): none
	 * where nothing was shed. A report over calls or turns says them,
	 * since it holds nothing older.
	 */
	shedMarks(): Promise<ShedMarks>;
	close(): Promise<void>;
}

/** A tool's name, as a carrier is kept under. */
const CARRIER = /^[a-z][a-z0-9_]{0,63}$/u;

/**
 * What carried an inner call: a tool's own name, the script tool's or
 * a relay's. A row that says anything else is refused, so nothing but
 * a tool is ever counted as having carried a call.
 */
function carrier(via: string): InnerCallVia {
	if (CARRIER.test(via)) return via;
	throw new Error(
		"An inner call says it went through something that isn't a tool's name: lower-case letters, digits and underscores, a letter first, 64 at most.",
	);
}

/** The table older code made and nothing reads (schema.sql). */
const UNREAD_TABLE = "sightings";

const RECORD_SESSION = sqlFile(
	new URL("./record-session.sql", import.meta.url),
);

/**
 * What a session started under no role keeps as its role, so that null
 * stays free for a session no log was read for (shape.ts).
 */
const NO_ROLE_KEPT = "";

/** Bound variables per probe, well inside SQLite's default ceiling. */
const PROBE_CHUNK = 500;

/**
 * Open (creating if needed) a turn ledger at the given path. Safe to
 * point at the same file as the run store: the tables are disjoint and
 * WAL keeps readers clear of the single writer.
 */
export async function openTurnStore(
	dbPath: string,
	options: TurnStoreOptions = {},
): Promise<TurnStore> {
	const db = await openDb(dbPath);
	// NORMAL syncs the WAL at checkpoints, not at each commit, where FULL
	// made a fresh ledger wait on about 50 flushes. The ledger is an index
	// of the session logs, so a power cut costs it only its last commits,
	// which the next scan reads again; WAL never leaves it corrupt. The
	// turning sets the busy timeout first, so the pragmas after it wait
	// on a writer too rather than failing at once.
	try {
		await turnedToWal(db);
		await db.exec("PRAGMA synchronous = NORMAL;");
		// The write-ahead log's file is cut back to this each time a
		// write starts it again from its top; left unset, it kept the
		// size of the largest pass or shrink that ever went through it.
		await db.exec(
			`PRAGMA journal_size_limit = ${options.logBytes ?? LOG_BYTES}`,
		);
		return new SqliteTurnStore(
			db,
			options.rowsPerTransaction ?? ROWS_PER_TRANSACTION,
			await shaped(db),
		);
	} catch (error) {
		// A ledger that can't be opened holds nothing of its file: a
		// connection left open would keep any lock its last step held.
		await db.close().catch(() => undefined);
		throw error;
	}
}

/**
 * Bring the ledger on `db` up to this version in the shape it stands
 * in, and answer with how its rows are written. Opening a ledger never
 * changes its shape: only `number.ts` does, by hand.
 */
async function shaped(db: Db): Promise<LedgerWrites> {
	const shape = await shapeOf(db);
	if (shape === NUMBERED_SHAPE) await shapeNumbered(db);
	else await shapeLedger(db);
	return writesOf(db, shape);
}

/** How a turn store writes. */
export interface TurnStoreOptions {
	/**
	 * Rows one transaction writes before it commits, {@link
	 * ROWS_PER_TRANSACTION} unless set. A test proving a pass longer than
	 * one transaction lands whole sets it small, rather than timing
	 * thousands of rows on a loaded machine.
	 */
	readonly rowsPerTransaction?: number;
	/**
	 * The most the write-ahead log's file keeps once a write starts it
	 * again, {@link LOG_BYTES} unless set. A test sets it small, rather
	 * than writing past the real bound.
	 */
	readonly logBytes?: number;
}

/**
 * How many rows one transaction writes before it commits and lets go of
 * the ledger's lock. One transaction for a whole log held it past the
 * other connections' 5 s busy timeout: on 8 November the daily measure
 * died on SQLITE_BUSY at 06:17, and the spend tool hit it twice (16V6F4).
 * Small enough that a transaction ends in well under a second on a busy
 * machine; large enough that commits, each a disk sync, stay few.
 */
export const ROWS_PER_TRANSACTION = 500;

class SqliteTurnStore implements TurnStore {
	private readonly db: Db;
	private readonly rowsPerTransaction: number;
	private writes: LedgerWrites;

	constructor(db: Db, rowsPerTransaction: number, writes: LedgerWrites) {
		this.db = db;
		this.rowsPerTransaction = rowsPerTransaction;
		this.writes = writes;
	}

	/**
	 * How rows are written now. A session holds its ledger open for as
	 * long as it lives, and the ledger may be written anew in the other
	 * shape under it, so the shape is read before each batch.
	 */
	private async writing(): Promise<LedgerWrites> {
		if ((await shapeOf(this.db)) !== this.writes.shape) {
			this.writes = await shaped(this.db);
		}
		return this.writes;
	}

	async recordTurns(turns: readonly TurnRecord[]): Promise<RecordOutcome> {
		// Collapse the batch against itself first, then ask the table once
		// which of the survivors it already holds. Counting rows per insert
		// instead would make a corpus pass quadratic: 40,000 turns is 1.6
		// billion scanned rows, which does not finish.
		const fresh = new Map<string, TurnRecord>();
		for (const t of turns) if (!fresh.has(t.digest)) fresh.set(t.digest, t);
		const known = await this.known([...fresh.keys()]);
		const writes = await this.writing();

		// Transactions of many rows rather than one per row: each row is
		// otherwise its own durable commit, which is disk-sync bound, and a
		// first pass over the corpus took 13 minutes on that shape.
		const inserted = await this.inTransactions([...fresh.values()], (chunk) =>
			this.writeAll(chunk, known, writes),
		);
		return { inserted, duplicates: turns.length - inserted };
	}

	/**
	 * Write `rows` in transactions of `rowsPerTransaction`, so no
	 * write holds the lock long; answers how many rows `write` inserted.
	 * A chunk that fails is rolled back and stops the rest; the chunks
	 * before it stand, which a later pass, finding them held, keeps.
	 */
	private async inTransactions<T>(
		rows: readonly T[],
		write: (chunk: readonly T[]) => Promise<number>,
	): Promise<number> {
		let inserted = 0;
		const size = this.rowsPerTransaction;
		for (let at = 0; at < rows.length; at += size) {
			await this.db.exec("BEGIN");
			try {
				inserted += await write(rows.slice(at, at + size));
				await this.db.exec("COMMIT");
			} catch (error) {
				await this.db.exec("ROLLBACK");
				throw error;
			}
		}
		return inserted;
	}

	/** Write each of `rows` with `write`, in transactions; how many rows that wrote. */
	private async eachWritten<T>(
		rows: readonly T[],
		write: (row: T) => Promise<number>,
	): Promise<number> {
		return await this.inTransactions(rows, async (chunk) => {
			let written = 0;
			for (const row of chunk) written += await write(row);
			return written;
		});
	}

	private async writeAll(
		fresh: readonly TurnRecord[],
		known: ReadonlySet<string>,
		writes: LedgerWrites,
	): Promise<number> {
		let inserted = 0;
		for (const t of fresh) {
			if (known.has(t.digest)) {
				// Seen before, so not billed again, and nothing is written for
				// it but a fact it lacks. Until 11 December 2026 each session's
				// log that held it was given a row of its own, which nothing
				// read: a log copying another's history then cost a leaf of an
				// index for every turn of it. Two passes that each met 27,400
				// such turns wrote 606 and 622 MiB to grow a 9.2 GB ledger by
				// 7 MB.
				await writes.fill(t);
				continue;
			}
			// Another session indexing the same logs may have landed this row
			// since the table was asked, so what counts is whether this
			// statement wrote it, not whether the probe had seen it.
			const changes = await writes.turn(t);
			inserted += changes;
			if (changes === 0) await writes.fill(t);
		}
		return inserted;
	}

	async total(): Promise<LedgerTotal> {
		return await total(this.db);
	}

	/**
	 * Record tool calls, each once however many logs or concurrent passes
	 * hold it.
	 */
	async recordCalls(calls: readonly ToolCallRecord[]): Promise<RecordOutcome> {
		const fresh = new Map<string, ToolCallRecord>();
		for (const c of calls) if (!fresh.has(c.digest)) fresh.set(c.digest, c);
		const known = await this.knownCalls([...fresh.keys()]);

		const unknown = [...fresh.values()].filter((c) => !known.has(c.digest));
		const writes = await this.writing();
		const inserted = await this.eachWritten(unknown, writes.call);
		return { inserted, duplicates: calls.length - inserted };
	}

	async queryCalls(): Promise<ToolCallRecord[]> {
		const rows = await this.db.all<CallRow>(
			"SELECT * FROM tool_calls ORDER BY timestamp ASC",
		);
		return rows.map((row) => ({
			digest: row.digest,
			sessionId: row.session_id,
			entryId: row.entry_id,
			callId: row.call_id,
			timestamp: row.timestamp,
			name: row.name,
			argsDigest: row.args_digest,
			path: row.path,
			resultChars: row.result_chars,
			resultDigest: row.result_digest,
			isError: row.is_error === null ? null : row.is_error === 1,
			verifierKind: row.verifier_kind as ToolCallRecord["verifierKind"],
		}));
	}

	/** Pass, fail and unknown counts per verifier kind that ran at all. */
	async verifierOutcomes(): Promise<VerifierOutcome[]> {
		return await verifierOutcomes(this.db);
	}

	/** Arguments asked more than once inside one session. */
	async repeatedCalls(scope: CallScope = {}): Promise<RepeatedCall[]> {
		return await repeatedCalls(this.db, scope);
	}

	async recordDropped(
		dropped: readonly DroppedCallRecord[],
	): Promise<RecordOutcome> {
		const fresh = new Map<string, DroppedCallRecord>();
		for (const d of dropped) {
			if (!fresh.has(d.callDigest)) fresh.set(d.callDigest, d);
		}
		const known = await this.alreadyHeld("dropped_calls", [...fresh.keys()]);

		const unknown = [...fresh.values()].filter((d) => !known.has(d.callDigest));
		const writes = await this.writing();
		const inserted = await this.eachWritten(unknown, writes.dropped);
		return { inserted, duplicates: dropped.length - inserted };
	}

	async recordInnerCalls(
		inner: readonly InnerCallRecord[],
	): Promise<RecordOutcome> {
		const fresh = new Map<string, InnerCallRecord>();
		for (const call of inner) {
			if (!fresh.has(call.digest)) fresh.set(call.digest, call);
		}
		const known = await this.alreadyHeld("inner_calls", [...fresh.keys()]);
		const unknown = [...fresh.values()].filter((c) => !known.has(c.digest));
		const writes = await this.writing();
		const inserted = await this.eachWritten(unknown, writes.inner);
		return { inserted, duplicates: inner.length - inserted };
	}

	async queryInnerCalls(): Promise<InnerCallRecord[]> {
		const rows = await this.db.all<{
			digest: string;
			session_id: string;
			entry_id: string;
			outer_call_id: string;
			timestamp: string;
			name: string;
			via: string;
			status: string;
			duration_ms: number | null;
		}>("SELECT * FROM inner_calls ORDER BY timestamp ASC, digest ASC");
		return rows.map((row) => ({
			digest: row.digest,
			sessionId: row.session_id,
			entryId: row.entry_id,
			outerCallId: row.outer_call_id,
			timestamp: row.timestamp,
			name: row.name,
			via: carrier(row.via),
			status: row.status,
			durationMs: row.duration_ms,
		}));
	}

	async recordDeclarations(
		declarations: readonly DeclarationRecord[],
	): Promise<RecordOutcome> {
		// Keyed on session, entry and tool, so a grown log read again in
		// full inserts nothing it already gave.
		const inserted = await this.inTransactions(declarations, async (chunk) => {
			let written = 0;
			for (const d of chunk) {
				const { changes } = await this.db.run(
					`INSERT OR IGNORE INTO declarations (
							session_id, entry_id, seq, timestamp, tool, change, chars
						) VALUES (?, ?, ?, ?, ?, ?, ?)`,
					[
						d.sessionId,
						d.entryId,
						d.seq,
						d.timestamp,
						d.tool,
						d.change,
						d.chars,
					],
				);
				written += changes;
			}
			return written;
		});
		return { inserted, duplicates: declarations.length - inserted };
	}

	async queryDeclarations(): Promise<DeclarationRecord[]> {
		const rows = await this.db.all<{
			session_id: string;
			entry_id: string;
			seq: number;
			timestamp: string;
			tool: string;
			change: string;
			chars: number;
		}>("SELECT * FROM declarations ORDER BY session_id, timestamp, seq, tool");
		return rows.map((row) => ({
			sessionId: row.session_id,
			entryId: row.entry_id,
			seq: row.seq,
			timestamp: row.timestamp,
			tool: row.tool,
			change: row.change === "removed" ? "removed" : "added",
			chars: row.chars,
		}));
	}

	async queryDropped(): Promise<DroppedCallRecord[]> {
		const rows = await this.db.all<{
			digest: string;
			session_id: string;
			dropped_at_entry_id: string;
			dropped_at_timestamp: string;
		}>("SELECT * FROM dropped_calls ORDER BY dropped_at_timestamp ASC");
		return rows.map((row) => ({
			callDigest: row.digest,
			sessionId: row.session_id,
			droppedAtEntryId: row.dropped_at_entry_id,
			droppedAtTimestamp: row.dropped_at_timestamp,
		}));
	}

	/** Dropped calls asked again after the drop. */
	async regret(scope: CallScope = {}): Promise<RegretReport> {
		return await regret(this.db, scope);
	}

	/** Replay the payback test over compactions already in the ledger. */
	async paybackReplay(): Promise<PaybackReplay> {
		return await paybackReplay(this.db);
	}

	async recordSession(session: SessionRecord): Promise<void> {
		await this.db.run(RECORD_SESSION, [
			session.sessionId,
			session.cwd,
			session.repo,
			session.quest,
			session.firstSeen,
			session.lastSeen,
		]);
	}

	/**
	 * See that the ledger holds a session's role before it is read or
	 * written. A harness from before roles may write the ledger anew
	 * under a store that holds it open, and the new file's sessions
	 * have no such column.
	 */
	private async holdsRoles(): Promise<void> {
		await addColumns(this.db, "sessions", SESSION_COLUMNS);
	}

	async rolesUnread(): Promise<string[]> {
		await this.holdsRoles();
		const rows = await this.db.all<{ session_id: string }>(
			"SELECT session_id FROM sessions WHERE role IS NULL ORDER BY session_id",
		);
		return rows.map((row) => row.session_id);
	}

	async recordRoles(
		started: ReadonlyMap<string, string | null>,
	): Promise<void> {
		// The same statement in either shape: a session's row is a table
		// under its own name in both, and a numbered one numbers itself.
		await this.holdsRoles();
		await this.eachWritten([...started], async ([sessionId, role]) => {
			const { changes } = await this.db.run(
				`INSERT INTO sessions (session_id, role) VALUES (?, ?)
					ON CONFLICT (session_id) DO UPDATE SET role = excluded.role
					WHERE sessions.role IS NULL`,
				[sessionId, role ?? NO_ROLE_KEPT],
			);
			return changes;
		});
	}

	async costBy(
		dimension: CostDimension,
		within?: CostDimension,
	): Promise<CostSlice[]> {
		if (dimension === "role" || within === "role") await this.holdsRoles();
		return await costBy(this.db, dimension, within);
	}

	async hearElsewhere(
		days: readonly DayElsewhere[],
		heardAt: string,
	): Promise<HeardElsewhere> {
		const writes = await daysToWrite(this.db, days);
		const fresh = await this.inTransactions(writes, (chunk) =>
			writeDays(this.db, chunk, heardAt),
		);
		return { said: days.length, fresh, grown: writes.length - fresh };
	}

	async elsewhereTotal(): Promise<ElsewhereTotal> {
		return await elsewhereTotal(this.db);
	}

	async elsewhereBy(dimension: ElsewhereDimension): Promise<CostSlice[]> {
		return await elsewhereBy(this.db, dimension);
	}

	async sessions(): Promise<SessionRecord[]> {
		const rows = await this.db.all<{
			session_id: string;
			cwd: string | null;
			repo: string | null;
			quest: string | null;
			first_seen: string | null;
			last_seen: string | null;
		}>(
			`SELECT session_id, cwd, repo, quest, first_seen, last_seen
			FROM sessions ORDER BY session_id`,
		);
		return rows.map((r) => ({
			sessionId: r.session_id,
			cwd: r.cwd,
			repo: r.repo,
			quest: r.quest,
			firstSeen: r.first_seen,
			lastSeen: r.last_seen,
		}));
	}

	async unreadTop(): Promise<number | undefined> {
		if (!(await this.holdsUnread())) return undefined;
		const rows = await this.db.all<{ top: number | null }>(
			`SELECT max(rowid) AS top FROM ${UNREAD_TABLE}`,
		);
		return rows[0]?.top ?? 0;
	}

	async dropUnread(): Promise<number | undefined> {
		if (!(await this.holdsUnread())) return undefined;
		const free = async (): Promise<number> =>
			(
				await this.db.all<{ freelist_count: number }>("PRAGMA freelist_count")
			)[0]?.freelist_count ?? 0;
		const before = await free();
		// A build that wipes what it frees writes every page of the
		// table once more: off for this one statement, then back to
		// what it read, by name, since a number is read back as on or
		// off alone. Where it read nothing it turns nothing off.
		const wipes = (
			await this.db.all<{ secure_delete: number }>("PRAGMA secure_delete")
		)[0]?.secure_delete;
		const back = wipes === 1 ? "ON" : wipes === 2 ? "FAST" : undefined;
		if (back !== undefined) await this.db.exec("PRAGMA secure_delete = OFF");
		try {
			await this.db.exec(`DROP TABLE ${UNREAD_TABLE}`);
		} finally {
			// A setting that won't go back wipes nothing for this
			// connection's life, and says nothing of the drop.
			if (back !== undefined)
				await this.db
					.exec(`PRAGMA secure_delete = ${back}`)
					.catch(() => undefined);
		}
		return (await free()) - before;
	}

	async shedMarks(): Promise<ShedMarks> {
		return await shedMarks(this.db);
	}

	async pages(): Promise<LedgerPages> {
		const one = async (pragma: string): Promise<number> => {
			const rows = await this.db.all<Record<string, number>>(
				`PRAGMA ${pragma}`,
			);
			return rows[0]?.[pragma] ?? 0;
		};
		return {
			pages: await one("page_count"),
			free: await one("freelist_count"),
			pageBytes: await one("page_size"),
		};
	}

	/** Whether the ledger holds the table older code made. */
	private async holdsUnread(): Promise<boolean> {
		const rows = await this.db.all<{ name: string }>(
			"SELECT name FROM sqlite_master WHERE type = 'table' AND name = ?",
			[UNREAD_TABLE],
		);
		return rows.length > 0;
	}

	async close(): Promise<void> {
		await this.db.close();
	}

	/** Which of these call addresses the table already holds. */
	private async knownCalls(digests: readonly string[]): Promise<Set<string>> {
		return this.alreadyHeld("tool_calls", digests);
	}

	/** Which of these addresses the table already holds. */
	private async known(digests: readonly string[]): Promise<Set<string>> {
		return this.alreadyHeld("turns", digests);
	}

	/**
	 * Which of these digests a table already holds, probed in chunks so a
	 * corpus-sized batch stays inside SQLite's bound-variable ceiling.
	 */
	private async alreadyHeld(
		table: "turns" | "tool_calls" | "dropped_calls" | "inner_calls",
		digests: readonly string[],
	): Promise<Set<string>> {
		const found = new Set<string>();
		for (let i = 0; i < digests.length; i += PROBE_CHUNK) {
			const chunk = digests.slice(i, i + PROBE_CHUNK);
			const holes = chunk.map(() => "?").join(",");
			// The table name is a literal from a two-member union, not
			// caller input, so it cannot carry anything but itself.
			const rows = await this.db.all<{ digest: string }>(
				`SELECT digest FROM ${table} WHERE digest IN (${holes})`,
				chunk,
			);
			for (const r of rows) found.add(r.digest);
		}
		return found;
	}
}

interface CallRow {
	digest: string;
	session_id: string;
	entry_id: string;
	call_id: string;
	timestamp: string;
	name: string;
	args_digest: string;
	path: string | null;
	result_chars: number | null;
	result_digest: string | null;
	is_error: number | null;
	verifier_kind: string | null;
}
