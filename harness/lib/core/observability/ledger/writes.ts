/**
 * The statements that write a ledger's rows, in the shape the ledger
 * stands in: as first made, or with its sessions as numbers
 * (numbered.ts). Apart from the store, which says what is written
 * once and in what transactions; this says where a row goes.
 *
 * In a numbered ledger a row names its session by the number of the
 * session's row, so that row is made first where the ledger has none,
 * and the number is looked up by the statement that writes the row:
 * no number is kept here that a transaction undone could leave behind.
 */

import type { Db } from "../../internal/sqlite/db.ts";
import { NUMBERED_SHAPE, ROWS } from "./numbered.ts";
import {
	FACT_COLUMNS,
	fillFacts,
	insertTurn,
	NUMBERED_AS,
	turnValues,
} from "./shape.ts";
import type {
	DroppedCallRecord,
	InnerCallRecord,
	ToolCallRecord,
	TurnRecord,
} from "./types.ts";

/** How a ledger's rows are written. Each write answers how many rows it wrote. */
export interface LedgerWrites {
	/** The shape these write. */
	readonly shape: number;
	turn(turn: TurnRecord): Promise<number>;
	/** Give a held turn the facts a later scan learned that it lacks. */
	fill(turn: TurnRecord): Promise<void>;
	call(call: ToolCallRecord): Promise<number>;
	inner(call: InnerCallRecord): Promise<number>;
	dropped(mark: DroppedCallRecord): Promise<number>;
}

/** The statements that write a ledger of `shape` on `db`. */
export function writesOf(db: Db, shape: number): LedgerWrites {
	const numbered = shape === NUMBERED_SHAPE;
	const session = numbered ? "session" : "session_id";
	const hole = numbered ? (NUMBERED_AS.session_id?.hole ?? "?") : "?";
	const calls = numbered ? ROWS.tool_calls : "tool_calls";
	const inner = numbered ? ROWS.inner_calls : "inner_calls";
	const turn = insertTurn(numbered);
	const fill = fillFacts(numbered);
	/** Make the rows a numbered row names by number, where the ledger lacks them. */
	const named = async (sessionId: string, account?: unknown): Promise<void> => {
		if (!numbered) return;
		await db.run(
			"INSERT INTO sessions (session_id) VALUES (?) ON CONFLICT (session_id) DO NOTHING",
			[sessionId],
		);
		if (typeof account !== "string") return;
		await db.run(
			"INSERT INTO accounts (account) VALUES (?) ON CONFLICT (account) DO NOTHING",
			[account],
		);
	};
	const changed = async (sql: string, values: unknown[]): Promise<number> =>
		(await db.run(sql, values)).changes;
	return {
		shape,
		turn: async (t) => {
			await named(t.sessionId, t.facts?.servedAccount);
			return await changed(turn, turnValues(t));
		},
		fill: async (t) => {
			const values = FACT_COLUMNS.map((f) => f.value(t));
			if (values.every((value) => value === null)) return;
			await named(t.sessionId, t.facts?.servedAccount);
			await db.run(fill, [...values, t.digest]);
		},
		call: async (c) => {
			await named(c.sessionId);
			// Ignored rather than refused: a concurrent pass over the same
			// logs may have landed it since the probe, which is not an error.
			return await changed(
				`INSERT OR IGNORE INTO ${calls} (
					digest, ${session}, entry_id, call_id, timestamp, name,
					args_digest, path, result_chars, result_digest, is_error,
					verifier_kind
				) VALUES (?, ${hole}, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)`,
				[
					c.digest,
					c.sessionId,
					c.entryId,
					c.callId,
					c.timestamp,
					c.name,
					c.argsDigest,
					c.path,
					c.resultChars,
					c.resultDigest,
					// Null is not false: a call whose result never arrived
					// did not come back succeeding.
					c.isError === null ? null : c.isError ? 1 : 0,
					c.verifierKind,
				],
			);
		},
		inner: async (c) => {
			await named(c.sessionId);
			return await changed(
				`INSERT OR IGNORE INTO ${inner} (
					digest, ${session}, entry_id, outer_call_id, timestamp, name,
					via, status, duration_ms
				) VALUES (?, ${hole}, ?, ?, ?, ?, ?, ?, ?)`,
				[
					c.digest,
					c.sessionId,
					c.entryId,
					c.outerCallId,
					c.timestamp,
					c.name,
					c.via,
					c.status,
					c.durationMs,
				],
			);
		},
		dropped: async (d) => {
			const mark = [d.droppedAtEntryId, d.droppedAtTimestamp];
			if (!numbered) {
				return await changed(
					`INSERT OR IGNORE INTO dropped_calls (
						digest, session_id, dropped_at_entry_id, dropped_at_timestamp
					) VALUES (?, ?, ?, ?)`,
					[d.callDigest, d.sessionId, ...mark],
				);
			}
			await named(d.sessionId);
			// Onto the call's own row where the ledger holds it under the
			// same session and no mark of the call stands yet: a call has
			// one mark, as it had one row in the first shape.
			const onto = await changed(
				`UPDATE ${calls} SET dropped_at_entry_id = ?, dropped_at_timestamp = ?
					WHERE digest = ? AND session = ${hole}
					AND dropped_at_entry_id IS NULL AND NOT EXISTS
					(SELECT 1 FROM ${ROWS.dropped_calls} WHERE digest = ?)`,
				[...mark, d.callDigest, d.sessionId, d.callDigest],
			);
			if (onto > 0) return onto;
			// A row of its own otherwise, unless the call is marked already.
			return await changed(
				`INSERT OR IGNORE INTO ${ROWS.dropped_calls}
					(digest, session, dropped_at_entry_id, dropped_at_timestamp)
					SELECT ?, ${hole}, ?, ? WHERE NOT EXISTS (SELECT 1 FROM ${calls}
					WHERE digest = ? AND dropped_at_entry_id IS NOT NULL)`,
				[d.callDigest, d.sessionId, ...mark, d.callDigest],
			);
		},
	};
}
