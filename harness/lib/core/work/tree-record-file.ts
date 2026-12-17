/**
 * Where a tree's record is filed: one file a key in the records'
 * folder. Said once, since the file is also what a record's lock is
 * taken on, and whoever rewrites a record beside the memory (the sweep
 * that ends a gone row, rows-ended.ts) must hold off the same writers.
 */

import { join } from "node:path";

/** The file the record under `key` is kept in, within `dir`. */
export function recordFile(dir: string, key: string): string {
	return join(dir, `${key.replaceAll("/", "-")}.json`);
}
