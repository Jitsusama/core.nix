/**
 * What a ledger sheds, so that its file stops growing with every turn
 * ever taken: tool calls, inner calls and dropped calls' marks past
 * thirty days, leaving how many of each tool a day held, and turns
 * past sixty days, rolled to a row a day, session, model, kind and
 * quest with their tokens and cost summed. A session, a rolled row and
 * a day's counts are never shed.
 *
 * It walks each table from its lowest rowid, which is the order rows
 * came in, a piece of so many rows at a time. Each piece is read,
 * handed to `capture`, and only then taken in one transaction of its
 * own with what it leaves behind, so the write lock is held for one
 * piece and a writer waiting its five seconds gets in between two. A
 * walk ends at the first piece that holds only rows young enough to
 * keep: a row out of time's order behind it waits until the rows
 * before it are old too.
 *
 * Before a table's first piece its mark is moved to the time rows are
 * shed before, and from then a row older than the mark is not written
 * again (shed-guards.sql), whichever log gives it.
 *
 * On a connection of its own, as a shrink is, so the session's own
 * reads go on beside it.
 */

import { type Db, openDb } from "../../internal/sqlite/db.ts";
import { sqlFile } from "../../internal/sqlite/sql-file.ts";
import { LOG_BYTES, WAITS_MS } from "./shrink.ts";

const DAY_MS = 86_400_000;

/** How long a tool call, an inner call and a dropped call's mark are kept. */
export const CALLS_KEPT_MS = 30 * DAY_MS;

/** How long a turn is kept as itself, before it is rolled into its day. */
export const TURNS_KEPT_MS = 60 * DAY_MS;

/** How many rows one piece reads and takes, in one transaction. */
export const PIECE_ROWS = 2000;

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
	 * Given each piece's rows before they are taken. What it throws ends
	 * the run with those rows kept.
	 */
	readonly capture?: (
		table: ShedTableName,
		rows: readonly Readonly<Record<string, unknown>>[],
	) => void | Promise<void>;
	/**
	 * Asked at each piece's end, the ledger let go: a reason pauses the
	 * run there, and one that takes its time to answer rests it.
	 */
	readonly pause?: () => string | undefined | Promise<string | undefined>;
	/** The clock a piece's hold of the ledger is timed by. */
	readonly clock?: () => number;
	/** How long a piece waits for the write lock; five seconds unless set. */
	readonly waitsMs?: number;
}

/** What a shedding took from one table. */
export interface ShedTable {
	readonly table: ShedTableName;
	/** Rows taken. */
	readonly shed: number;
	readonly pieces: number;
	/** How long the pieces held the write lock, in all and at the longest. */
	readonly lockMs: number;
	readonly longestMs: number;
	/** Whether the walk reached rows young enough to keep, or the table's end. */
	readonly whole: boolean;
}

/** What a shedding did. */
export interface Shed {
	/** The times rows were shed before. */
	readonly before: Required<ShedMarks>;
	/** The tables walked, in order; those after a pause are not among them. */
	readonly tables: readonly ShedTable[];
	/** Why it paused, where it did. */
	readonly paused?: string;
}

