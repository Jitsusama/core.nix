/**
 * The ledger's file given back the pages it no longer uses.
 *
 * SQLite frees a dropped table's pages inside the file and keeps the
 * file its size: at home one stood at 15 GB, most of it a table
 * nothing read, dropped days before. Only a rewrite of the whole file
 * takes them away, and that is what this is: SQLite copies the pages
 * in use to a working copy, writes them back through the write-ahead
 * log and cuts the file at their end.
 *
 * It runs on a connection of its own, so the store beside it reads on
 * and a stop reaches this statement alone. It holds the ledger's write
 * lock for as long as it runs, so whoever calls it holds the lease that
 * lets one pass write at a time. The working copy is made in the
 * folder it is told, never where the process keeps its temporary
 * files: a session's are in memory, and a copy of gigabytes would be
 * too.
 */

import { type Db, openDb } from "../../internal/sqlite/db.ts";

/** How a ledger's file is filled, in pages. */
export interface LedgerPages {
	/** The pages the file holds. */
	readonly pages: number;
	/** Those of them that hold nothing, which a shrink gives back. */
	readonly free: number;
	/** The bytes of one page. */
	readonly pageBytes: number;
}

/** What a shrink told to stop says, before it began or part way. */
export const SHRINK_STOPPED = "The ledger's shrink was told to stop.";

/**
 * The most the write-ahead log's file keeps once a writer starts it
 * again from its top. A pass over a long log, or a shrink, writes
 * hundreds of megabytes through it, and without a bound the file kept
 * the most it ever held.
 */
export const LOG_BYTES = 64 * 1024 * 1024;

/** How long a shrink, or a shedding putting its new file in, waits on another connection's lock. */
export const WAITS_MS = 5000;

/**
 * How often a shrink told to stop asks again: a stop that lands
 * between two of the rewrite's own statements reaches neither.
 */
const STOP_AGAIN_MS = 20;

/** How a ledger is shrunk. */
export interface ShrinkOptions {
	/** The folder the working copy is made in: on the ledger's own disk. */
	readonly tempDir: string;
	/** Fired to end the shrink, what it wrote undone. */
	readonly stop?: AbortSignal;
	/** How long it waits on another connection's lock, 5 s unless set. */
	readonly waitsMs?: number;
}

/** What a shrink left. */
export interface Shrunk {
	/**
	 * Whether the write-ahead log was emptied after it. Where a reader
	 * held it back, the ledger's file is cut at the next checkpoint that
	 * passes that reader, and the log at the next write after it.
	 */
	readonly truncated: boolean;
}

/** `text` as SQL says a string. */
function quoted(text: string): string {
	return `'${text.replaceAll("'", "''")}'`;
}

/**
 * Run `statement` on `db`, ended when `stop` fires. The driver's
 * interrupt reaches only a statement that runs, so it is asked again
 * until this one has ended.
 */
async function stoppable(
	db: Db,
	stop: AbortSignal | undefined,
	statement: string,
): Promise<void> {
	if (stop === undefined) return await db.exec(statement);
	let asking: ReturnType<typeof setInterval> | undefined;
	const interrupt = (): void => {
		db.interrupt();
		asking ??= setInterval(() => db.interrupt(), STOP_AGAIN_MS);
	};
	stop.addEventListener("abort", interrupt, { once: true });
	try {
		await db.exec(statement);
	} catch (error) {
		if (stop.aborted) throw new Error(SHRINK_STOPPED, { cause: error });
		throw error;
	} finally {
		stop.removeEventListener("abort", interrupt);
		clearInterval(asking);
	}
}

/**
 * Rewrite the ledger at `dbPath` without its free pages, and empty its
 * write-ahead log. It needs room on the disk of `tempDir` for the
 * pages in use twice over, the working copy and the log, and fails
 * with the file as it was where it can't take the write lock, can't
 * write in `tempDir` or is told to stop.
 */
export async function shrinkLedger(
	dbPath: string,
	options: ShrinkOptions,
): Promise<Shrunk> {
	if (options.stop?.aborted) throw new Error(SHRINK_STOPPED);
	const db = await openDb(dbPath);
	try {
		await db.exec(`PRAGMA busy_timeout = ${options.waitsMs ?? WAITS_MS}`);
		await db.exec(`PRAGMA journal_size_limit = ${LOG_BYTES}`);
		// One setting for the whole process, so it is put back as it was
		// once the rewrite is over: another connection's temporary files
		// go there meanwhile, each gone when its statement ends.
		const before =
			(
				await db.all<{ temp_store_directory: string }>(
					"PRAGMA temp_store_directory",
				)
			)[0]?.temp_store_directory ?? "";
		await db.exec(`PRAGMA temp_store_directory = ${quoted(options.tempDir)}`);
		try {
			await stoppable(db, options.stop, "VACUUM");
		} finally {
			await db
				.exec(`PRAGMA temp_store_directory = ${quoted(before)}`)
				.catch(() => undefined);
		}
		// The rewrite stands whether or not the log empties now: a
		// checkpoint another connection is at leaves it for the next.
		const emptied = await db
			.all<{ busy: number }>("PRAGMA wal_checkpoint(TRUNCATE)")
			.catch(() => []);
		return { truncated: emptied[0]?.busy === 0 };
	} finally {
		// A connection that won't close holds no lock once its statement
		// has ended, and says nothing of the shrink.
		await db.close().catch(() => undefined);
	}
}
