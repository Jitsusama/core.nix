/**
 * What a ledger sheds, so that its file stops growing with every turn
 * ever taken: tool calls, inner calls and dropped calls' marks past
 * thirty days, leaving how many of each tool a day held, and turns
 * past sixty days, rolled to a row a day, session, model, kind and
 * quest with their tokens and cost summed. A session, a rolled row and
 * a day's counts are never shed.
 *
 * It takes no row out of the ledger. Deleting in place rewrote every
 * index page an old row stood on, each page twice, and at home that
 * cost the drive a hundred kilobytes a row. A shedding writes what the
 * ledger keeps into a new file beside it, once and in order: the
 * ledger's own tables as it made them, of the four it sheds the rows
 * young enough to keep, by rowid and with their rowids, then what the
 * old rows leave behind, then the indexes, and last every small table
 * whole.
 *
 * Before the ledger changes, the new file must sum to the same cost
 * over the same turns and pass its own check. It is then put in the
 * ledger's place by the driver's backup, as one transaction of the
 * ledger's, so a session that holds the ledger open reads the new one
 * at its next statement; renamed in, it would leave each such session
 * on the file it had. With that transaction begun and no writer able
 * to follow, the ledger's tables must still be made as they were and
 * hold no row more in the four it sheds. A run ended anywhere before
 * the transaction commits leaves the ledger as it was.
 *
 * A table's mark is moved to the time rows were shed before where it
 * held such rows, and from then a row older than the mark is not
 * written again (shed-guards.sql), whichever log gives it.
 */

import { closeSync, fsyncSync, openSync, rmSync, statSync } from "node:fs";
import { dirname } from "node:path";
import { type Db, openDb, restoreDb } from "../../internal/sqlite/db.ts";
import { sqlFile } from "../../internal/sqlite/sql-file.ts";
import { LOG_BYTES, WAITS_MS } from "./shrink.ts";

const DAY_MS = 86_400_000;

/** How long a tool call, an inner call and a dropped call's mark are kept. */
export const CALLS_KEPT_MS = 30 * DAY_MS;

/** How long a turn is kept as itself, before it is rolled into its day. */
export const TURNS_KEPT_MS = 60 * DAY_MS;

/** How many rowids one chunk of a table covers before the run is asked whether to go on. */
export const PIECE_ROWS = 100_000;

/** How many pages one step puts into the ledger: 64 MiB of 4 KiB pages. */
const STEP_PAGES = 16_384;

/**
 * What the new file's pages are held in until its table is whole, in
 * KiB: 1 GiB, so that the index on a table's digests, which its rows
 * reach in no order, is written once and not at every chunk.
 */
const CACHE_KIB = 1024 * 1024;

/** What the new file is named after the ledger, until it is put in its place. */
const NEXT_SUFFIX = ".shed";

/** Half a cent: two sums of the same cents added in another order differ by far less. */
const HALF_A_CENT = 0.005;

/** Why a run ends where the ledger changed under it. */
const WRITTEN =
	"The ledger was written while its shedding read it, so it is left as it was.";

/** A table a shedding takes rows from. */
export type ShedTableName =
	| "tool_calls"
	| "inner_calls"
	| "dropped_calls"
	| "turns";

/** The times before which rows were shed, where any were. */
export interface ShedMarks {
	/** Tool calls, inner calls and dropped calls' marks. */
	readonly calls?: string;
	/** Turns, which stand rolled into their days. */
	readonly turns?: string;
}

/** How a shedding is run. */
export interface ShedOptions {
	/** The time rows are aged against, in milliseconds. */
	readonly now: number;
	readonly callsKeptMs?: number;
	readonly turnsKeptMs?: number;
	readonly pieceRows?: number;
	/**
	 * Asked at each chunk's end and each index's, what the new file
	 * holds written out to the drive first: a reason ends the run there
	 * with the ledger as it was, and one that takes its time to answer
	 * rests it. Not asked once the new file is being put in, when the
	 * ledger is held against writers.
	 */
	readonly pause?: () => string | undefined | Promise<string | undefined>;
	/**
	 * Asked once, before the ledger changes, with the bytes still to be
	 * written: a reason ends the run there.
	 */
	readonly ahead?: (bytes: number) => string | undefined;
	/** How long a step waits for the ledger's write lock; five seconds unless set. */
	readonly waitsMs?: number;
}

/** What a shedding took from one table. */
export interface ShedTable {
	readonly table: ShedTableName;
	/** Rows taken. */
	readonly shed: number;
}

/** What a shedding did. */
export interface Shed {
	/** The times rows were shed before. */
	readonly before: Required<ShedMarks>;
	/** The tables shed, in order; none where it paused, since nothing was. */
	readonly tables: readonly ShedTable[];
	/** Why it ended with the ledger as it was, where it did. */
	readonly paused?: string;
	/** How long the ledger was held against writers while the new file went in, in milliseconds. */
	readonly heldMs?: number;
}

