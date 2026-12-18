/**
 * Writing a ledger anew into a file beside it and putting that file in
 * the ledger's place: what a shedding (shed.ts) and a change of the
 * ledger's shape (number.ts) share.
 *
 * Nothing is changed in place. Changing or deleting a row where it
 * stands rewrote every index page it stood on, each page twice, and at
 * home that cost the drive a hundred kilobytes a row. The new file is
 * written once and in order, with no journal, by whoever builds it.
 *
 * Before the ledger changes, what was built must sum to the same cost
 * over the same turns and pass its own check. It is then put in the
 * ledger's place by the driver's backup, as one transaction of the
 * ledger's, so a session that holds the ledger open reads the new one
 * at its next statement; renamed in, it would leave each such session
 * on the file it had. With that transaction begun and no writer able
 * to follow, the builder is asked whether the ledger still reads as it
 * was built from. What a builder here can tell is a table made
 * otherwise and a row more in a table it walked. It can't tell a row
 * changed where it lay, as a fact filled or a mark put on a call's own
 * row, or a row written to a table copied whole after its copy: the
 * keepers' lease is what keeps those writers off, so a run that holds
 * no lease can lose such a write. A run ended anywhere before the
 * transaction commits leaves the ledger as it was.
 */

import { closeSync, fsyncSync, openSync, rmSync, statSync } from "node:fs";
import { dirname } from "node:path";
import { type Db, openDb, restoreDb } from "../../internal/sqlite/db.ts";
import { LOG_BYTES, WAITS_MS } from "./shrink.ts";

/** How many rowids one chunk of a table covers before the run is asked whether to go on. */
export const PIECE_ROWS = 100_000;

/**
 * How often at most the new file's log is asked to fold into the
 * ledger: a minute of asks at the five seconds each waits.
 */
export const FOLD_ASKS = 12;

/** How many pages one step puts into the ledger: 64 MiB of 4 KiB pages. */
const STEP_PAGES = 16_384;

/**
 * What the new file's pages are held in until its table is whole, in
 * KiB: 1 GiB, so that the index on a table's digests, which its rows
 * reach in no order, is written once and not at every chunk.
 */
const CACHE_KIB = 1024 * 1024;

/** Half a cent: two sums of the same cents added in another order differ by far less. */
const HALF_A_CENT = 0.005;

/** What a run that writes the ledger anew is asked as it goes. */
export interface RebuildAsks {
	/**
	 * Asked at each chunk's end and each index's, between the reads of
	 * the new file's check and once after it, what the new file holds
	 * written out to the drive first: a reason ends the run there with
	 * the ledger as it was, and one that takes its time to answer rests
	 * it. The check of a ledger of gigabytes takes minutes in which the
	 * machine's other writes count against a cap too. Not asked once
	 * the new file is being put in, when the ledger is held against
	 * writers.
	 */
	readonly pause?: () => string | undefined | Promise<string | undefined>;
	/**
	 * Asked once, before the ledger changes, with the new file's bytes:
	 * a reason ends the run there. What putting that file in costs the
	 * drives is the asker's to weigh: its log and then the file at the
	 * least, and at home on 17 December 2026 four times the file.
	 */
	readonly ahead?: (bytes: number) => string | undefined;
	/**
	 * Asked last, with the ledger held against writers and still as it
	 * was: a reason ends the run there, as where the asker has lost
	 * what kept other writers off.
	 */
	readonly last?: () => string | undefined;
	/** How long a step waits for the ledger's write lock; five seconds unless set. */
	readonly waitsMs?: number;
	/** How often at most the log is asked to fold in; {@link FOLD_ASKS} unless set. */
	readonly folds?: number;
}

/** What a builder wrote into the new file. */
export interface Written<T> {
	readonly built: T;
	/**
	 * Asked with the ledger held against writers: why the run ends
	 * there, where the old ledger now reads otherwise than the new file
	 * was built from.
	 */
	readonly writtenSince: () => Promise<string | undefined>;
}

/** What putting the new file in the ledger's place took. */
export interface Put {
	/** How long the ledger was held against writers while the new file went in, in milliseconds. */
	readonly heldMs: number;
	/** How often the new file's log was asked to fold into the ledger. */
	readonly folds: number;
	/**
	 * Whether it folded. Where it did not, the ledger reads as the
	 * new file and a reader held its log through every ask.
	 */
	readonly folded: boolean;
}

/** What a put-in took, where the run got as far as one. */
export type PutIfAny = Partial<Put>;

/** How a run that writes the ledger anew ended. */
export type Rebuilt<T> =
	| ({ readonly built: T } & Put)
	| { readonly paused: string };

/** A name as a statement reads it whatever it holds. */
export const quoted = (name: string): string =>
	`"${name.replaceAll('"', '""')}"`;

