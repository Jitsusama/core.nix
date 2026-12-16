/**
 * The session logs in pi's store that the spend ledger reads.
 *
 * pi keeps a session's log in a folder named for the folder it worked
 * in, and a host given the store itself as its session folder keeps
 * each log directly in it, under no folder. Both are listed: a pass
 * that walked the folders alone read 26 of one machine's 77 logs on
 * 16 December 2026, and none of the sessions started that day. No
 * deeper folder is listed, since nothing is known to write a log
 * there.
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

/** What lies in the folder at `path`. */
function entriesIn(path: string): Dirent[] {
	return readdirSync(path, { withFileTypes: true });
}

/** The names in the folder at `path` that end as a log's does. */
function logNamesIn(path: string): string[] {
	try {
		return entriesIn(path)
			.map(({ name }) => name)
			.filter((name) => name.endsWith(LOG));
	} catch {
		// No folder, or one gone since it was named: it holds no log.
		return [];
	}
}

/**
 * Each log directly in `root` and one folder beneath it, in the order
 * its names are listed: a plain file lying directly in it, and each
 * name in a folder beneath it, a folder reached through a link too. A
 * folder is read as a folder whatever its name. Throws where `root`
 * itself can't be listed: a store unread is not a store with no logs.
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
		for (const name of logNamesIn(under)) {
			found.push({ path: join(under, name), name });
		}
	}
	return found;
}
