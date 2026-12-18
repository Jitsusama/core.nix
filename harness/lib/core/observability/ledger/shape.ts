/**
 * The ledger's shape: its tables, the columns added since, the views a
 * query is written against, and the statements that write a turn.
 *
 * Apart from the store because the shape changes when a fact is added,
 * which touches the migration, the insert and the back-fill together,
 * while the store changes when how it writes does.
 */

import type { Db } from "../../internal/sqlite/db.ts";
import {
	addedColumn,
	asOneStep,
	columnsOf,
} from "../../internal/sqlite/opened-together.ts";
import { sqlFile } from "../../internal/sqlite/sql-file.ts";
import type { TurnRecord } from "./types.ts";

/** The ledger's tables, made when missing; `migrate` adds later columns. */
const SCHEMA = sqlFile(new URL("./schema.sql", import.meta.url));

/**
 * What keeps a shed row from being written again, made once the
 * column the turns' guard reads is there.
 */
const SHED_GUARDS = sqlFile(new URL("./shed-guards.sql", import.meta.url));

/**
 * How many turns a row stands for, where a shedding rolled a day's
 * into it (roll-turns.sql); null on a turn that is itself.
 */
export const ROLLED_COLUMNS = [{ column: "rolled", type: "INTEGER" }] as const;

/**
 * Columns added to `turns` after its first shape, each with the record
 * field it holds. Declared once, because the migration that adds them,
 * the insert that writes them and the fill that back-dates them onto a
 * held turn must agree, and three lists drift.
 */
export const FACT_COLUMNS: ReadonlyArray<{
	readonly column: string;
	readonly type: "TEXT" | "INTEGER";
	readonly value: (turn: TurnRecord) => unknown;
}> = [
	{ column: "thinking_level", type: "TEXT", value: (t) => t.thinkingLevel },
	{
		column: "preceded_by",
		type: "TEXT",
		value: (t) => t.facts?.precededBy ?? null,
	},
	{
		column: "reloaded",
		type: "INTEGER",
		value: (t) => flag(t.facts?.reloaded),
	},
	{ column: "gap_ms", type: "INTEGER", value: (t) => t.facts?.gapMs ?? null },
	{
		column: "new_tokens",
		type: "INTEGER",
		value: (t) => t.facts?.newTokens ?? null,
	},
	{
		column: "stop_reason",
		type: "TEXT",
		value: (t) => t.facts?.stopReason ?? null,
	},
	{
		column: "thinking_chars",
		type: "INTEGER",
		value: (t) => t.facts?.thinkingChars ?? null,
	},
	{
		column: "text_chars",
		type: "INTEGER",
		value: (t) => t.facts?.textChars ?? null,
	},
	{ column: "run_id", type: "TEXT", value: (t) => t.facts?.runId ?? null },
	{
		column: "run_turn",
		type: "INTEGER",
		value: (t) => t.facts?.runTurn ?? null,
	},
	{
		column: "served_backend",
		type: "TEXT",
		value: (t) => t.facts?.servedBackend ?? null,
	},
	{
		column: "served_account",
		type: "TEXT",
		value: (t) => t.facts?.servedAccount ?? null,
	},
	{
		column: "served_edge",
		type: "TEXT",
		value: (t) => t.facts?.servedEdge ?? null,
	},
	{
		column: "account_changed",
		type: "INTEGER",
		value: (t) => flag(t.facts?.accountChanged),
	},
	{
		column: "written",
		type: "TEXT",
		value: (t) => t.compaction?.written ?? null,
	},
	{
		column: "summariser",
		type: "TEXT",
		value: (t) => t.compaction?.summariser ?? null,
	},
	{
		column: "summary_ms",
		type: "INTEGER",
		value: (t) => t.compaction?.summaryMs ?? null,
	},
	{
		column: "waited_ms",
		type: "INTEGER",
		value: (t) => t.compaction?.waitedMs ?? null,
	},
	{
		column: "summary_chars",
		type: "INTEGER",
		value: (t) => t.compaction?.summaryChars ?? null,
	},
	{
		column: "aborted_request",
		type: "INTEGER",
		value: (t) => flag(t.compaction?.abortedRequest),
	},
	{
		column: "resumed",
		type: "INTEGER",
		value: (t) => flag(t.compaction?.resumed),
	},
	{
		column: "since_typed_ms",
		type: "INTEGER",
		value: (t) => t.compaction?.sinceTypedMs ?? null,
	},
	{ column: "quest", type: "TEXT", value: (t) => booked(t.quest) },
	{ column: "document", type: "TEXT", value: (t) => booked(t.document) },
];