/** The one figure a pragma answers with. */
export async function figure(db: Db, pragma: string): Promise<number> {
	const [row] = await db.all<Record<string, number>>(`PRAGMA ${pragma}`);
	return Object.values(row ?? {})[0] ?? 0;
}

/** A thing the old ledger made, as it made it. */
export interface Made {
	readonly type: string;
	readonly name: string;
	readonly sql: string;
}

/** Everything the ledger attached as `of` made, in the order it made it. */
export async function madeIn(
	db: Db,
	of: "old" | "main" = "old",
): Promise<Made[]> {
	return await db.all<Made>(
		`SELECT type, name, sql FROM ${of}.sqlite_master
			WHERE sql IS NOT NULL AND name NOT LIKE 'sqlite_%' ORDER BY rowid`,
	);
}

/** The definitions of a ledger's tables, as one text to compare. */
export const tablesOf = (made: readonly Made[]): string =>
	made
		.filter((thing) => thing.type === "table")
		.map((thing) => thing.sql)
		.join("\n");

/**
 * The columns a copy of `table` names, its rowid first where it has
 * one that no column of its own stands for, so each row keeps it.
 */
export async function copiedColumns(db: Db, table: Made): Promise<string> {
	const columns = await db.all<{ name: string; type: string; pk: number }>(
		`PRAGMA old.table_info(${quoted(table.name)})`,
	);
	const keys = columns.filter((column) => column.pk > 0);
	const stoodFor =
		keys.length === 1 && keys[0]?.type.toUpperCase() === "INTEGER";
	const names = columns.map((column) => quoted(column.name));
	const rowless = /WITHOUT\s+ROWID/i.test(table.sql);
	return (stoodFor || rowless ? names : ["rowid", ...names]).join(", ");
}

/** Copy a table the new file keeps whole. */
export async function copyWhole(db: Db, table: Made): Promise<void> {
	const columns = await copiedColumns(db, table);
	const name = quoted(table.name);
	await db.exec(
		`INSERT INTO main.${name} (${columns}) SELECT ${columns} FROM old.${name}`,
	);
}

/**
 * The lowest and highest rowid of a table of the old ledger; nothing
 * where it is empty. Each end is asked by itself, which SQLite answers
 * with one seek: asked in one statement they cost a walk of the whole
 * table, and the highest is read while the ledger is held.
 */
export async function endsOf(
	db: Db,
	table: string,
): Promise<readonly [number, number] | undefined> {
	const [row] = await db.all<{ lo: number | null; top: number | null }>(
		`SELECT (SELECT MIN(rowid) FROM old.${table}) AS lo,
			(SELECT MAX(rowid) FROM old.${table}) AS top`,
	);
	return row === undefined || row.lo === null || row.top === null
		? undefined
		: [row.lo, row.top];
}

/** The highest rowid of a table of the old ledger; nothing where it is empty. */
export async function topOf(db: Db, table: string): Promise<number | null> {
	return (await endsOf(db, table))?.[1] ?? null;
}

/** The cost and the turns a table of turns sums to. */
async function sumOf(
	db: Db,
	turns: string,
): Promise<{ cost: number; turns: number }> {
	const [row] = await db.all<{ cost: number | null; turns: number }>(
		`SELECT SUM(cost_total) AS cost,
			COALESCE(SUM(COALESCE(rolled, 1)), 0) AS turns FROM ${turns}`,
	);
	return { cost: row?.cost ?? 0, turns: row?.turns ?? 0 };
}

/**
 * Throw unless the new file's turns, in the table `is`, sum as the
 * ledger's in the table `was` do, and the new file passes its own
 * check. `pause` is asked between its three reads, and its reason is
 * the answer: the run ends there with the check not made.
 */
export async function agree(
	db: Db,
	is: string,
	was: string,
	pause: () => Promise<string | undefined> = async () => undefined,
): Promise<string | undefined> {
	const old = await sumOf(db, `old.${was}`);
	const rested = await pause();
	if (rested !== undefined) return rested;
	const made = await sumOf(db, `main.${is}`);
	if (
		Math.abs(old.cost - made.cost) >= HALF_A_CENT ||
		old.turns !== made.turns
	) {
		throw new Error(
			`The ledger's new file sums to ${made.cost} over ${made.turns} turns and the ledger to ${old.cost} over ${old.turns}, so the ledger is left as it was.`,
		);
	}
	const paused = await pause();
	if (paused !== undefined) return paused;
	const [checked] = await db.all<{ quick_check: string }>(
		"PRAGMA main.quick_check",
	);
	if (checked?.quick_check !== "ok") {
		throw new Error(
			`The ledger's new file fails its own check (${checked?.quick_check ?? "no answer"}), so the ledger is left as it was.`,
		);
	}
	return undefined;
}