/** How one table is walked. */
interface Walk {
	readonly table: ShedTableName;
	/** The column a row's age is read from. */
	readonly stamp: string;
	/** The mark its rows are held to. */
	readonly mark: keyof ShedMarks;
	/** What a piece leaves behind, given its rowids and the time. */
	readonly leaves?: string;
	/** Whether the table holds rolled rows, which a walk never takes. */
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
 * A time that reads as a day and an hour, as a log's own stamps do. A
 * row whose time does not (a log entry with none is kept with an empty
 * one) is never old enough to shed: no day could count or roll it, and
 * a guard that turned such rows away would lose every later one.
 */
const DATED = /^[12]\d{3}-[01]\d-[0-3]\dT/;
/** {@link DATED} as the ledger's own statements test it. */
const DATED_SQL = "GLOB '[12][0-9][0-9][0-9]-[01][0-9]-[0-3][0-9]T*'";

/** A row as a piece read it. */
type Row = Readonly<Record<string, unknown>> & { readonly shed_rowid: number };

/** Walk one table, taking its rows older than `before`. */
async function walk(
	db: Db,
	plan: Walk,
	before: string,
	options: ShedOptions,
): Promise<ShedTable & { paused?: string }> {
	const clock = options.clock ?? Date.now;
	const size = options.pieceRows ?? PIECE_ROWS;
	const taken = `rowid >= ? AND rowid <= ? AND ${plan.stamp} < ?
		AND ${plan.stamp} ${DATED_SQL}${plan.rolls ? " AND rolled IS NULL" : ""}`;
	const told = { shed: 0, pieces: 0, lockMs: 0, longestMs: 0 };
	for (let from = 0; ; ) {
		const rows = await db.all<Row>(
			`SELECT rowid AS shed_rowid, * FROM ${plan.table}
				WHERE rowid >= ? ORDER BY rowid LIMIT ?`,
			[from, size],
		);
		const last = rows.at(-1);
		if (last === undefined) break;
		const first = rows[0]?.shed_rowid ?? from;
		from = last.shed_rowid + 1;
		const real = plan.rolls ? rows.filter((row) => row.rolled === null) : rows;
		const old = real.filter((row) => {
			const stamp = String(row[plan.stamp]);
			return stamp < before && DATED.test(stamp);
		});
		if (old.length === 0) {
			// Only rows to keep: the walk's end. A piece of rolled rows
			// alone is walked past, since turns written since stand after.
			if (real.length > 0) break;
			continue;
		}
		await options.capture?.(plan.table, old);
		await db.exec("BEGIN IMMEDIATE");
		// From here, not from before the wait for it: what is told is how
		// long a writer was kept out, not how long this one was.
		const began = clock();
		try {
			const range = [first, last.shed_rowid, before];
			// The mark moves with the first rows it speaks for and never
			// before them: a run that takes nothing turns no row away.
			await db.run(
				`INSERT INTO shed_marks (what, before) VALUES (?, ?)
					ON CONFLICT (what) DO UPDATE SET before = excluded.before
					WHERE excluded.before > shed_marks.before`,
				[plan.mark, before],
			);
			if (plan.leaves !== undefined) await db.run(plan.leaves, range);
			const { changes } = await db.run(
				`DELETE FROM ${plan.table} WHERE ${taken}`,
				range,
			);
			await db.exec("COMMIT");
			told.shed += changes;
		} catch (error) {
			await db.exec("ROLLBACK").catch(() => undefined);
			throw error;
		}
		const held = clock() - began;
		told.pieces += 1;
		told.lockMs += held;
		told.longestMs = Math.max(told.longestMs, held);
		const paused = await options.pause?.();
		if (paused !== undefined) {
			return { table: plan.table, ...told, whole: false, paused };
		}
	}
	return { table: plan.table, ...told, whole: true };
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
				`SELECT COUNT(*) AS n FROM ${plan.table}
					WHERE ${plan.stamp} < ? AND ${plan.stamp} ${DATED_SQL}${
						plan.rolls ? " AND rolled IS NULL" : ""
					}`,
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
 * Shed the ledger at `dbPath` of what is older than it keeps. The file
 * must have been opened by `openTurnStore` at this version, which is
 * what gives it the tables a shedding leaves its counts and marks in.
 * A pause leaves the rest for the next run, which begins where rows
 * still stand.
 */
export async function shedLedger(
	dbPath: string,
	options: ShedOptions,
): Promise<Shed> {
	const before = keptFrom(options);
	const db = await openDb(dbPath);
	try {
		await db.exec(`PRAGMA busy_timeout = ${options.waitsMs ?? WAITS_MS}`);
		await db.exec(`PRAGMA journal_size_limit = ${LOG_BYTES}`);
		const tables: ShedTable[] = [];
		for (const plan of WALKS) {
			const { paused, ...table } = await walk(
				db,
				plan,
				before[plan.mark],
				options,
			);
			tables.push(table);
			if (paused !== undefined) return { before, tables, paused };
		}
		return { before, tables };
	} finally {
		await db.close().catch(() => undefined);
	}
}
