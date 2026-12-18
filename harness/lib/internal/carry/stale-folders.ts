/**
 * The folders a carry's own run made for its work and a killed run
 * left behind, taken away by the next.
 *
 * A carry ends a run at its clock by killing it, and a killed run
 * takes nothing away: the bundle a pack was making inside a fence
 * (fenced-forms.ts), the copies a read for a credential laid for
 * gitleaks (credential-files.ts). Each such run names its folder by
 * a word of its own and takes away, before it makes one, every
 * folder of that word older than any run of its kind still going.
 * A younger one may be another session's, at work now, and stays.
 */

import { readdirSync, statSync } from "node:fs";
import { join } from "node:path";
import { tidyTree } from "../files/remove-tree.ts";

/**
 * Takes away each folder in `place` whose name starts with `word`
 * and that was last written more than `olderMs` before `now`. It
 * never throws: a folder that can't be listed, read or removed
 * stays.
 */
export function staleFoldersGone(
	place: string,
	word: string,
	olderMs: number,
	now = Date.now(),
): void {
	let names: string[] = [];
	try {
		names = readdirSync(place);
	} catch {
		// A folder that can't be listed holds nothing this can take away.
	}
	for (const name of names) {
		if (!name.startsWith(word)) continue;
		try {
			const folder = join(place, name);
			if (now - statSync(folder).mtimeMs > olderMs) tidyTree(folder);
		} catch {
			// Another run took it away first.
		}
	}
}
