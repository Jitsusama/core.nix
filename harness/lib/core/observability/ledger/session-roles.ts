/**
 * The role a session's turns are booked under, as its row keeps it:
 * the role it was started under, and where it was moved to another
 * part way, that role and when.
 *
 * Both are on the session's row because that row is never shed, where
 * a turn past sixty days is rolled into a row a day. A move splits a
 * session's turns by their time: those stamped before it stay under
 * the role the session was started under, and those from it on are
 * booked to the role it was moved to (reports.ts).
 *
 * Apart from the store, which holds how a ledger is written and not
 * what each column means.
 */

import type { Db } from "../../internal/sqlite/db.ts";
import { addColumns, SESSION_COLUMNS } from "./shape.ts";

/** A session whose log is still read for a move, and how far it was. */
export interface MoveUnread {
	readonly sessionId: string;
	/** The role it was started under. */
	readonly role: string;
	/** How many bytes of its log were read for a move, from its top. */
	readonly read: number;
}

/** What a pass read of a session's log for a move. */
export interface MoveRead {
	readonly sessionId: string;
	/** How many bytes of its log are read now, from its top. */
	readonly read: number;
	/** The move its log says: the role moved to, and the ISO time. */
	readonly moved?: { readonly role: string; readonly at: string };
}

/** What a store keeps of the role each session's turns are booked under. */
export interface SessionRoles {
	/**
	 * The sessions the ledger holds no word of a role for: no log of
	 * theirs has been read for the role each was started under.
	 */
	rolesUnread(): Promise<string[]>;
	/**
	 * Keep the role each of these sessions was started under, as its
	 * log says: the role's name, or null where it was started under
	 * none. Kept once, on the session's own row, which no shedding
	 * takes: a session that has its word keeps it, and one the ledger
	 * has no row for is given one.
	 */
	recordRoles(started: ReadonlyMap<string, string | null>): Promise<void>;
	/**
	 * The sessions started under a role that the ledger holds no move
	 * of, each with how far its log was read for one.
	 */
	movesUnread(): Promise<MoveUnread[]>;
	/**
	 * Keep how far each of these sessions' logs is read for a move, and
	 * the move where the log says one. A move is kept once: a session
	 * that has one keeps it, and its log is read for no other. A
	 * session the ledger has no row for is given none.
	 */
	recordMoves(read: readonly MoveRead[]): Promise<void>;
}

/**
 * What a session started under no role keeps as its role, so that null
 * stays free for a session no log was read for (shape.ts).
 */
const NO_ROLE_KEPT = "";

/**
 * See that the ledger holds what a session's row keeps of its role
 * before it is read or written. A harness from before a column may
 * write the ledger anew under a store that holds it open, and the new
 * file's sessions have no such column.
 */
export async function holdsRoles(db: Db): Promise<void> {
	await addColumns(db, "sessions", SESSION_COLUMNS);
}

/** {@link SessionRoles.rolesUnread}, of the ledger `db`. */
export async function rolesUnread(db: Db): Promise<string[]> {
	const rows = await db.all<{ session_id: string }>(
		"SELECT session_id FROM sessions WHERE role IS NULL ORDER BY session_id",
	);
	return rows.map((row) => row.session_id);
}

/**
 * Keep one session's role, answering how many rows it wrote. The same
 * statement in either shape: a session's row is a table under its own
 * name in both, and a numbered one numbers itself.
 */
export async function recordRole(
	db: Db,
	[sessionId, role]: readonly [string, string | null],
): Promise<number> {
	const { changes } = await db.run(
		`INSERT INTO sessions (session_id, role) VALUES (?, ?)
			ON CONFLICT (session_id) DO UPDATE SET role = excluded.role
			WHERE sessions.role IS NULL`,
		[sessionId, role ?? NO_ROLE_KEPT],
	);
	return changes;
}

/** {@link SessionRoles.movesUnread}, of the ledger `db`. */
export async function movesUnread(db: Db): Promise<MoveUnread[]> {
	const rows = await db.all<{ session_id: string; role: string; read: number }>(
		`SELECT session_id, role, COALESCE(moves_read, 0) AS read FROM sessions
			WHERE role IS NOT NULL AND role <> '${NO_ROLE_KEPT}' AND moved_at IS NULL
			ORDER BY session_id`,
	);
	return rows.map(({ session_id, role, read }) => ({
		sessionId: session_id,
		role,
		read,
	}));
}

/** Keep what a pass read of one session's log for a move, answering how many rows it wrote. */
export async function recordMove(
	db: Db,
	{ sessionId, read, moved }: MoveRead,
): Promise<number> {
	const { changes } = await db.run(
		`UPDATE sessions SET moves_read = ?, moved_role = ?, moved_at = ?
			WHERE session_id = ? AND moved_at IS NULL`,
		[read, moved?.role ?? null, moved?.at ?? null, sessionId],
	);
	return changes;
}
