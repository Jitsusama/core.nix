/**
 * What a hypha's scratch still holds in its `tmp/`, brought across to
 * its temporary folder where that lies apart (workspace.ts).
 *
 * Until 16 December a cloud room's `TMPDIR` led into the scratch's own
 * `tmp/`; since, it leads to a folder apart, made the account's alone.
 * A session begun before that and begun again after it met a `TMPDIR`
 * that held nothing: on 17 December one lost some forty scripts and
 * two days' counts from under it, and two more lost a file or two,
 * though each still lay in the scratch, where nothing looked.
 *
 * So what the `tmp/` holds is moved, by name, into the folder apart.
 * Only what this account made itself, since the folder apart is its
 * alone and the scratch is a store a group writes; never a link, which
 * the harness lays again (its compiled cache is one); and never over a
 * name that stands there already, which the session made since. What
 * can't be moved stays where it is: nothing is removed.
 */

import { lstatSync, readdirSync, renameSync } from "node:fs";
import { join } from "node:path";

/**
 * Move each entry of the folder `from` that this account owns, and
 * that is no link, into the folder `to`, where no entry of its name
 * stands; answers the names moved.
 */
export function bringTempAcross(from: string, to: string): readonly string[] {
	const moved: string[] = [];
	let names: readonly string[];
	try {
		names = readdirSync(from);
	} catch {
		// No `tmp/` was ever made there, so nothing was left in one.
		return moved;
	}
	const account = process.getuid?.();
	for (const name of names) {
		try {
			const stat = lstatSync(join(from, name));
			if (stat.isSymbolicLink()) continue;
			if (account !== undefined && stat.uid !== account) continue;
			if (lstatSync(join(to, name), { throwIfNoEntry: false })) continue;
			renameSync(join(from, name), join(to, name));
			moved.push(name);
		} catch {
			// Gone since, or on another disk: it stays where it is, unlost.
		}
	}
	return moved;
}
