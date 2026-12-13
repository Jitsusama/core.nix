/**
 * A database turned to a write-ahead log, so its readers never wait on
 * its writer. Several may open one file at once, so the turning waits
 * where another opener holds the file.
 */

import { setTimeout as wait } from "node:timers/promises";
import { isRecord } from "../../../internal/record.ts";
import type { Db } from "./db.ts";

/** How long a statement waits on another connection's lock. */
const WAITS_MS = 5000;

/** How long a locked turning rests before it is asked again. */
const ASKED_AGAIN_MS = 20;

/** How a database is turned. */
export interface TurnOptions {
	/** How long the turning is asked again while the file is locked. */
	readonly waitsMs?: number;
}

/**
 * Have `db` wait on another connection's lock rather than fail at
 * once, and turn it to a write-ahead log.
 *
 * The wait is set first, so every statement after it waits. The
 * turning itself is not covered by it where another opener is turning
 * the same file: the driver says the file is locked at once. So a
 * locked turning is asked again, for as long as the wait every other
 * statement has, and only then is its refusal given. The wait is
 * counted between asks, so a last ask that itself waits on a lock can
 * take it to about twice that. Any other refusal is given at once.
 */
export async function turnedToWal(
	db: Db,
	options: TurnOptions = {},
): Promise<void> {
	await db.exec(`PRAGMA busy_timeout = ${WAITS_MS}`);
	const until = Date.now() + (options.waitsMs ?? WAITS_MS);
	for (;;) {
		try {
			await db.exec("PRAGMA journal_mode = WAL");
			return;
		} catch (error) {
			if (!locked(error) || Date.now() >= until) throw error;
			await wait(ASKED_AGAIN_MS);
		}
	}
}

/** Whether a refusal is the driver's word for a file another holds. */
function locked(error: unknown): boolean {
	return isRecord(error) && error.code === "SQLITE_BUSY";
}
