/**
 * The one folder of pi's state the person's cookies may lie in outside
 * their own browser: the profile of the browser a tool drives, which
 * pi sets their cookies into at each address it opens, and the copy of
 * Chrome's cookie file pi queries. Both lay in the temporary folder
 * until 16 December 2026, which with a hypha loaded is the hypha's
 * scratch, where every fenced command reads and writes.
 *
 * The fence hides this folder whole (`data/fence-hidden.json`, a row a
 * test holds to `sealedDir`) and makes it before each fence, as it
 * does every hidden folder within pi's state (`foldersMadeFirst`), so
 * a command finds it empty and sealed whatever pi lays here while it
 * runs. A Mac's profile hides pi's state whole.
 *
 * Not closed: the row names the folder from the home folder, so under
 * an `XDG_STATE_HOME` elsewhere it is not hidden, as with the host's
 * heap snapshots. A pi that itself runs in a fence finds the folder
 * empty and can make nothing in it. It reads none of the person's
 * cookies either, their browser's profile and its key being hidden
 * from it, so its browser's profile stays in the temporary folder and
 * no cookie is set into one there (`cookies/inject.ts`).
 */

import { accessSync, constants, mkdirSync } from "node:fs";
import { join, sep } from "node:path";
import { stateDir } from "../../internal/paths.ts";

/** The folder itself, in pi's state. */
export function sealedDir(): string {
	return stateDir("web-sealed");
}

/**
 * The folder `name` within the sealed folder, made the person's alone
 * where it isn't there, or nothing where it can't be made or written:
 * a state folder kept read-only, as a fence keeps it from a pi inside.
 */
export function sealedFolder(name: string): string | undefined {
	const folder = join(sealedDir(), name);
	try {
		mkdirSync(folder, { recursive: true, mode: 0o700 });
		accessSync(folder, constants.W_OK);
		return folder;
	} catch {
		// Nothing to lay cookies in: the caller lays none.
		return undefined;
	}
}

/** Whether `path` lies within the sealed folder. */
export function liesSealed(path: string): boolean {
	return path.startsWith(`${sealedDir()}${sep}`);
}