/** How one table is shed. */
interface Walk {
	readonly table: ShedTableName;
	/** The column a row's age is read from. */
	readonly stamp: string;
	/** The mark its rows are held to. */
	readonly mark: keyof ShedMarks;
	/** What a chunk's old rows leave behind, given its rowids and the time. */
	readonly leaves?: string;
	/** Whether the table holds rolled rows, which are never old. */
	readonly rolls?: true;
}

const sql = (name: string): string =>
	sqlFile(new URL(`./${name}.sql`, import.meta.url));

const WALKS: readonly Walk[] = [
	{
		table: "tool_calls",
		stamp: "timestamp",
		mark: "calls",
		leaves: sql("shed-calls"),
	},
	{
		table: "inner_calls",
		stamp: "timestamp",
		mark: "calls",
		leaves: sql("shed-inner"),
	},
	{ table: "dropped_calls", stamp: "dropped_at_timestamp", mark: "calls" },
	{
		table: "turns",
		stamp: "timestamp",
		mark: "turns",
		leaves: sql("roll-turns"),
		rolls: true,
	},
];

/** The tables a walk writes as it goes, so copied before any walk. */
const WRITTEN_BY_WALKS: readonly string[] = ["calls_shed", "shed_marks"];

/** The times rows of the ledger on `db` were shed before. */
export async function shedMarks(db: Db): Promise<ShedMarks> {
	const rows = await db.all<{ what: string; before: string }>(
		"SELECT what, before FROM shed_marks",
	);
	const marks: { calls?: string; turns?: string } = {};
	for (const { what, before } of rows) {
		if (what === "calls" || what === "turns") marks[what] = before;
	}
	return marks;
}

/**
 * A time that reads as a day and an hour, as a log's own stamps do,
 * as the ledger's statements test it. A row whose time does not (a log
 * entry with none is kept with an empty one) is never old enough to
 * shed: no day could count or roll it, and a guard that turned such
 * rows away would lose every later one.
 */
const DATED_SQL = "GLOB '[12][0-9][0-9][0-9]-[01][0-9]-[0-3][0-9]T*'";

/** Whether a row of `plan`'s table is old enough to shed, its time bound third. */
function taken(plan: Walk, bound = "?3"): string {
	return `${plan.stamp} < ${bound} AND ${plan.stamp} ${DATED_SQL}${
		plan.rolls ? " AND rolled IS NULL" : ""
	}`;
}

/** A name as a statement reads it whatever it holds. */
const quoted = (name: string): string => `"${name.replaceAll('"', '""')}"`;

/** The one figure a pragma answers with. */
async function figure(db: Db, pragma: string): Promise<number> {
	const [row] = await db.all<Record<string, number>>(`PRAGMA ${pragma}`);
	return Object.values(row ?? {})[0] ?? 0;
}

/** A thing the old ledger made, as it made it. */
interface Made {
	readonly type: string;
	readonly name: string;
	readonly sql: string;
}

/** Everything the old ledger made, in the order it made it. */
async function madeIn(db: Db): Promise<Made[]> {
	return await db.all<Made>(
		`SELECT type, name, sql FROM old.sqlite_master
			WHERE sql IS NOT NULL AND name NOT LIKE 'sqlite_%' ORDER BY rowid`,
	);
}

/** The definitions of the old ledger's tables, as one text to compare. */
const tablesOf = (made: readonly Made[]): string =>
	made
		.filter((thing) => thing.type === "table")
		.map((thing) => thing.sql)
		.join("\n");

/**
 * The columns a copy of `table` names, its rowid first where it has
 * one that no column of its own stands for, so each row keeps it.
 */
