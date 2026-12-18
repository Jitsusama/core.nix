/**
 * The one change of a ledger's shape: from the shape it was first made
 * in to the one that keeps its sessions as numbers (numbered.ts), and
 * back. It is run by hand, once, by a command (the spend extension's
 * number.ts): no session, start or timer runs it, and opening a ledger
 * never changes its shape.
 *
 * No row is changed where it stands. The ledger is written anew into a
 * file beside it, each row once and in its new shape, and that file is
 * put in the ledger's place (rebuild.ts says how, and why not in
 * place). No row is shed and none is lost: a session's id stands once,
 * in its session's row, which is made where a row names a session the
 * ledger had none for; a dropped call's mark stands on its call's row
 * where the ledger holds the call under the same session, and in a row
 * of its own where it does not.
 *
 * Before the ledger changes, the new file must sum to the same cost
 * over the same turns, hold as many tool calls, inner calls and
 * dropped marks, and pass its own check. With the ledger held against
 * writers, its tables must still be made as they were and the four
 * large ones hold no row more. A run ended anywhere before the new
 * file is put in leaves the ledger as it was.
 *
 * The way back is the same road the other way: every row of a numbered
 * ledger is written into a new file in the first shape, under the same
 * checks. A session's row made for want of one stays.
 */

import type { Db } from "../../internal/sqlite/db.ts";
import { sqlFile } from "../../internal/sqlite/sql-file.ts";
import {
	type Column,
	columnsIn,
	FIRST_SHAPE,
	makeOldNames,
	NUMBERED_SHAPE,
	ROWS,
	shapeOf,
	turnRowsTable,
} from "./numbered.ts";
import {
	agree,
	copyWhole,
	endsOf,
	type Made,
	madeIn,
	PIECE_ROWS,
	type RebuildAsks,
	rebuildLedger,
	tablesOf,
	topOf,
} from "./rebuild.ts";
import {
	addColumns,
	firstGuardsAndViews,
	firstTables,
	NUMBERED_AS,
	SESSION_COLUMNS,
} from "./shape.ts";

/** What the new file is named after the ledger, until it is put in its place. */
export const NUMBERED_SUFFIX = ".numbered";

/** Why a run ends where the ledger changed under it. */
const WRITTEN =
	"The ledger was written while its rows were read into their new shape, so it is left as it was.";

/** The statements of a `.sql` file that holds several, a blank line between them. */
const statements = (name: string): string[] =>
	sqlFile(new URL(`./${name}.sql`, import.meta.url))
		.split(/;\n\n/)
		.filter((each) => each.trim() !== "");

const [CALLS_FORWARD = "", INNER_FORWARD = "", ALONE_FORWARD = ""] =
	statements("number-forward");
const [CALLS_BACK = "", MARKS_BACK = "", INNER_BACK = "", ALONE_BACK = ""] =
	statements("number-back");
const NUMBERED_TABLES = sqlFile(
	new URL("./numbered-tables.sql", import.meta.url),
);
const NUMBERED_INDEXES = sqlFile(
	new URL("./numbered-indexes.sql", import.meta.url),
)
	.split("\n")
	.filter((line) => line.startsWith("CREATE INDEX"));

/** The tables whose rows change shape, by their first names. */
const RESHAPED = ["tool_calls", "inner_calls", "dropped_calls", "turns"];

/** The tables a numbered ledger holds that the first shape does not, or holds otherwise. */
const NUMBERED_ONLY = ["sessions", "accounts", ...Object.values(ROWS)];

/**
 * The session's own columns, which stand in either shape: those it was
 * first made with, and those added since, which a ledger no harness of
 * this version has opened does not hold.
 */
const SESSION_FACTS = [
	"cwd",
	"repo",
	"quest",
	"first_seen",
	"last_seen",
	...SESSION_COLUMNS.map(({ column }) => column),
];

/** How a ledger's shape is changed. */
export interface NumberOptions extends RebuildAsks {
	/** Take a numbered ledger back to the first shape, rather than number one. */
	readonly back?: boolean;
	readonly pieceRows?: number;
}

