/**
 * What a ledger sheds, so that its file stops growing with every turn
 * ever taken: tool calls, inner calls and dropped calls' marks past
 * thirty days, leaving how many of each tool a day held, and turns
 * past sixty days, rolled to a row a day, session, model, kind and
 * quest with their tokens and cost summed. A session, a rolled row and
 * a day's counts are never shed.
 *
 * It takes no row out of the ledger. A shedding writes what the ledger
 * keeps into a new file beside it, once and in order (rebuild.ts says
 * why, and how the file is put in the ledger's place): the ledger's
 * own tables as it made them, of the four it sheds the rows young
 * enough to keep, by rowid and with their rowids, then what the old
 * rows leave behind, then the indexes, and last every small table
 * whole.
 *
 * Before the ledger changes, the new file must sum to the same cost
 * over the same turns and pass its own check. With the ledger held
 * against writers, its tables must still be made as they were and hold
 * no row more in the four it sheds. A run ended anywhere before the
 * new file is put in leaves the ledger as it was.
 *
 * A table's mark is moved to the time rows were shed before where it
 * held such rows, and from then a row older than the mark is not
 * written again (shed-guards.sql), whichever log gives it.
 *
 * A ledger whose sessions are numbers (numbered.ts) is shed the same
 * way, from the tables its rows stand in. There a dropped call's mark
 * stands on its call's row and goes with the call; only a mark that
 * stands alone is aged by its own time.
 */

import { type Db, openDb } from "../../internal/sqlite/db.ts";
import { sqlFile } from "../../internal/sqlite/sql-file.ts";
import { NUMBERED_SHAPE, onRows, ROWS, shapeOf } from "./numbered.ts";
import {
	agree,
	copiedColumns,
	copyWhole,
	endsOf,
	figure,
	type Made,
	madeIn,
	PIECE_ROWS,
	type RebuildAsks,
	rebuildLedger,
	tablesOf,
	topOf,
} from "./rebuild.ts";

const DAY_MS = 86_400_000;

/** How long a tool call, an inner call and a dropped call's mark are kept. */
export const CALLS_KEPT_MS = 30 * DAY_MS;

/** How long a turn is kept as itself, before it is rolled into its day. */
export const TURNS_KEPT_MS = 60 * DAY_MS;

/** What the new file is named after the ledger, until it is put in its place. */
export const SHED_SUFFIX = ".shed";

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
export interface ShedOptions extends RebuildAsks {
	/** The time rows are aged against, in milliseconds. */
	readonly now: number;
	readonly callsKeptMs?: number;
	readonly turnsKeptMs?: number;
	readonly pieceRows?: number;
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
	/** How often the new file's log was asked to fold into the ledger, where it was put in. */
	readonly folds?: number;
	/** Whether it folded: where not, a reader held the log through every ask. */
	readonly folded?: boolean;
}

/** How one table is shed. */
interface Walk {
	readonly table: ShedTableName;
	/** The table its rows stand in: itself, but in a numbered ledger. */
	readonly rows: string;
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
		rows: "tool_calls",
		stamp: "timestamp",
		mark: "calls",
		leaves: sql("shed-calls"),
	},
	{
		table: "inner_calls",
		rows: "inner_calls",
		stamp: "timestamp",
		mark: "calls",
		leaves: sql("shed-inner"),
	},
	{
		table: "dropped_calls",
		rows: "dropped_calls",
		stamp: "dropped_at_timestamp",
		mark: "calls",
	},
	{
		table: "turns",
		rows: "turns",
		stamp: "timestamp",
		mark: "turns",
		leaves: sql("roll-turns"),
		rolls: true,
	},
];

/**
 * What a chunk's old rows leave behind in a numbered ledger: the same
 * statement over the tables the rows stand in, a turn's session its
 * number, and its text, which a rolled row is named by, read from the
 * session's row.
 */
const numberedLeaves = (leaves: string): string =>
	onRows(leaves)
		.replaceAll("session_id", "session")
		.replace(
			"|| session ||",
			"|| (SELECT session_id FROM old.sessions WHERE id = session) ||",
		);

/** How each table of a numbered ledger is shed. */
const NUMBERED_WALKS: readonly Walk[] = WALKS.map((plan) => ({
	...plan,
	rows: ROWS[plan.table],
	...(plan.leaves === undefined ? {} : { leaves: numberedLeaves(plan.leaves) }),
}));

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
	pause: () => Promise<string | undefined>,
): Promise<number | string> {
	const size = options.pieceRows ?? PIECE_ROWS;
	const ends = await endsOf(db, plan.rows);
	if (ends === undefined) return 0;
	const [lo, top] = ends;
	const within = "rowid >= ?1 AND rowid <= ?2";
	const old: (readonly [number, number])[] = [];
	let shed = 0;
	await db.exec("BEGIN");
	for (let from = lo; from <= top; from += size) {
		const range = [from, from + size - 1, before];
		const [counted] = await db.all<{ n: number }>(
			`SELECT COUNT(*) AS n FROM old.${plan.rows}
				WHERE ${within} AND ${taken(plan)}`,
			range,
		);
		// A time that reads as nothing makes the test null, not false,
		// and such a row is kept.
		await db.run(
			`INSERT INTO main.${plan.rows} (${columns})
				SELECT ${columns} FROM old.${plan.rows}
				WHERE ${within} AND NOT COALESCE(${taken(plan)}, 0)`,
			range,
		);
		if (counted !== undefined && counted.n > 0) {
			shed += counted.n;
			old.push([from, from + size - 1]);
		}
		const paused = await pause();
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
				const paused = await pause();
				if (paused !== undefined) return paused;
			}
		}
	}
	await db.exec("COMMIT");
	return shed;
}

