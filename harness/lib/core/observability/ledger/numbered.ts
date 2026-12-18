/**
 * A ledger whose sessions are numbers: the second shape a ledger
 * stands in, which `number.ts` writes one into, by hand and once.
 *
 * In the first shape a session's id of 67 characters stood in every
 * row and every session index of the four large tables, and a dropped
 * call's mark was a row of its own. Here a row holds the number of its
 * session's row, a call holds its own mark, and a turn holds the
 * number of the account that served it. The rows live in tables of
 * new names, and each old name is a view that gives every old column,
 * so a statement written against the first shape reads true here,
 * whichever harness runs it.
 *
 * A write through an old name is refused with a sentence. A harness
 * from before the ledger was numbered holds it open for as long as its
 * session lives and writes the first shape: it must not write a row
 * where nothing would read it, and what it could not write stays in
 * its session's log.
 *
 * The ledger says its shape as its `user_version`: nought as first
 * made, one once numbered. A shape past those is one a later harness
 * wrote, and this one refuses it rather than read it wrongly.
 */

import type { Db } from "../../internal/sqlite/db.ts";
import { asOneStep } from "../../internal/sqlite/opened-together.ts";
import { sqlFile } from "../../internal/sqlite/sql-file.ts";
import {
	addColumns,
	FACT_COLUMNS,
	NUMBERED_AS,
	ROLLED_COLUMNS,
	remakeViews,
	SESSION_COLUMNS,
} from "./shape.ts";

/** The shape a ledger is first made in. */
export const FIRST_SHAPE = 0;

/** The shape of a ledger whose sessions are numbers. */
export const NUMBERED_SHAPE = 1;

/** The table each old name's rows stand in once the ledger is numbered. */
export const ROWS = {
	turns: "turn_rows",
	tool_calls: "tool_call_rows",
	inner_calls: "inner_call_rows",
	dropped_calls: "dropped_rows",
} as const;

/** What a harness that writes the first shape is told by a numbered ledger. */
export const WRITES_FIRST =
	"This machine's spend ledger keeps its sessions as numbers and this session's harness writes the shape before that, so the write is refused and the row stays in the session's log, where a current harness reads it: start this session again to have it write the ledger.";

/** The old names a write is refused through, and by what kind of write. */
const REFUSED: ReadonlyArray<readonly [view: string, on: string]> = [
	["turns", "INSERT"],
	["turns", "UPDATE"],
	["tool_calls", "INSERT"],
	["inner_calls", "INSERT"],
	["dropped_calls", "INSERT"],
];

const OLD_NAMES = sqlFile(new URL("./numbered-views.sql", import.meta.url));

/** What keeps a shed row from being written again, on the first shape's tables. */
const SHED_GUARDS = sqlFile(new URL("./shed-guards.sql", import.meta.url));

/** A column as the ledger says it. */
export interface Column {
	readonly name: string;
	readonly type: string;
	readonly notnull: number;
	readonly pk: number;
}

/** The columns of `table` in the ledger attached as `of`. */
export async function columnsIn(
	db: Db,
	of: "main" | "old",
	table: string,
): Promise<Column[]> {
	return await db.all<Column>(`PRAGMA ${of}.table_info(${table})`);
}

/**
 * The shape of the ledger attached as `of`. A shape this harness does
 * not know is refused: read as one it knows, its rows would be misread.
 */
export async function shapeOf(db: Db, of = "main"): Promise<number> {
	const [row] = await db.all<{ user_version: number }>(
		`PRAGMA ${of}.user_version`,
	);
	const shape = row?.user_version ?? FIRST_SHAPE;
	if (shape === FIRST_SHAPE || shape === NUMBERED_SHAPE) return shape;
	throw new Error(
		`This machine's spend ledger is kept in shape ${shape} and this session's harness reads up to shape ${NUMBERED_SHAPE}, so it is left unread and unwritten: start this session again on the machine's current harness.`,
	);
}