/** What a change of shape did. */
export interface Numbered {
	/** The shape the ledger stands in now. */
	readonly shape: number;
	/** How many turns, tool calls, inner calls and dropped marks were written anew. */
	readonly rows?: Readonly<Record<string, number>>;
	/** Why it ended with the ledger as it was, where it did. */
	readonly paused?: string;
	/** How long the ledger was held against writers while the new file went in, in milliseconds. */
	readonly heldMs?: number;
}

/** One large table's rows written into the new file, a chunk of rowids at a time. */
interface Walk {
	/** The old ledger's table. */
	readonly from: string;
	/** What is run for each chunk, its first and last rowid bound. */
	readonly each: readonly string[];
}

/** Every session and account the old table's chunk names, made where the new file has none. */
function namedBy(from: string, account = false): string[] {
	const within = "WHERE rowid >= ?1 AND rowid <= ?2";
	return [
		`INSERT OR IGNORE INTO main.sessions (session_id)
			SELECT DISTINCT session_id FROM old.${from} ${within}`,
		...(account
			? [
					`INSERT OR IGNORE INTO main.accounts (account)
						SELECT DISTINCT served_account FROM old.turns ${within}
						AND served_account IS NOT NULL`,
				]
			: []),
	];
}

/** A turn's rows copied from `from` into `into`, each column given by `said`. */
function turnsCopied(
	from: string,
	into: string,
	columns: readonly Said[],
): string {
	return `INSERT INTO main.${into} (rowid, ${columns.map(([name]) => name).join(", ")})
		SELECT r.rowid, ${columns.map(([, said]) => said).join(", ")}
		FROM old.${from} AS r WHERE r.rowid >= ?1 AND r.rowid <= ?2`;
}

/** A column and what gives its value. */
type Said = readonly [column: string, said: string];

/** The columns of the first shape's turns, each as a numbered row holds it. */
function turnsForward(columns: readonly Column[]): Said[] {
	return columns.map(({ name }): Said => {
		const as = NUMBERED_AS[name];
		if (as === undefined) return [name, `r.${name}`];
		// The number of the row that holds the text, in the new file.
		const number = as.hole
			.replace("?", `r.${name}`)
			.replace("FROM ", "FROM main.");
		return [as.column, number];
	});
}

/** The columns of a numbered ledger's turns, each as the first shape holds it. */
function turnsBack(columns: readonly Column[]): Said[] {
	return columns.map(({ name }): Said => {
		if (name === "session") {
			return [
				"session_id",
				"(SELECT session_id FROM old.sessions WHERE id = r.session)",
			];
		}
		if (name !== "account") return [name, `r.${name}`];
		return [
			"served_account",
			"(SELECT account FROM old.accounts WHERE id = r.account)",
		];
	});
}

/** Run each walk's statements over its table, chunk by chunk, as one transaction a table. */
async function walk(
	db: Db,
	walks: readonly Walk[],
	size: number,
	pause: () => Promise<string | undefined>,
): Promise<string | undefined> {
	for (const { from, each } of walks) {
		const ends = await endsOf(db, from);
		if (ends === undefined) continue;
		await db.exec("BEGIN");
		for (let at = ends[0]; at <= ends[1]; at += size) {
			for (const sql of each) await db.run(sql, [at, at + size - 1]);
			const paused = await pause();
			if (paused !== undefined) return paused;
		}
		await db.exec("COMMIT");
	}
	return undefined;
}

/** How many tool calls, inner calls and dropped marks a ledger holds, by its shape. */
async function counted(
	db: Db,
	of: "main" | "old",
	numbered: boolean,
): Promise<Record<string, number>> {
	const calls = numbered ? ROWS.tool_calls : "tool_calls";
	const marks = numbered
		? `(SELECT COUNT(*) FROM ${of}.${calls} WHERE dropped_at_entry_id IS NOT NULL)
			+ (SELECT COUNT(*) FROM ${of}.${ROWS.dropped_calls})`
		: `(SELECT COUNT(*) FROM ${of}.dropped_calls)`;
	const [row] = await db.all<Record<string, number>>(
		`SELECT (SELECT COUNT(*) FROM ${of}.${numbered ? ROWS.turns : "turns"}) AS turns,
			(SELECT COUNT(*) FROM ${of}.${calls}) AS tool_calls,
			(SELECT COUNT(*) FROM ${of}.${numbered ? ROWS.inner_calls : "inner_calls"}) AS inner_calls,
			${marks} AS dropped_calls`,
	);
	return row ?? {};
}

