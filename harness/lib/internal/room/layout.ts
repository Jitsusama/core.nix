/**
 * A cloud machine's layout as this machine reads it: what its home
 * folder's own config tells (`../workplace/room.ts`), else what the
 * package held before a config could (`layout-told-before.ts`), with
 * the folders this package names itself under the root.
 *
 * It is read once for each home folder a process asks of, whichever
 * of the package's module instances asks: where a lane's trees go,
 * which folder a fence keeps and where pi's git runs are decided by
 * extensions pi loads apart, and a config changed under a running
 * session must not move them apart from each other.
 *
 * A config that tells a layout out of shape, or can't be read at all,
 * is read as the one held before too, and the reading keeps how it
 * failed so what reports the key can say so. That is what a machine
 * did before a config could tell, so nothing is looser for it; it is
 * no answer for a place laid out otherwise, whose machine would then
 * read as no cloud machine. Refusing there instead comes with the
 * removal of the layout held before, when unread no longer has
 * anything safe to fall to.
 */

import { homedir } from "node:os";
import { join } from "node:path";
import { processGlobal } from "../process/process-global.ts";
import { ownConfig } from "../workplace/own-config.ts";
import { type RoomTold, settledRoom } from "../workplace/room.ts";
import type { KeyUnread } from "../workplace/workplace.ts";
import { ROOM_BEFORE } from "./layout-told-before.ts";

/** A cloud machine's layout. */
export type RoomLayout = RoomTold;

/** A layout as a home folder's config was read for it. */
export interface RoomReading {
	readonly layout: RoomLayout;
	/** How the config failed to tell one, where it tried and couldn't be read. */
	readonly unread?: KeyUnread;
}

/** The reading each home folder asked of was given, one for the process. */
const readings = (): Map<string, RoomReading> =>
	processGlobal("room-layout-readings", () => new Map<string, RoomReading>());

/**
 * The layout the config under `home` was read as, and how it failed
 * where it couldn't be read: what it tells, else the one held before a
 * config could.
 */
export function roomReading(home: string = homedir()): RoomReading {
	const known = readings().get(home);
	if (known !== undefined) return known;
	const settled = settledRoom(ownConfig(home));
	const reading: RoomReading =
		settled.unread === undefined
			? { layout: settled.value ?? ROOM_BEFORE }
			: { layout: ROOM_BEFORE, unread: settled.unread };
	readings().set(home, reading);
	return reading;
}

/** The layout the config under `home` was read as. */
export function roomLayout(home: string = homedir()): RoomLayout {
	return roomReading(home).layout;
}

/**
 * Has the suite's own home folder read as `layout`, whatever the
 * machine the tests run on tells in its config, so a case that leaves
 * the layout unsaid is the same case on every machine. A case that
 * tells a layout names a home folder of its own.
 */
export function useRoomLayoutForTests(layout: RoomLayout): void {
	readings().set(homedir(), { layout });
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
