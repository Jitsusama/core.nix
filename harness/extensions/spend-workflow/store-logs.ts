/**
 * Every session log in pi's store, as the spend ledger lists them.
 *
 * pi keeps a session's log in a folder named for the folder it worked
 * in, and a host given the store itself as its session folder keeps
 * each log directly in it, under no folder. Both are listed: a pass
 * that walked the folders alone read 26 of one machine's 77 logs on
 * 16 December 2026, and none of the sessions started that day.
 */

import { type Dirent, readdirSync } from "node:fs";
import { join } from "node:path";

/** How a session log's name ends. */
const LOG = ".jsonl";

/** A session log in pi's store. */
export interface StoreLog {
	readonly path: string;
	/** Its file's name alone. */
	readonly name: string;
}

/** What lies in the folder at `path`, or nothing where it can't be listed. */
function entriesIn(path: string): Dirent[] {
	try {
		return readdirSync(path, { withFileTypes: true });
	} catch {
		// No folder, or one gone since it was named: it holds no log.
		return [];
	}
}

/**
 * Every log under `root`, in the order its names are listed: a plain
 * file lying directly in it, and each name in a folder beneath it, a
 * folder reached through a link too. A folder is read as a folder
 * whatever its name, and nothing is listed where `root` can't be.
 */
export function storeLogs(root: string): StoreLog[] {
	const found: StoreLog[] = [];
	for (const entry of entriesIn(root)) {
		const under = join(root, entry.name);
		if (entry.isFile()) {
			if (entry.name.endsWith(LOG))
				found.push({ path: under, name: entry.name });
			continue;
		}
		for (const { name } of entriesIn(under)) {
			if (name.endsWith(LOG)) found.push({ path: join(under, name), name });
		}
	}
	return found;
}
