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
 * are read, so `machineHidden` refuses it in words.
 *
 * A row below such a place is the ordinary one, a tool's logins under
 * pi's state for one, and is taken. Nothing here reads the rows'
 * config: it is handed the rows, so `fence-hidden.ts` reads this and
 * this reads nothing that reads it.
 */

import { join, sep } from "node:path";
import { workDir } from "../paths.ts";
import {
	questSharesRoot,
	questWorkspacesRoot,
} from "../quest/workspace/workspace-root.ts";
import type { HiddenPlace } from "../workplace/hidden.ts";
import type { FollowedReader } from "./fence-hidden-rows.ts";
import { FENCE_FOLDER, READ_ONLY } from "./fence-read-only.ts";

/** A place the fence lays itself, and what it is, as a refusal says it. */
export interface OwnPlace {
	/** Where it lies. */
	readonly at: string;
	/** What it is, as a clause. */
	readonly what: string;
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
 * so one a setting names outside the home is no row's to reach. The
 * trees' folder is named as `cutTreeDir` in `work-records.ts` names
 * it, which this can't read: that file reads the fence, by way of the
 * broker, so the two would read each other. A case holds the two to
 * one folder.
 */
export function fencesOwn(home: string): readonly OwnPlace[] {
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
			at: questWorkspacesRoot(),
			what: "where the quests' scratch folders lie",
		},
		{
			at: questSharesRoot(),
			what: "where the quests' shared folders lie",
		},
		{
			at: join(workDir(), "trees"),
			what: "where the work broker cuts its trees",
		},
	];
}

/** Whether `path` lies inside `folder`, and isn't it. */
const below = (path: string, folder: string): boolean =>
	path.startsWith(folder.endsWith(sep) ? folder : `${folder}${sep}`);

/**
 * The first of `places` that is, or lies above, one of `own`, with the
 * first such place in `own`'s order. A file's row empties no folder, so
 * it is held only against the place it names. Each is held as it is
 * named and as `followed` says it really lies, the row from the home as
 * named and as followed too, since a row's place needn't be there yet
 * for its links to be followed. Names are held as written: a row that
 * differs from the disk by its spelling is `partedFromDisk`'s to
 * refuse.
 */
export function broadRow(
	places: readonly HiddenPlace[],
	home: string,
	own: readonly OwnPlace[],
	followed: FollowedReader,
): BroadRow | undefined {
	const lies = own.map((place) => ({
		place,
		at: [...new Set([place.at, followed(place.at)])],
	}));
	for (const [index, { home: row }] of places.entries()) {
		const folder = row.endsWith("/");
		const name = folder ? row.slice(0, -1) : row;
		const named = join(home, name);
		const rows = [
			...new Set([named, followed(named), join(followed(home), name)]),
		];
		for (const { place, at } of lies) {
			if (at.some((one) => rows.includes(one))) {
				return { row: index + 1, place, above: false };
			}
			const above =
				folder && at.some((one) => rows.some((over) => below(one, over)));
			if (above) return { row: index + 1, place, above: true };
		}
	}
	return undefined;
}