/**
 * Throw unless the new file holds as many rows of each kind as the
 * ledger, and sums as it does; `pause`'s reason where it ends the
 * check before it is made.
 */
async function agreeWhole(
	db: Db,
	numbering: boolean,
	pause: () => Promise<string | undefined>,
): Promise<Record<string, number> | string> {
	const paused = await agree(
		db,
		numbering ? ROWS.turns : "turns",
		numbering ? "turns" : ROWS.turns,
		pause,
	);
	if (paused !== undefined) return paused;
	const was = await counted(db, "old", !numbering);
	const is = await counted(db, "main", numbering);
	for (const [what, rows] of Object.entries(was)) {
		if (is[what] === rows) continue;
		throw new Error(
			`The ledger's new file holds ${is[what]} rows of ${what} and the ledger ${rows}, so the ledger is left as it was.`,
		);
	}
	return is;
}

/**
 * Copy the old ledger's sessions into the new file, or what they say
 * now where it holds them: each of a session's columns the old ledger
 * holds.
 */
async function sessionsCopied(db: Db): Promise<void> {
	const held = await columnsIn(db, "old", "sessions");
	const copied = SESSION_FACTS.filter((fact) =>
		held.some(({ name }) => name === fact),
	);
	const facts = copied.join(", ");
	const said = copied.map((fact) => `${fact} = excluded.${fact}`).join(", ");
	await db.exec(
		`INSERT INTO main.sessions (session_id, ${facts})
			SELECT session_id, ${facts} FROM old.sessions WHERE true ORDER BY rowid
			ON CONFLICT (session_id) DO UPDATE SET ${said}`,
	);
}

/** Make each index, asking after each whether to go on. */
async function indexed(
	db: Db,
	indexes: readonly string[],
	pause: () => Promise<string | undefined>,
): Promise<string | undefined> {
	for (const index of indexes) {
		await db.exec(index);
		const paused = await pause();
		if (paused !== undefined) return paused;
	}
	return undefined;
}

/** What a change of shape is run with. */
interface Run {
	readonly size: number;
	readonly pause: () => Promise<string | undefined>;
	/** Why the run ends, where the old ledger was written since it began. */
	readonly since: () => Promise<string | undefined>;
}

/** Write the first shape's ledger attached as `old` into the new file, numbered. */
async function number(
	db: Db,
	made: readonly Made[],
	{ size, pause, since }: Run,
): Promise<Record<string, number> | string> {
	const turns = await columnsIn(db, "old", "turns");
	const kept = made.filter(
		(thing) =>
			thing.type === "table" &&
			!RESHAPED.includes(thing.name) &&
			thing.name !== "sessions",
	);
	await db.exec(NUMBERED_TABLES);
	await addColumns(db, "sessions", SESSION_COLUMNS);
	await db.exec(turnRowsTable(turns));
	for (const table of kept) await db.exec(table.sql);
	await db.exec(`PRAGMA main.user_version = ${NUMBERED_SHAPE}`);
	// First, so that the sessions keep the order the ledger met them in.
	await sessionsCopied(db);
	const paused =
		(await walk(
			db,
			[
				{ from: "tool_calls", each: [...namedBy("tool_calls"), CALLS_FORWARD] },
				{
					from: "inner_calls",
					each: [...namedBy("inner_calls"), INNER_FORWARD],
				},
				{
					from: "dropped_calls",
					each: [...namedBy("dropped_calls"), ALONE_FORWARD],
				},
				{
					from: "turns",
					each: [
						...namedBy("turns", true),
						turnsCopied("turns", ROWS.turns, turnsForward(turns)),
					],
				},
			],
			size,
			pause,
		)) ??
		(await indexed(db, NUMBERED_INDEXES, pause)) ??
		(await since());
	if (paused !== undefined) return paused;
	const rows = await agreeWhole(db, true, pause);
	if (typeof rows === "string") return rows;
	// Last, so that what a session wrote there meanwhile, as its own
	// row is, comes too.
	for (const table of kept) await copyWhole(db, table);
	await sessionsCopied(db);
	await makeOldNames(db);
	// The views a query is written against, as the ledger held them:
	// they read the old names, which stand.
	for (const thing of made) {
		if (thing.type === "view") await db.exec(thing.sql);
	}
	return rows;
}