/** Remove the new file at `next` and whatever stands beside it. */
function clear(next: string): void {
	for (const suffix of ["", "-journal", "-wal", "-shm"]) {
		rmSync(`${next}${suffix}`, { force: true });
	}
}

/**
 * Have the kernel write out what the file at `path` holds unwritten,
 * so that what the drives are then read to have written is no less
 * than what the run gave them; nothing where no such file stands.
 */
function settle(path: string): void {
	let fd: number;
	try {
		fd = openSync(path, "r");
	} catch {
		// No such file yet, or none any more: nothing of it is unwritten.
		return;
	}
	try {
		fsyncSync(fd);
	} finally {
		closeSync(fd);
	}
}

/**
 * Have this process's sort files go into `dir` until the answer is
 * called: beside the ledger, on its drive and in the room the run
 * asked for. One setting for the whole process, so it is put back.
 */
async function sortsIn(db: Db, dir: string): Promise<() => Promise<void>> {
	const [was] = await db.all<{ temp_store_directory: string }>(
		"PRAGMA temp_store_directory",
	);
	const put = (to: string): Promise<void> =>
		db.exec(`PRAGMA temp_store_directory = '${to.replaceAll("'", "''")}'`);
	await put(dir);
	return async () => {
		await put(was?.temp_store_directory ?? "").catch(() => undefined);
	};
}

/**
 * Write the ledger at `dbPath` anew: `write` builds the new file, named
 * after the ledger with `suffix`, on a connection the old ledger is
 * attached to as `old`, and it is then put in the ledger's place. A run
 * that pauses has changed nothing, and the next begins anew.
 */
export async function rebuildLedger<T>(
	dbPath: string,
	suffix: string,
	asks: RebuildAsks,
	write: (
		db: Db,
		pause: () => Promise<string | undefined>,
	) => Promise<Written<T> | string>,
): Promise<Rebuilt<T>> {
	const waitsMs = asks.waitsMs ?? WAITS_MS;
	const next = `${dbPath}${suffix}`;
	// The count of what the drives wrote lags what a process gave them
	// by all the kernel holds unwritten, so each ask is made with the
	// new file written out: a cap read then is read true.
	const pause = async (): Promise<string | undefined> => {
		settle(next);
		return await asks.pause?.();
	};
	// One a killed run left: nothing reads it.
	clear(next);
	const db = await openDb(next);
	let sortsBack: (() => Promise<void>) | undefined;
	try {
		// Nothing reads the new file until it is whole, so it keeps no
		// journal and waits for no disk: each page is written once.
		await db.exec("PRAGMA journal_mode = OFF");
		await db.exec("PRAGMA synchronous = OFF");
		await db.exec(`PRAGMA cache_size = -${CACHE_KIB}`);
		await db.exec(`PRAGMA busy_timeout = ${waitsMs}`);
		sortsBack = await sortsIn(db, dirname(dbPath));
		await db.run("ATTACH DATABASE ? AS old", [dbPath]);
		// The backup copies pages, so theirs must be the ledger's size.
		await db.exec(
			`PRAGMA main.page_size = ${await figure(db, "old.page_size")}`,
		);
		await db.exec(
			`PRAGMA main.user_version = ${await figure(db, "old.user_version")}`,
		);
		const written = await write(db, pause);
		if (typeof written === "string") return { paused: written };
		// Once more with the new file whole and checked: the last moment
		// a reason leaves the ledger as it was.
		const stopped = await pause();
		if (stopped !== undefined) return { paused: stopped };
		// A backup once committed is folded in whoever asks, so what it
		// costs is weighed before it begins.
		const ahead = asks.ahead?.(statSync(next).size);
		if (ahead !== undefined) return { paused: ahead };
		let held = false;
		const began = performance.now();
		// Straight through, nothing asked: the ledger is held against
		// writers from its first step, and a session that opens it then
		// waits its five seconds and fails, so it is held no longer than
		// the copy takes.
		const put = await restoreDb(dbPath, next, {
			pages: STEP_PAGES,
			waitsMs,
			logBytes: LOG_BYTES,
			folds: asks.folds ?? FOLD_ASKS,
			between: async () => {
				if (held) return undefined;
				held = true;
				return (await written.writtenSince()) ?? asks.last?.();
			},
		});
		return put.left === undefined
			? {
					built: written.built,
					heldMs: Math.round(performance.now() - began),
					folds: put.folds,
					folded: put.folded,
				}
			: { paused: put.left };
	} finally {
		await sortsBack?.();
		await db.close().catch(() => undefined);
		clear(next);
		// So that whoever reads the drives next reads the whole run.
		settle(dbPath);
		settle(`${dbPath}-wal`);
	}
}