/**
 * A booking as stored: null when the log was not read for it, and the
 * empty string when it was and named none. Null has to stay free for
 * unknown, since only an unknown booking falls back to the session's,
 * and a back-fill writes only over null.
 */
function booked(value: string | null | undefined): string | null {
	if (value === undefined) return null;
	return value ?? "";
}

/**
 * The quest a turn is booked to, in SQL over `turns` and `sessions`
 * under the names given: its own where the scan said, the session's
 * where it did not.
 */
export function questOf(turns: string, sessions: string): string {
	return `CASE WHEN ${turns}.quest IS NULL THEN ${sessions}.quest ELSE NULLIF(${turns}.quest, '') END`;
}

/** SQLite has no boolean; unknown stays null rather than reading as false. */
function flag(value: boolean | null | undefined): number | null {
	if (value === null || value === undefined) return null;
	return value ? 1 : 0;
}

/**
 * A cache write this many tokens past the estimate of what was new is
 * prompt framing and rounding, not a miss.
 */
const MISS_SLACK_TOKENS = 2000;

/** A write this far past the estimate, after the slack, is a miss. */
const MISS_THRESHOLD_TOKENS = 5000;

/** Idle past this and a one-hour cache has expired. */
const HOUR_MS = 3_600_000;

/** Idle past this and a five-minute cache has expired. */
const FIVE_MINUTES_MS = 300_000;

/** A turn that read less than this from the cache read nothing useful. */
const FULL_MISS_READ_TOKENS = 1000;

/**
 * Columns added to `sessions` after its first shape, in either shape a
 * ledger stands in (numbered.ts). `role` is the role a session was
 * started under, kept as a turn's booking is: null while no log was
 * read for it, and the empty string where one was and named none.
 * `moved_role` and `moved_at` are the role a session was moved to
 * part way and the ISO time of the move, null for one not moved, and
 * `moves_read` how many bytes of its log were read for a move
 * (session-roles.ts).
 */
export const SESSION_COLUMNS = [
	{ column: "role", type: "TEXT" },
	{ column: "moved_role", type: "TEXT" },
	{ column: "moved_at", type: "TEXT" },
	{ column: "moves_read", type: "INTEGER" },
] as const;

/** The views a query is written against, made again on every open. */
/**
 * Columns added to `days_said_elsewhere` after its first shape. A row
 * written before one was added holds none, which reads as the session
 * not having said it.
 */
const ELSEWHERE_COLUMNS = [{ column: "began", type: "TEXT" }] as const;

const VIEWS = sqlFile(new URL("./views.sql", import.meta.url), {
	miss_slack_tokens: MISS_SLACK_TOKENS,
	miss_threshold_tokens: MISS_THRESHOLD_TOKENS,
	hour_ms: HOUR_MS,
	five_minutes_ms: FIVE_MINUTES_MS,
	full_miss_read_tokens: FULL_MISS_READ_TOKENS,
});

/**
 * Give a ledger this version's shape: its tables when missing, the
 * columns added since, and the views, made again on every open.
 */
export async function shapeLedger(db: Db): Promise<void> {
	await firstTables(db);
	await db.exec(SHED_GUARDS);
	await remakeViews(db);
}

/** The first shape's tables and indexes at this version, made where missing. */
export async function firstTables(db: Db): Promise<void> {
	await db.exec(SCHEMA);
	await migrate(db);
}

/**
 * The first shape's guards and views, for a file being written that
 * nothing else holds open: made in no step of their own, which would
 * take the lock of every ledger attached beside it.
 */
export async function firstGuardsAndViews(db: Db): Promise<void> {
	await db.exec(SHED_GUARDS);
	await db.exec(VIEWS);
}

/**
 * Make the views a query is written against again. Dropped and made
 * as one step: two openers doing so across each other had the second
 * told a view already exists, and a reader between a drop and its
 * making told there is no such view.
 */
export async function remakeViews(db: Db): Promise<void> {
	await asOneStep(db, VIEWS);
}

