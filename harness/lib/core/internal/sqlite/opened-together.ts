/**
 * Steps that bring a store forward, safe where several open it at
 * once: two conversations of a host, or every session of a machine on
 * the first day of a release. Each opener reads what the store lacks
 * and then adds it, so two can both find the same thing missing, and
 * the store lets only one add it.
 *
 * Neither step here holds the file's lock from one call to the next.
 * Every opener in a process waits for that lock on the same few
 * threads its holder needs to go on, so a lock held across calls can
 * leave them all waiting out their whole wait.
 */

import type { Db } from "./db.ts";

/** A table whose columns are added to. */
type Table = string;

/** The names of the columns `table` has now. */
export async function columnsOf(
	db: Db,
	table: Table,
): Promise<ReadonlySet<string>> {
	const columns = await db.all<{ name: string }>(`PRAGMA table_info(${table})`);
	return new Set(columns.map((column) => column.name));
}

/**
 * Add a column to `table`, answering whether this opener added it.
 * Another may add it between this one's read and its adding, which the
 * store refuses. The refusal is judged against the store itself, not
 * by its words: it stands only where the column is still missing.
 *
 * The adding is its own call and not part of a step: a step that
 * fails keeps the file's lock until its undoing runs, and of eight
 * that add one column seven are refused. So what an adder does next,
 * such as filling the column for rows already there, is a second
 * call, and an opener that dies between the two leaves the column
 * without it.
 */
export async function addedColumn(
	db: Db,
	table: Table,
	column: string,
	type: string,
): Promise<boolean> {
	try {
		await db.exec(`ALTER TABLE ${table} ADD COLUMN ${column} ${type}`);
		return true;
	} catch (error) {
		if ((await columnsOf(db, table)).has(column)) return false;
		throw error;
	}
}

/** The mark a step leaves once it has begun, which its undoing asks for. */
const BEGUN = "as_one_step";

/**
 * Run several statements as one step under the file's write lock,
 * taken at its start: another opener sees all of it or none, and one
 * running the same step waits and then runs it against what the first
 * left. So the statements must stand being run again, and must not
 * fail where another ran them first: a step that fails keeps the lock
 * until its undoing runs, which waits behind every opener waiting for
 * that lock. They go to the store in one call; a step that fails part
 * way is undone whole.
 *
 * A step is its own transaction, so the statements begin and end none,
 * and a connection already inside one is refused: the step can't begin
 * there. That refusal leaves the caller's transaction as it was, for
 * the caller to end.
 */
export async function asOneStep(db: Db, statements: string): Promise<void> {
	try {
		await db.exec(
			`BEGIN IMMEDIATE;\nSAVEPOINT ${BEGUN};\n${statements}\n;COMMIT;`,
		);
	} catch (error) {
		// Only a step that began is undone, and the store says whether it
		// did: its mark is there to go back to. Where the lock was refused
		// or the connection was inside its caller's transaction there is
		// no mark, the first statement fails, and the second never runs.
		// Either way the failure that matters is the step's.
		await db.exec(`ROLLBACK TO ${BEGUN};\nROLLBACK;`).catch(() => undefined);
		throw error;
	}
}
