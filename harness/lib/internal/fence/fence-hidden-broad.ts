/**
 * A machine's rows held against what the fence itself lays under the
 * home folder.
 *
 * The fence empties each hidden folder after it has bound the home's
 * entries, the work broker's trees and the quests' folders, and before
 * it lays npm's and Docker's stand-ins. So a row that is, or lies
 * above, one of those places would empty what the fence laid there: a
 * session would start in an emptied tree, or bubblewrap would fail to
 * make a mount point in an emptied read-only folder and refuse every
 * command, and neither says why. Such a row is found here, as the rows
 * are read, so `machineHidden` refuses it in words. An entry the fence
 * keeps read-only is held whole, though the fence lays nothing more in
 * some of them: which it does may change with the fence, and a row
 * that slipped past would say nothing.
 *
 * A row and a place are held by their names alone, from the home as
 * named and as its own link leads, which no fenced command can move.
 * No other link is followed: a command can lay one where it may write,
 * the fence's own folder among them, and a link that led one of these
 * places to a sound row's place would have that row refused, and the
 * hide taken out to mend it. A link at a row's own place is the
 * disk's to refuse, by the link (`fence-hidden-rows.ts`). So a folder
 * the fence lays where a link leads, as Docker's settings may, is
 * held by its name alone.
 *
 * A row below such a place is the ordinary one, a tool's logins under
 * pi's state for one, and is taken. Nothing here reads the rows'
 * config: it is handed the rows, so `fence-hidden.ts` reads this and
 * this reads nothing that reads it.
 */

import { join, sep } from "node:path";
import { questSharesRoot } from "../quest/workspace/workspace-root.ts";
import { workDir } from "../room/place.ts";
import { scratchesRoot, tempsRoot } from "../sandbox/scratches-root.ts";
import type { HiddenPlace } from "../workplace/hidden.ts";
import { FENCE_FOLDER, READ_ONLY } from "./fence-read-only.ts";

/** A place the fence lays itself, and what it is, as a refusal says it. */
export interface OwnPlace {
	/** Where it lies. */
	readonly at: string;
	/** What it is, as a clause. */
	readonly what: string;
	/** The settings of pi's that place it, where any do, as a mend names them. */
	readonly set?: string;
}

/** A row that would empty a place of the fence's own. */
export interface BroadRow {
	/** Which row, counted from one. */
	readonly row: number;
	/** The place of the fence's own it would empty. */
	readonly place: OwnPlace;
	/** Whether the row lies above that place, rather than naming it. */
	readonly above: boolean;
}

/**
 * What the fence lays under `home` itself: each entry it keeps
 * read-only, its commands' own folder, and the folders a session works
 * in, which it binds back writable. The last three are where this
 * process's settings put them, as the fence that lays them reads them,
 * so one a setting names outside the home is no row's to reach, and
 * each says those settings, since moving one mends a row as well. The
 * trees' folder is named as `cutTreeDir` in `work-records.ts` names
 * it, which this can't read: that file reads the fence, by way of the
 * broker, so the two would read each other. A case holds the two to
 * one folder.
 */
export function fencesOwn(home: string): readonly OwnPlace[] {
	const temps = tempsRoot();
	return [
		...READ_ONLY.map((entry) => ({
			at: join(home, entry),
			what: "an entry the fence keeps read-only and lays itself",
		})),
		{
			at: join(home, FENCE_FOLDER),
			what: "where the fence keeps its commands' own state",
		},
		{
			at: scratchesRoot(),
			what: "where the hyphae's scratch folders lie",
			set: "PI_QUEST_WORKSPACES or XDG_CACHE_HOME",
		},
		// Only where a store is named for the scratches, since elsewhere a
		// quest's temporary folder is its scratch's own.
		...(temps
			? [
					{
						at: temps,
						what: "where the hyphae's temporary folders lie",
						set: "XDG_CACHE_HOME",
					},
				]
			: []),
		{
			at: questSharesRoot(),
			what: "where the hyphae's shared folders lie",
			set: "XDG_CACHE_HOME",
		},
		{
			at: join(workDir(), "trees"),
			what: "where the work broker cuts its trees",
			set: "PI_WORK_ROOT or XDG_STATE_HOME",
		},
	];
}

/** Whether `path` lies inside `folder`, and isn't it. */
const below = (path: string, folder: string): boolean =>
	path.startsWith(folder.endsWith(sep) ? folder : `${folder}${sep}`);

/**
 * The first of `places` that is, or lies above, one of `own`, with the
 * first such place in `own`'s order. `homes` is the home folder as
 * named and as its own link leads: a row is held from each, and a
 * place as it is named. A row written as a file's is held as one
 * written as a folder's: nothing lies below a file, so a place of the
 * fence's below it says a folder stands or will stand there, and the
 * row is wrong either way. Names are held as written: a row that
 * differs from the disk by its spelling is `partedFromDisk`'s to
 * refuse.
 */
export function broadRow(
	places: readonly HiddenPlace[],
	homes: readonly string[],
	own: readonly OwnPlace[],
): BroadRow | undefined {
	for (const [index, { home: row }] of places.entries()) {
		const name = row.endsWith("/") ? row.slice(0, -1) : row;
		const rows = homes.map((home) => join(home, name));
		for (const place of own) {
			if (rows.includes(place.at)) {
				return { row: index + 1, place, above: false };
			}
			if (rows.some((over) => below(place.at, over))) {
				return { row: index + 1, place, above: true };
			}
		}
	}
	return undefined;
}
