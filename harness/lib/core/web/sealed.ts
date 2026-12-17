/**
 * The one folder of pi's state pi keeps the person's cookies in outside
 * their own browser: the copy of Chrome's cookie file pi queries, every
 * site's cookies in it, and beside it the profile of the browser a tool
 * drives. Both lay in the temporary folder until 16 December 2026,
 * which with a hypha loaded is the hypha's scratch, where every fenced
 * command reads and writes.
 *
 * The profile holds none of the person's cookies on disk. pi sets them
 * into a context of its own, which Chrome keeps in memory: read on 16
 * December, a cookie so set was in no file of the profile forty seconds
 * on, and one set in the browser's own context was. It lies here
 * because a command that writes a profile as a browser starts from it
 * has a hand in that browser, which then carries the cookies, and
 * because pi sweeps the profiles' folder by path at each launch, so a
 * link laid at its name had pi remove what it led to
 * (`browser/profile.ts`).
 *
 * The fence hides this folder whole (`data/fence-hidden.json`, a row a
 * test holds to `sealedDir`) and makes it before each fence, as it
 * does every hidden folder within pi's state (`foldersMadeFirst`), so
 * a command finds it empty and sealed whatever pi lays here while it
 * runs. A Mac's profile hides pi's state whole.
 *
 * Only the place that row names counts. `sealedFolder` gives nothing
 * where pi's state lies elsewhere, under an `XDG_STATE_HOME` of its
 * own, which no fence hides and a command may write; and nothing where
 * the folder can't be written, as for a pi that itself runs in a
 * fence. Such a pi makes no copy, so it sets no cookie and drives a
 * signed-out browser, with no word why, its profile in the temporary
 * folder.
 *
 * Not closed. A pi begun before the row lays its fences by the list
 * it read, so its commands read this folder until it ends, and it
 * keeps the profile it began with in the temporary folder. What the
 * browser tool is asked to keep lies opened outside this folder: a
 * listing of a session's cookies among pi's stored results, a saved
 * signed-in state at the path named for it. A profile a killed pi
 * left stays here until the next launch sweeps it, a restart of the
 * machine no longer taking it; and code from before this folder
 * sweeps nothing here, so whoever takes this change back out removes
 * the folder.
 */

import { mkdirSync, mkdtempSync, rmdirSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { stateDir } from "../../internal/paths.ts";

/** Where the fence's row names the folder, from the home folder. */
const HIDDEN_AT = ".local/state/pi/agentic-harness.pi/web-sealed";

/** The folder itself, in pi's state. */
export function sealedDir(): string {
	return stateDir("web-sealed");
}

/**
 * The folder `name` within the sealed folder, made the person's alone
 * where it isn't there, or nothing where the fence hides no such
 * folder or it can't be written.
 */
export function sealedFolder(name: string): string | undefined {
	if (sealedDir() !== join(homedir(), HIDDEN_AT)) return undefined;
	const folder = join(sealedDir(), name);
	try {
		mkdirSync(folder, { recursive: true, mode: 0o700 });
		// Tried by making what the caller will, since a fence that
		// refuses by rule leaves the folder's mode saying yes.
		leftNothing(mkdtempSync(join(folder, ".tried-")));
		return folder;
	} catch {
		// Nothing to lay cookies in: the caller lays none.
		return undefined;
	}
}

/** Removes the empty folder a try made, which a sweep may have taken first. */
function leftNothing(tried: string): void {
	try {
		rmdirSync(tried);
	} catch {
		// Gone already: another pi's sweep of the folder took it.
	}
}
