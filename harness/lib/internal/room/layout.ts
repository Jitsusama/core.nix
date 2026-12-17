/**
 * A cloud machine's layout as this machine reads it: what its home
 * folder's own config tells (`../workplace/room.ts`), else what the
 * package held before a config could (`layout-told-before.ts`), with
 * the folders this package names itself under the root.
 *
 * It is read once for each home folder a process asks of: where a
 * lane's trees go and which folder a fence keeps are settled as a
 * session starts, and a config changed under a running session must
 * not move them apart from each other.
 */

import { homedir } from "node:os";
import { join } from "node:path";
import { ownConfig } from "../workplace/own-config.ts";
import { type RoomTold, settledRoom } from "../workplace/room.ts";
import { ROOM_BEFORE } from "./layout-told-before.ts";

/** A cloud machine's layout. */
export type RoomLayout = RoomTold;

/** The layout each home folder asked of was read as. */
const read = new Map<string, RoomLayout>();

/**
 * The layout the config under `home` tells, or the one held before a
 * config could where it tells none or can't be read.
 */
export function roomLayout(home: string = homedir()): RoomLayout {
	const known = read.get(home);
	if (known !== undefined) return known;
	const layout = settledRoom(ownConfig(home)).value ?? ROOM_BEFORE;
	read.set(home, layout);
	return layout;
}

/** Where a cloud machine keeps each repository's own checkout. */
export function roomCheckouts(layout: RoomLayout): string {
	return join(layout.root, "src");
}

/** Where a cloud machine's sessions cut their trees, each lane in its own. */
export function roomTrees(layout: RoomLayout): string {
	return join(layout.root, "trees");
}

/** The bare repository whose objects a cloud machine's trees borrow. */
export function roomStore(layout: RoomLayout): string {
	return join(layout.root, layout.store);
}

/** The folder whose presence, with the trees folder's, marks a cloud machine. */
export function roomMark(layout: RoomLayout): string {
	return join(roomStore(layout), "objects");
}

/**
 * Where a cloud machine's sessions cut the work tool's trees when their
 * home is not on its disk: beside the trees the node seats sessions in,
 * under a name no repository's tree takes.
 */
export function roomWork(layout: RoomLayout): string {
	return join(roomTrees(layout), ".pi-work");
}

/** The folders under the root whose repositories pi's git accepts. */
export function roomAccepted(
	layout: RoomLayout,
): readonly (readonly string[])[] {
	return [["src"], ["trees"], ...layout.repositories];
}
