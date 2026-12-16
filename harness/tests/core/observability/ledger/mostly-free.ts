/**
 * A ledger most of whose file is free pages, as a dropped table leaves
 * one, for the tests of what gives those pages back.
 */

import { openDb } from "../../../../lib/core/internal/sqlite/db.ts";

/**
 * Give the ledger at `path` a table of `rows` rows, each about a page,
 * and drop it, so its pages stand free in a file that keeps its size.
 * The write-ahead log is emptied, so the file's bytes are the whole
 * of it.
 */
export async function droppedTable(path: string, rows: number): Promise<void> {
	const raw = await openDb(path);
	try {
		await raw.exec("CREATE TABLE gone (at INTEGER PRIMARY KEY, filler BLOB)");
		await raw.exec("BEGIN");
		for (let at = 0; at < rows; at += 1) {
			await raw.run("INSERT INTO gone VALUES (?, randomblob(3000))", [at]);
		}
		await raw.exec("COMMIT");
		await raw.exec("DROP TABLE gone");
		await raw.exec("PRAGMA wal_checkpoint(TRUNCATE)");
	} finally {
		await raw.close();
	}
}
