/**
 * Thin promise wrapper over the callback-based sqlite3
 * driver, shared by the local structured stores (memory,
 * observability). sqlite3 is a native module, so it is
 * lazy-imported on first open; callers speak promises and
 * never touch the driver directly.
 */

/** Minimal shape of the sqlite3 Database we depend on. */
interface Sqlite3Database {
	run(
		sql: string,
		params: readonly unknown[],
		cb: (this: { changes: number }, err: Error | null) => void,
	): void;
	all(
		sql: string,
		params: readonly unknown[],
		cb: (err: Error | null, rows: unknown[]) => void,
	): void;
	exec(sql: string, cb: (err: Error | null) => void): void;
	close(cb: (err: Error | null) => void): void;
	interrupt(): void;
}

/** Minimal shape of the driver's copy of one database into another. */
interface Sqlite3Backup {
	step(pages: number, cb: (err: Error | null) => void): void;
	finish(cb: (err: Error | null) => void): void;
	readonly completed: boolean;
	readonly failed: boolean;
}

/** A driver's database that can put another in its place. */
interface BackedUp extends Sqlite3Database {
	backup(
		filename: string,
		destName: string,
		sourceName: string,
		filenameIsDest: boolean,
		cb: (err: Error | null) => void,
	): Sqlite3Backup;
}

/** Whether the driver's database can put another in its place, which its typings don't say. */
function backsUp(database: Sqlite3Database): database is BackedUp {
	return "backup" in database && typeof database.backup === "function";
}

/** What a statement did to the table it ran against. */
export interface RunResult {
	/** Rows the statement inserted, updated or deleted. */
	readonly changes: number;
}

/** A promise-speaking handle to a SQLite database. */
export interface Db {
	run(sql: string, params?: readonly unknown[]): Promise<RunResult>;
	all<T>(sql: string, params?: readonly unknown[]): Promise<T[]>;
	exec(sql: string): Promise<void>;
	/**
	 * Have the statement this connection runs now end on an error,
	 * what it wrote undone. It does nothing where none runs.
	 */
	interrupt(): void;
	close(): Promise<void>;
}

/** How a database is opened. */
export interface OpenOptions {
	/**
	 * Open without write access, and without creating the file. Every
	 * statement that would change it fails in the driver.
	 */
	readonly readOnly?: boolean;
	/**
	 * Open as a file nothing changes while it is read: without write
	 * access, taking no lock and making no file beside it.
	 */
	readonly immutable?: boolean;
}

/**
 * The address of the file at `path` as one nothing changes: each
 * step of the path written so that no character of it reads as the
 * address's own.
 */
function unchanging(path: string): string {
	const steps = path.split("/").map(encodeURIComponent).join("/");
	return `file:${steps}?immutable=1`;
}

/** Open the driver's own database at the given path. */
async function driverOpen(
	dbPath: string,
	options: OpenOptions,
): Promise<Sqlite3Database> {
	const sqlite3 = await import("sqlite3");
	return await new Promise((resolve, reject) => {
		// The driver's own default is read-write, create and full mutex;
		// read-only swaps the first two and keeps the third. A file
		// nothing changes is named as an address that says so, which
		// the driver reads only where it is told the name is one.
		const access =
			options.readOnly || options.immutable
				? sqlite3.default.OPEN_READONLY
				: sqlite3.default.OPEN_READWRITE | sqlite3.default.OPEN_CREATE;
		const named = options.immutable ? sqlite3.default.OPEN_URI : 0;
		const mode = access | named | sqlite3.default.OPEN_FULLMUTEX;
		const name = options.immutable ? unchanging(dbPath) : dbPath;
		// The driver reports a failed open through this callback and
		// nowhere else, so a missing read-only file would otherwise
		// surface as a confusing error on the first statement.
		const opened: Sqlite3Database = new sqlite3.default.Database(
			name,
			mode,
			(err) => (err ? reject(err) : resolve(opened)),
		);
	});
}

/** The promise-speaking handle to a database the driver opened. */
function handle(database: Sqlite3Database): Db {
	return {
		run: (sql, params = []) =>
			new Promise((resolve, reject) => {
				database.run(sql, params, function (err) {
					if (err) reject(err);
					else resolve({ changes: this.changes });
				});
			}),
		all: <T>(sql: string, params: readonly unknown[] = []) =>
			new Promise<T[]>((resolve, reject) => {
				database.all(sql, params, (err, rows) =>
					err ? reject(err) : resolve(rows as T[]),
				);
			}),
		exec: (sql) =>
			new Promise((resolve, reject) => {
				database.exec(sql, (err) => (err ? reject(err) : resolve()));
			}),
		interrupt: () => database.interrupt(),
		close: () =>
			new Promise((resolve, reject) => {
				database.close((err) => (err ? reject(err) : resolve()));
			}),
	};
}

/** Open a SQLite database at the given path (`:memory:` for tests). */
export async function openDb(
	dbPath: string,
	options: OpenOptions = {},
): Promise<Db> {
	return handle(await driverOpen(dbPath, options));
}

/** How one database is put in another's place. */
export interface RestoreOptions {
	/** Pages a step, after a first step of one page. */
	readonly pages: number;
	/** How long a step waits for the database's write lock, in milliseconds. */
	readonly waitsMs: number;
	/** What the log is cut back to once it is folded in, in bytes. */
	readonly logBytes: number;
	/**
	 * Asked after each step but the last: a reason ends the restore
	 * there, the database as it was.
	 */
	readonly between?: () => Promise<string | undefined>;
}

/**
 * Put the database in the file at `from` in the place of the one at
 * `dbPath`, by the driver's own backup, as one transaction of that
 * database's: every connection that holds it open reads the new one
 * at its next statement, and a restore ended before its last step
 * leaves the old. Answers with the reason `between` gave, where it
 * gave one. The log is then folded into the file, which cuts the file
 * to its new size; where a reader holds the log, a later writer's
 * checkpoint does.
 */
export async function restoreDb(
	dbPath: string,
	from: string,
	options: RestoreOptions,
): Promise<string | undefined> {
	const database = await driverOpen(dbPath, {});
	const db = handle(database);
	try {
		if (!backsUp(database)) {
			throw new Error("This driver puts no database in another's place.");
		}
		await db.exec(`PRAGMA busy_timeout = ${options.waitsMs}`);
		await db.exec(`PRAGMA journal_size_limit = ${options.logBytes}`);
		const backup: Sqlite3Backup = await new Promise((resolve, reject) => {
			const begun: Sqlite3Backup = database.backup(
				from,
				"main",
				"main",
				false,
				(err) => (err ? reject(err) : resolve(begun)),
			);
		});
		const step = (pages: number): Promise<void> =>
			new Promise((resolve, reject) => {
				backup.step(pages, (err) => (err ? reject(err) : resolve()));
			});
		let reason: string | undefined;
		try {
			// One page first: it takes the database's write lock, so what
			// `between` then reads of the database no writer changes after.
			for (let pages = 1; ; pages = options.pages) {
				await step(pages);
				if (backup.completed) break;
				if (backup.failed) {
					throw new Error(`The copy of ${from} into ${dbPath} failed.`);
				}
				reason = await options.between?.();
				if (reason !== undefined) break;
			}
		} finally {
			// Ended before its last step, this undoes what the steps wrote.
			await new Promise<void>((resolve) => {
				backup.finish(() => resolve());
			});
		}
		// After a restore ended early too: the steps it undid stand in the
		// log until it is cut.
		await db.all("PRAGMA wal_checkpoint(TRUNCATE)").catch(() => undefined);
		return reason;
	} finally {
		await db.close().catch(() => undefined);
	}
}
