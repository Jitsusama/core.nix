/**
 * The list of orchestrators the desktop once read, emptied.
 *
 * Until 16 December every open hypha marked `orchestrator: true` was
 * listed in `orchestrators.json` in quest-workflow's state folder, for
 * the launcher's Agents place to show and offer to open. Nothing lists
 * one now. A file an earlier install wrote still stands on a machine
 * that had one, though, and what it lists is drawn for good unless it
 * is emptied: on 16 December a laptop's still named two hyphae hours
 * after every mark a live session named was cleared.
 *
 * So the quest index's pass (`keepDesktopListsCurrent`) empties it
 * where it stands and says more than an empty list, and writes it
 * never after. The file keeps its place, since the agents daemon and
 * the launcher watch its path and the daemon finds the harness's
 * folder by it; a machine that never had one gets none.
 *
 * This goes once nothing reads the file (the agents daemon's
 * `--orchestrators` and the launcher's Orchestrators.qml) and every
 * machine's laid harness has held it for a pass.
 */

import { existsSync } from "node:fs";
import { join } from "node:path";
import { stateDir } from "../../../lib/internal/paths.ts";
import { writeWhenChanged } from "./file.ts";

/** Where the list was kept. */
export function orchestratorsPath(): string {
	return join(stateDir("quest-workflow"), "orchestrators.json");
}

/**
 * Empty the list at `path` where a file stands there and says anything
 * but an empty list, by a rename so a reader never sees half a file.
 * Answers whether it wrote.
 */
export function emptyOrchestrators(
	path: string = orchestratorsPath(),
): boolean {
	return existsSync(path) && writeWhenChanged(path, { orchestrators: [] });
}