/** What a new file was built with. */
interface Built {
	readonly tables: ShedTable[];
	/** Each shed table's highest rowid in the old ledger as it was read. */
	readonly tops: Map<string, number | null>;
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
	pause: () => Promise<string | undefined>,
): Promise<Built | string> {
	const walks =
		(await shapeOf(db, "old")) === NUMBERED_SHAPE ? NUMBERED_WALKS : WALKS;
	const turns = walks.find((plan) => plan.table === "turns")?.rows ?? "turns";
	const tables = made.filter((thing) => thing.type === "table");
	const shedding = (name: string): boolean =>
		walks.some((plan) => plan.rows === name);
	for (const table of tables) await db.exec(table.sql);
	for (const table of tables) {
		if (WRITTEN_BY_WALKS.includes(table.name)) await copyWhole(db, table);
	}
	const built: Built = { tables: [], tops: new Map() };
	for (const plan of walks) {
		const table = tables.find((thing) => thing.name === plan.rows);
		if (table === undefined) continue;
		built.tops.set(plan.rows, await topOf(db, plan.rows));
		const shed = await copyKept(
			db,
			plan,
			await copiedColumns(db, table),
			before[plan.mark],
			options,
			pause,
		);
		if (typeof shed === "string") return shed;
		built.tables.push({ table: plan.table, shed });
	}
	for (const thing of made) {
		if (thing.type !== "index") continue;
		await db.exec(thing.sql);
		const paused = await pause();
		if (paused !== undefined) return paused;
	}
	const unchecked = await agree(db, turns, turns, pause);
	if (unchecked !== undefined) return unchecked;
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
 * What a row of each table takes in the ledger with its entries in
 * the table's indexes, in bytes: the pages of home's tables and
 * indexes over their rows, as read there on 17 December 2026 before
 * its shedding. An average over every row, the young with the old.
 */
const ROW_BYTES: Readonly<Record<ShedTableName, number>> = {
	turns: 651,
	tool_calls: 462,
	inner_calls: 347,
	dropped_calls: 176,
};

/**
 * The same for a ledger whose sessions are numbers: the pages of a
 * lab's numbered ledger, made to home's counts and widths, over
 * their rows. A dropped call's mark is weighed as a row of its own,
 * which in that ledger each was; one that stands on its call's row
 * takes less.
 */
const NUMBERED_ROW_BYTES: Readonly<Record<ShedTableName, number>> = {
	turns: 400,
	tool_calls: 298,
	inner_calls: 197,
	dropped_calls: 107,
};

/** What a shedding is reckoned to give back. */
export interface GivesBack {
	/** The bytes in all: the free pages, and the old rows by their table's weight. */
	readonly bytes: number;
	/** The bytes of the pages the ledger holds free. */
	readonly free: number;
	/** The rows old enough to take. */
	readonly rows: Readonly<Record<ShedTableName, number>>;
}

/**
 * What a shedding of the ledger at `dbPath` at `now` is reckoned to
 * give back, read and not written: its free pages, and each table's
 * rows old enough to take at what a row of that table takes. It reads
 * low: writing the ledger anew also packs the pages it keeps, which
 * at home gave back about a gigabyte more of four and a half, and
 * nothing here reads how full a page is.
 */
export async function givesBack(
	dbPath: string,
	now: number,
): Promise<GivesBack> {
	const rows = await oldRows(dbPath, now);
	const db = await openDb(dbPath, { readOnly: true });
	try {
		const numbered = (await shapeOf(db, "main")) === NUMBERED_SHAPE;
		const weights = numbered ? NUMBERED_ROW_BYTES : ROW_BYTES;
		const free =
			(await figure(db, "freelist_count")) * (await figure(db, "page_size"));
		let bytes = free;
		for (const plan of WALKS) bytes += rows[plan.table] * weights[plan.table];
		return { bytes, free, rows };
	} finally {
		await db.close().catch(() => undefined);
	}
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
	const rebuilt = await rebuildLedger(
		dbPath,
		SHED_SUFFIX,
		options,
		async (db, pause) => {
			const made = await madeIn(db);
			const built = await build(db, made, before, options, pause);
			if (typeof built === "string") return built;
			return {
				built,
				writtenSince: async () =>
					(await writtenSince(db, made, built)) ? WRITTEN : undefined,
			};
		},
	);
	return "paused" in rebuilt
		? { before, tables: [], paused: rebuilt.paused }
		: {
				before,
				tables: rebuilt.built.tables,
				heldMs: rebuilt.heldMs,
				folds: rebuilt.folds,
				folded: rebuilt.folded,
			};
}
