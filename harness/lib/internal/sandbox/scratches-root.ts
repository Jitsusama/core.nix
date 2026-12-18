/**
 * Where the hyphae's scratches lie as a sandbox reads it, and the
 * stores of them it keeps whole beside the one it reads.
 *
 * Every other reader takes the root from `PI_QUEST_WORKSPACES`, else
 * the cache folder (`../quest/workspace/workspace-root.ts`). A sandbox
 * can't rest on that: a cloud room keeps every hypha's scratch in its
 * node's cache and names that store to its sessions, and a run the
 * node starts through a launcher outside pi is handed no such word.
 * Read from the variable alone, such a run's fence kept the home's
 * cache and left every hypha's scratch on the room, and the carries'
 * staging beside them, for its command to write (18 December 2026,
 * shown on a room). So where the caller names no store, the machine's
 * own layout says it (`roomScratches`, `../room/place.ts`), and only a
 * machine that is no room reads the cache.
 *
 * A caller's word still wins, as a room's start and a test's own
 * store need, but it opens no room's store: one the sandbox doesn't
 * read as its root is kept whole ({@link scratchesKeptWhole}), so no
 * command writes there whatever its caller set. The cache's own is
 * kept so only under a caller that named none on a room, where
 * scratches made before the room named its store still lie: a session
 * there names the room's store and is told its scratch by a link in
 * the cache's, which pi's file tools judge by that name, so under a
 * caller that named a store the cache's stays as it was.
 */

import { lstatSync, realpathSync } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import {
	cacheWorkspacesRoot,
	questTempsRoot,
} from "../quest/workspace/workspace-root.ts";
import { roomScratches } from "../room/place.ts";

/**
 * The scratches' root as a sandbox reads it: the folder
 * `PI_QUEST_WORKSPACES` names, else a room's own store, `room`, else
 * the cache folder's.
 */
export function scratchesRoot(
	room: string | undefined = roomScratches(),
): string {
	return process.env.PI_QUEST_WORKSPACES || room || cacheWorkspacesRoot();
}

/**
 * Where the hyphae's temporary folders lie apart from their scratches
 * as a sandbox reads it, by the root it reads (`questTempsRoot`).
 */
export function tempsRoot(): string | undefined {
	return questTempsRoot(scratchesRoot());
}

/** Where `path` leads, or the path itself where it can't be followed. */
function led(path: string): string {
	try {
		return realpathSync(path);
	} catch {
		// Not there, or unreadable: held by its name, as a bind would be.
		return resolve(path);
	}
}

/** Whether a folder itself, no link to one, stands at `path`. */
function isFolderItself(path: string): boolean {
	try {
		return lstatSync(path).isDirectory();
	} catch {
		// Not there, or unreadable: nothing a bind could keep.
		return false;
	}
}

/**
 * The stores of scratches a sandbox keeps whole, since it reads
 * another as its root: `room`, a room's own, under a caller that
 * named another store, and the cache folder's under a caller that
 * named none where the room's is read. None on a machine that is no
 * room.
 *
 * Each is named where the folders above it lead and by its own name,
 * and kept only where a folder itself stands there. A store's own
 * name is never followed: the cache's lies in ground a fenced command
 * writes, and a link planted there would have a later run bind
 * whatever it led to, read-only and last, over what the fence had
 * emptied (a runtime folder's sockets, say). A link holds no scratch
 * to keep.
 */
export function scratchesKeptWhole(
	room: string | undefined = roomScratches(),
): readonly string[] {
	if (room === undefined) return [];
	const named = process.env.PI_QUEST_WORKSPACES;
	const root = led(scratchesRoot(room));
	return [room, ...(named ? [] : [cacheWorkspacesRoot()])]
		.map((store) => join(led(dirname(store)), basename(store)))
		.filter((store) => store !== root && isFolderItself(store));
}
