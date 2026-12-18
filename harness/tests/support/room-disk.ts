/**
 * The machine's disk read as no room's, or as a room's, for cases that
 * leave a room's work folder unsaid. Unsaid, the code asks the machine
 * (`roomWorkFolder`), and a cloud room, where the gate runs, answers
 * with its real work folder: a case that means "off a room" by saying
 * nothing then reads the room it runs on. Only the root and the two
 * folders that make a disk a room's are answered for; every other path is read as
 * it is, a case's own scratch folders under a room's disk included.
 */

import { vi } from "vitest";
import {
	type RoomLayout,
	roomLayout,
	roomMark,
	roomTrees,
} from "../../lib/internal/room/layout.ts";
import { MACHINE_DISK } from "../../lib/internal/room/place.ts";

/** The folders whose presence makes this machine's disk a room's. */
const MAKES_A_ROOM = [
	roomLayout().root,
	roomMark(roomLayout()),
	roomTrees(roomLayout()),
];

/**
 * A room's layout at `root`, of the cases' own: a bare repository
 * called `reef.git` marks it, and a large repository keeps its own
 * checkout and trees under `home/basin`.
 */
export function roomAt(root: string): RoomLayout {
	return {
		root,
		store: "reef.git",
		repositories: [
			["home", "basin", "git"],
			["home", "basin", "trees"],
		],
	};
}

const really = MACHINE_DISK.isFolder;

/** Read the machine's disk as no room's, until mocks are restored. */
export function offARoom(): void {
	vi.spyOn(MACHINE_DISK, "isFolder").mockImplementation(
		(path) => !MAKES_A_ROOM.includes(path) && really(path),
	);
}

/** Read the machine's disk as a room's, until mocks are restored. */
export function onARoom(): void {
	vi.spyOn(MACHINE_DISK, "isFolder").mockImplementation(
		(path) => MAKES_A_ROOM.includes(path) || really(path),
	);
}