/** Write the numbered ledger attached as `old` into the new file, in the first shape. */
async function unnumber(
	db: Db,
	made: readonly Made[],
	{ size, pause, since }: Run,
): Promise<Record<string, number> | string> {
	await firstTables(db);
	const first = await columnsIn(db, "main", "turns");
	const rows = await columnsIn(db, "old", ROWS.turns);
	const copied = turnsBack(rows);
	const unknown = copied.find(
		([name]) => !first.some((column) => column.name === name),
	);
	if (unknown !== undefined) {
		return `The ledger's turns hold a column this harness does not know (${unknown[0]}), so the ledger is left as it was: run this from the machine's current harness.`;
	}
	const kept = made.filter(
		(thing) => thing.type === "table" && !NUMBERED_ONLY.includes(thing.name),
	);
	const mine = await madeIn(db, "main");
	for (const table of kept) {
		// A table this version makes no more, kept as the ledger made it.
		if (!mine.some((thing) => thing.name === table.name)) {
			await db.exec(table.sql);
		}
	}
	// The indexes go in once the rows are, each written once.
	const indexes = mine.filter((thing) => thing.type === "index");
	for (const index of indexes) await db.exec(`DROP INDEX main.${index.name}`);
	await db.exec(`PRAGMA main.user_version = ${FIRST_SHAPE}`);
	await sessionsCopied(db);
	const paused =
		(await walk(
			db,
			[
				{ from: ROWS.tool_calls, each: [CALLS_BACK, MARKS_BACK] },
				{ from: ROWS.inner_calls, each: [INNER_BACK] },
				{ from: ROWS.dropped_calls, each: [ALONE_BACK] },
				{ from: ROWS.turns, each: [turnsCopied(ROWS.turns, "turns", copied)] },
			],
			size,
			pause,
		)) ??
		(await indexed(
			db,
			indexes.map((index) => index.sql),
			pause,
		)) ??
		(await since());
	if (paused !== undefined) return paused;
	const written = await agreeWhole(db, false, pause);
	if (typeof written === "string") return written;
	for (const table of kept) await copyWhole(db, table);
	await sessionsCopied(db);
	await firstGuardsAndViews(db);
	return written;
}

/**
 * Change the shape of the ledger at `dbPath`: number its sessions, or
 * with `back` take a numbered ledger to the first shape again. A run
 * that pauses has changed nothing, and the next begins anew.
 */
export async function numberLedger(
	dbPath: string,
	options: NumberOptions = {},
): Promise<Numbered> {
	const back = options.back === true;
	const [from, to] = back
		? [NUMBERED_SHAPE, FIRST_SHAPE]
		: [FIRST_SHAPE, NUMBERED_SHAPE];
	const size = options.pieceRows ?? PIECE_ROWS;
	let stood = from;
	const rebuilt = await rebuildLedger(
		dbPath,
		NUMBERED_SUFFIX,
		options,
		async (db, pause) => {
			stood = await shapeOf(db, "old");
			if (stood !== from) {
				return back
					? "The ledger does not keep its sessions as numbers, so there is nothing to take back and it is left as it was."
					: "The ledger already keeps its sessions as numbers, so it is left as it was.";
			}
			const made = await madeIn(db);
			const large = back ? Object.values(ROWS) : RESHAPED;
			const tops = new Map<string, number | null>();
			for (const table of large) tops.set(table, await topOf(db, table));
			const since = async (): Promise<string | undefined> => {
				if (tablesOf(await madeIn(db)) !== tablesOf(made)) return WRITTEN;
				for (const [table, top] of tops) {
					if ((await topOf(db, table)) !== top) return WRITTEN;
				}
				return undefined;
			};
			const run = { size, pause, since };
			const built = await (back ? unnumber : number)(db, made, run);
			if (typeof built === "string") return built;
			return { built, writtenSince: since };
		},
	);
	return "paused" in rebuilt
		? { shape: stood, paused: rebuilt.paused }
		: { shape: to, rows: rebuilt.built, heldMs: rebuilt.heldMs };
}