/**
 * Bring a ledger written at an older shape up to this one. A new ledger
 * is created at the original shape and migrated like any other, so every
 * test that opens a fresh store also exercises the path an existing file
 * meets. Every step is additive, so nothing a ledger holds can be lost by
 * opening it.
 */
async function migrate(db: Db): Promise<void> {
	await addColumns(db, "turns", FACT_COLUMNS);
	await addColumns(db, "turns", ROLLED_COLUMNS);
	await addColumns(db, "sessions", SESSION_COLUMNS);
	await addColumns(db, "days_said_elsewhere", ELSEWHERE_COLUMNS);
}

/** Add to a table each of these columns it lacks, answering whether it added any. */
export async function addColumns(
	db: Db,
	table: "turns" | "turn_rows" | "sessions" | "days_said_elsewhere",
	added: ReadonlyArray<{ readonly column: string; readonly type: string }>,
): Promise<boolean> {
	const held = await columnsOf(db, table);
	let any = false;
	for (const { column, type } of added) {
		// Another opener may add it first, which is no failure of this one.
		if (held.has(column)) continue;
		any = (await addedColumn(db, table, column, type)) || any;
	}
	return any;
}

/** A turn's first nineteen columns, as the table was first made. */
const FIRST_COLUMNS = [
	"digest",
	"entry_id",
	"session_id",
	"timestamp",
	"kind",
	"model",
	"tokens_input",
	"tokens_output",
	"tokens_cache_read",
	"tokens_cache_write",
	"tokens_total",
	"cache_write_1h",
	"cost_input",
	"cost_output",
	"cost_cache_read",
	"cost_cache_write",
	"cost_total",
	"dropped_before",
	"first_kept_entry_id",
] as const;

/** What a turn's insert binds, in the order of its columns. */
export function turnValues(t: TurnRecord): unknown[] {
	return [
		t.digest,
		t.entryId,
		t.sessionId,
		t.timestamp,
		t.kind,
		t.model,
		t.tokens.input,
		t.tokens.output,
		t.tokens.cacheRead,
		t.tokens.cacheWrite,
		t.tokens.total,
		t.cacheWrite1h,
		t.cost?.input ?? null,
		t.cost?.output ?? null,
		t.cost?.cacheRead ?? null,
		t.cost?.cacheWrite ?? null,
		t.cost?.total ?? null,
		t.droppedBefore,
		t.firstKeptEntryId,
		...FACT_COLUMNS.map((f) => f.value(t)),
	];
}

/**
 * The two columns a ledger whose sessions are numbers (numbered.ts)
 * keeps as a number: what each is named there, and the number of the
 * text a statement binds in its place.
 */
export const NUMBERED_AS: Readonly<
	Record<string, { readonly column: string; readonly hole: string }>
> = {
	session_id: {
		column: "session",
		hole: "(SELECT id FROM sessions WHERE session_id = ?)",
	},
	served_account: {
		column: "account",
		hole: "(SELECT id FROM accounts WHERE account = ?)",
	},
};

/** A turn's column and what its value is bound through, in a ledger of either shape. */
function written(
	column: string,
	numbered: boolean,
): { readonly column: string; readonly hole: string } {
	return (numbered ? NUMBERED_AS[column] : undefined) ?? { column, hole: "?" };
}

/**
 * Write one turn, its first nineteen columns and then each fact's,
 * binding what {@link turnValues} gives in either shape.
 */
export function insertTurn(numbered = false): string {
	const columns = [...FIRST_COLUMNS, ...FACT_COLUMNS.map((f) => f.column)].map(
		(column) => written(column, numbered),
	);
	return `INSERT OR IGNORE INTO ${numbered ? "turn_rows" : "turns"} (
	${columns.map((each) => each.column).join(", ")}
) VALUES (${columns.map((each) => each.hole).join(", ")})`;
}

/**
 * Give a held turn every fact a later scan learned that it lacks. A fact
 * already known is left alone, since the same entry cannot have two.
 */
export function fillFacts(numbered = false): string {
	const sets = FACT_COLUMNS.map((f) => written(f.column, numbered)).map(
		({ column, hole }) => `${column} = COALESCE(${column}, ${hole})`,
	);
	return `UPDATE ${numbered ? "turn_rows" : "turns"} SET ${sets.join(", ")} WHERE digest = ?`;
}