/**
 * A statement written against the first shape's tables, against the
 * tables their rows stand in once numbered. Only a table's own name is
 * changed: a name it is part of, as a trigger's is, stays, and so does
 * the word in quotes, as a shedding's mark is named.
 */
export function onRows(statement: string): string {
	return statement.replace(
		/(?<!')\b(turns|tool_calls|inner_calls|dropped_calls)\b(?!')/g,
		(name) => ROWS[name as keyof typeof ROWS],
	);
}

/** The table of turns once numbered, made from the columns the first shape's holds. */
export function turnRowsTable(columns: readonly Column[]): string {
	const defined = columns.map((column) => {
		const as = NUMBERED_AS[column.name];
		const type = as === undefined ? column.type : "INTEGER";
		const key = column.pk > 0 ? " PRIMARY KEY" : "";
		const filled = column.notnull ? " NOT NULL" : "";
		return `${as?.column ?? column.name} ${type}${key}${filled}`;
	});
	return `CREATE TABLE turn_rows (${defined.join(", ")})`;
}

/** The view that gives the numbered turns under their old name, every old column in its place. */
function turnsView(columns: readonly Column[]): string {
	const said = columns.map(({ name }) => {
		if (name === "session") return "s.session_id AS session_id";
		if (name !== "account") return `r.${name}`;
		return "(SELECT account FROM accounts WHERE id = r.account) AS served_account";
	});
	return `CREATE VIEW turns AS SELECT ${said.join(", ")}
		FROM turn_rows AS r JOIN sessions AS s ON s.id = r.session`;
}

/**
 * The view of turns and the triggers that refuse a write through an
 * old name: through every old name, or with `turnsAlone` through that
 * view only, as where it is made again.
 */
async function turnsAndRefusals(db: Db, turnsAlone = false): Promise<string> {
	const refusals = REFUSED.filter(
		([view]) => !turnsAlone || view === "turns",
	).map(
		([view, on]) =>
			`CREATE TRIGGER ${view}_${on.toLowerCase()}_refused INSTEAD OF ${on} ON ${view}
				BEGIN SELECT RAISE(ABORT, '${WRITES_FIRST.replaceAll("'", "''")}'); END`,
	);
	const view = turnsView(await columnsIn(db, "main", "turn_rows"));
	return `${view};\n${refusals.join(";\n")};`;
}

/**
 * Give a numbered ledger being written, on `db`, its old names, the
 * refusals on them and the shed's guards on its tables, once its
 * tables are made.
 */
export async function makeOldNames(db: Db): Promise<void> {
	await db.exec(OLD_NAMES);
	await db.exec(await turnsAndRefusals(db));
	await db.exec(onRows(SHED_GUARDS).replaceAll("IF NOT EXISTS ", ""));
}

/**
 * Bring a numbered ledger up to this version on opening it: the facts
 * a turn and a session have gained since it was numbered, and the views
 * a query is written against. It changes no row and numbers nothing.
 */
export async function shapeNumbered(db: Db): Promise<void> {
	const facts = [...FACT_COLUMNS, ...ROLLED_COLUMNS].map((fact) => {
		const as = NUMBERED_AS[fact.column];
		return as === undefined ? fact : { column: as.column, type: "INTEGER" };
	});
	// The view names every column, so it is made again where one came:
	// by this opening, or by one that ended before it made the view.
	const came = await addColumns(db, "turn_rows", facts);
	const named = await columnsIn(db, "main", "turns");
	const held = await columnsIn(db, "main", "turn_rows");
	if (came || named.length !== held.length) {
		// Its refusals go with the view and come back with it.
		const again = await turnsAndRefusals(db, true);
		await asOneStep(db, `DROP VIEW IF EXISTS turns;\n${again}`);
	}
	// Its sessions are a table under their own name, so no view of them
	// is made again.
	await addColumns(db, "sessions", SESSION_COLUMNS);
	await remakeViews(db);
}