async function columnsOf(db: Db, table: Made): Promise<string> {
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

/** Copy a table the shedding keeps whole. */
async function copyWhole(db: Db, table: Made): Promise<void> {
	const columns = await columnsOf(db, table);
	const name = quoted(table.name);
	await db.exec(
		`INSERT INTO main.${name} (${columns}) SELECT ${columns} FROM old.${name}`,
	);
}

/** The highest rowid of a table of the old ledger; nothing where it is empty. */
async function topOf(db: Db, table: string): Promise<number | null> {
	const [row] = await db.all<{ top: number | null }>(
		`SELECT MAX(rowid) AS top FROM old.${table}`,
	);
	return row?.top ?? null;
}

/**
 * Write the rows of one shed table that are kept, then what its old
 * rows leave behind, as one transaction of the new file's. Answers
 * with how many rows were old, or with why the run was told to end.
 */
async function copyKept(
	db: Db,
	plan: Walk,
	columns: string,
	before: string,
	options: ShedOptions,
): Promise<number | string> {
	const size = options.pieceRows ?? PIECE_ROWS;
	const [ends] = await db.all<{ lo: number | null }>(
		`SELECT MIN(rowid) AS lo FROM old.${plan.table}`,
	);
	const top = await topOf(db, plan.table);
	if (ends === undefined || ends.lo === null || top === null) return 0;
	const within = "rowid >= ?1 AND rowid <= ?2";
	const old: (readonly [number, number])[] = [];
	let shed = 0;
	await db.exec("BEGIN");
	for (let from = ends.lo; from <= top; from += size) {
		const range = [from, from + size - 1, before];
		const [counted] = await db.all<{ n: number }>(
			`SELECT COUNT(*) AS n FROM old.${plan.table}
				WHERE ${within} AND ${taken(plan)}`,
			range,
		);
		// A time that reads as nothing makes the test null, not false,
		// and such a row is kept.
		await db.run(
			`INSERT INTO main.${plan.table} (${columns})
				SELECT ${columns} FROM old.${plan.table}
				WHERE ${within} AND NOT COALESCE(${taken(plan)}, 0)`,
			range,
		);
		if (counted !== undefined && counted.n > 0) {
			shed += counted.n;
			old.push([from, from + size - 1]);
		}
		const paused = await options.pause?.();
		if (paused !== undefined) return paused;
	}
	if (shed > 0) {
		// The mark moves only where rows went: a run that takes nothing
		// turns no row away.
		await db.run(
			`INSERT INTO shed_marks (what, before) VALUES (?, ?)
				ON CONFLICT (what) DO UPDATE SET before = excluded.before
				WHERE excluded.before > shed_marks.before`,
			[plan.mark, before],
		);
		// After every kept row, a rolled row among them: a day's row
		// then takes the sums in, and a new one stands after them all.
		if (plan.leaves !== undefined) {
			for (const [first, last] of old) {
				await db.run(plan.leaves, [first, last, before]);
				const paused = await options.pause?.();
				if (paused !== undefined) return paused;
			}
		}
	}
	await db.exec("COMMIT");
	return shed;
}

/** The cost and the turns a ledger's turns sum to. */
async function sumOf(
	db: Db,
	of: "main" | "old",
): Promise<{ cost: number; turns: number }> {
	const [row] = await db.all<{ cost: number | null; turns: number }>(
		`SELECT SUM(cost_total) AS cost,
			COALESCE(SUM(COALESCE(rolled, 1)), 0) AS turns FROM ${of}.turns`,
	);
	return { cost: row?.cost ?? 0, turns: row?.turns ?? 0 };
}

/** Throw unless the new file sums as the ledger does and passes its own check. */
async function agree(db: Db): Promise<void> {
	const was = await sumOf(db, "old");
	const is = await sumOf(db, "main");
	if (Math.abs(was.cost - is.cost) >= HALF_A_CENT || was.turns !== is.turns) {
		throw new Error(
			`The ledger's new file sums to ${is.cost} over ${is.turns} turns and the ledger to ${was.cost} over ${was.turns}, so the ledger is left as it was.`,
		);
	}
	const [checked] = await db.all<{ quick_check: string }>(
		"PRAGMA main.quick_check",
	);
	if (checked?.quick_check !== "ok") {
		throw new Error(
			`The ledger's new file fails its own check (${checked?.quick_check ?? "no answer"}), so the ledger is left as it was.`,
		);
	}
}

/** What a new file was built with. */
interface Built {
	readonly tables: ShedTable[];
	/** Each shed table's highest rowid in the old ledger as it was read. */
	readonly tops: Map<ShedTableName, number | null>;
}

/**
 * Write the new file on `db`, the old ledger attached to it as `old`.
 * Answers with what it shed, or with why the run was told to end.
 */
async function build(
	db: Db,
	made: readonly Made[],
	before: Required<ShedMarks>,
	options: ShedOptions,
): Promise<Built | string> {
	const tables = made.filter((thing) => thing.type === "table");
	const shedding = (name: string): boolean =>
		WALKS.some((plan) => plan.table === name);
	for (const table of tables) await db.exec(table.sql);
	for (const table of tables) {
		if (WRITTEN_BY_WALKS.includes(table.name)) await copyWhole(db, table);
	}
	const built: Built = { tables: [], tops: new Map() };
	for (const plan of WALKS) {
		const table = tables.find((thing) => thing.name === plan.table);
		if (table === undefined) continue;
		built.tops.set(plan.table, await topOf(db, plan.table));
		const shed = await copyKept(
			db,
			plan,
			await columnsOf(db, table),
			before[plan.mark],
			options,
		);
		if (typeof shed === "string") return shed;
		built.tables.push({ table: plan.table, shed });
	}
	for (const thing of made) {
		if (thing.type !== "index") continue;
		await db.exec(thing.sql);
		const paused = await options.pause?.();
		if (paused !== undefined) return paused;
	}
	await agree(db);
	// Last, so that what a session wrote there meanwhile, as its own
	// row is, comes too. The guards after them: a kept row is no
	// insert to turn away.
	for (const table of tables) {
		if (WRITTEN_BY_WALKS.includes(table.name) || shedding(table.name)) continue;
		await copyWhole(db, table);
	}
	for (const thing of made) {
		if (thing.type !== "table" && thing.type !== "index") {
			await db.exec(thing.sql);
		}
	}
	return built;
}

/** Whether the old ledger reads otherwise than the new file was built from. */
async function writtenSince(
	db: Db,
	made: readonly Made[],
	built: Built,
): Promise<boolean> {
	if (tablesOf(await madeIn(db)) !== tablesOf(made)) return true;
	for (const [table, top] of built.tops) {
		if ((await topOf(db, table)) !== top) return true;
	}
	return false;
}

/** Remove the new file at `next` and whatever stands beside it. */
function clear(next: string): void {
	for (const suffix of ["", "-journal", "-wal", "-shm"]) {
		rmSync(`${next}${suffix}`, { force: true });
	}
}

/** The moments a shedding at `options.now` keeps calls and turns from. */
function keptFrom(
	options: Pick<ShedOptions, "now" | "callsKeptMs" | "turnsKeptMs">,
): { calls: string; turns: string } {
	return {
		calls: new Date(
			options.now - (options.callsKeptMs ?? CALLS_KEPT_MS),
		).toISOString(),
		turns: new Date(
			options.now - (options.turnsKeptMs ?? TURNS_KEPT_MS),
		).toISOString(),
	};
}

/**
 * How many rows of each table a shedding at `now` would find old enough
 * to take, a rolled row never among them: read before a shedding and
 * after it, the difference is what it took and the rest what it left.
 */
export async function oldRows(
	dbPath: string,
	now: number,
): Promise<Record<ShedTableName, number>> {
	const before = keptFrom({ now });
	const old = { tool_calls: 0, inner_calls: 0, dropped_calls: 0, turns: 0 };
	const db = await openDb(dbPath, { readOnly: true });
	try {
		for (const plan of WALKS) {
			const [row] = await db.all<{ n: number }>(
				`SELECT COUNT(*) AS n FROM ${plan.table} WHERE ${taken(plan, "?")}`,
				[before[plan.mark]],
			);
			old[plan.table] = row?.n ?? 0;
		}
		return old;
	} finally {
		await db.close().catch(() => undefined);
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
 * Shed the ledger at `dbPath` of what is older than it keeps. The file
 * must have been opened by `openTurnStore` at this version, which is
 * what gives it the tables a shedding leaves its counts and marks in.
 * A run that pauses has shed nothing, and the next begins anew.
 */
export async function shedLedger(
	dbPath: string,
	options: ShedOptions,
): Promise<Shed> {
	const before = keptFrom(options);
	const waitsMs = options.waitsMs ?? WAITS_MS;
	const next = `${dbPath}${NEXT_SUFFIX}`;
	const paused = (why: string): Shed => ({ before, tables: [], paused: why });
	// The count of what the drives wrote lags what a process gave them
	// by all the kernel holds unwritten, so each ask is made with the
	// new file written out: a cap read then is read true.
	const asking: ShedOptions = {
		...options,
		pause: async () => {
			settle(next);
			return await options.pause?.();
		},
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
		const made = await madeIn(db);
		const built = await build(db, made, before, asking);
		if (typeof built === "string") return paused(built);
		settle(next);
		// The log and then the file: a backup once committed is folded
		// in whoever asks, so what it costs is weighed before it begins.
		const ahead = options.ahead?.(2 * statSync(next).size);
		if (ahead !== undefined) return paused(ahead);
		let held = false;
		const began = performance.now();
		// Straight through, nothing asked: the ledger is held against
		// writers from its first step, and a session that opens it then
		// waits its five seconds and fails, so it is held no longer than
		// the copy takes.
		const stopped = await restoreDb(dbPath, next, {
			pages: STEP_PAGES,
			waitsMs,
			logBytes: LOG_BYTES,
			between: async () => {
				if (held) return undefined;
				held = true;
				return (await writtenSince(db, made, built)) ? WRITTEN : undefined;
			},
		});
		return stopped === undefined
			? {
					before,
					tables: built.tables,
					heldMs: Math.round(performance.now() - began),
				}
			: paused(stopped);
	} finally {
		await sortsBack?.();
		await db.close().catch(() => undefined);
		clear(next);
		// So that whoever reads the drives next reads the whole run.
		settle(dbPath);
		settle(`${dbPath}-wal`);
	}
}
