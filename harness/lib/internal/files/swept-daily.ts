/**
 * A folder that keeps one file a session, swept of the files nothing
 * wrote to for a stretch. Each start of a session asks, and a host
 * starts every conversation on one thread, so the folder is listed
 * only once in a while for the machine: a stamp in it says when it
 * was last swept, whichever session did.
 *
 * Two folders are kept so, a session's wants through an absence
 * (extensions/away-workflow/kept-wants.ts) and the rows it holds for
 * its person's word (lib/guardian/kept-rows.ts). Each said this sweep
 * itself until the second was written; what differs between them is
 * how long each waits, which each still says.
 */

import {
	readdirSync,
	rmSync,
	statSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { clearWriting } from "../write-whole.ts";

/** The file in the folder whose time says when it was last swept. */
const SWEPT = ".swept";

/** What a sweep of one folder goes by, each time in ms. */
export interface Sweep {
	/** How often the folder is swept. */
	readonly every: number;
	/** How long what a writer that died left staged is kept. */
	readonly staged: number;
	/** How long a file nothing wrote to is kept. */
	readonly unwritten: number;
	/** The one file that stays however old, by its path. */
	readonly but?: string;
}

/** Whether `dir` was swept within `every` before `now`. */
function sweptLately(dir: string, now: number, every: number): boolean {
	try {
		const at = statSync(join(dir, SWEPT)).mtimeMs;
		return at <= now && now - at < every;
	} catch {
		// Never swept, as far as can be told: sweep.
		return false;
	}
}

/**
 * Take away each `.json` file of `dir` nothing wrote to in the time
 * `by` gives, but the one it names, and what a writer that died left
 * staged. A folder swept lately, or not yet made, is left alone.
 */
export function sweepUnwritten(dir: string, now: number, by: Sweep): void {
	if (sweptLately(dir, now, by.every)) return;
	let names: string[];
	try {
		names = readdirSync(dir);
		writeFileSync(join(dir, SWEPT), "");
		utimesSync(join(dir, SWEPT), now / 1000, now / 1000);
	} catch {
		// No folder yet: nothing was ever kept.
		return;
	}
	clearWriting(dir, now - by.staged);
	for (const name of names) {
		const file = join(dir, name);
		if (!name.endsWith(".json") || file === by.but) continue;
		try {
			if (now - statSync(file).mtimeMs >= by.unwritten) {
				rmSync(file, { force: true });
			}
		} catch {
			// Gone meanwhile, by another session's sweep.
		}
	}
}
