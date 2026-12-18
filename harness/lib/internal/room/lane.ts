/**
 * The folder a spawn makes a session on a cloud room, its lane, and
 * whether a folder is the one a spawn made for a given session.
 *
 * A spawn names the folder from the start's own name, which is the
 * id the session it starts then runs under: the second that name was
 * made and its last eight characters. So a session can tell the
 * folder made for it from every other by its own id alone, with no
 * record kept of the making, and what takes a lane away at its
 * session's end (`lane-goes.ts`) takes no folder of another shape,
 * no other session's and none a hand made. A start that didn't name
 * its session, as a command of the caller's own, began in a folder
 * named for no session, which nothing here knows again: it stays.
 */

import { lstatSync } from "node:fs";
import { basename } from "node:path";
import { type RoomLayout, roomLayout, roomTrees } from "./layout.ts";

/** Whether anything lies at `path`, one that can't be looked at counting as there. */
export function liesAt(path: string): boolean {
	try {
		return lstatSync(path, { throwIfNoEntry: false }) !== undefined;
	} catch {
		// Unreadable: something lies there that a capture must not write over.
		return true;
	}
}

/**
 * The folder a lane started on a room works in, under the room's trees,
 * named as start-world names one: its quest's short id, the minute and
 * second its start was named (month to second, UTC), and the last eight
 * characters of that name. `once` is the start's own name, a session's
 * kind of id, so a start asked again under its kept name names the same
 * folder. Only lowercase letters, digits and hyphens reach the name.
 */
export function roomLaneFor(
	questId: string,
	once: string,
	room: RoomLayout = roomLayout(),
): string {
	const plain = (word: string) => word.toLowerCase().replace(/[^a-z0-9]/g, "");
	const hex = once.replace(/-/g, "");
	const at = new Date(Number.parseInt(hex.slice(0, 12), 16));
	const two = (n: number) => String(n).padStart(2, "0");
	const stamp = Number.isNaN(at.getTime())
		? ""
		: [
				at.getUTCMonth() + 1,
				at.getUTCDate(),
				at.getUTCHours(),
				at.getUTCMinutes(),
				at.getUTCSeconds(),
			]
				.map(two)
				.join("");
	const parts = [
		plain(questId.split("-").pop() ?? ""),
		stamp,
		plain(hex.slice(-8)),
	].filter((part) => part !== "");
	return `${roomTrees(room)}/${parts.join("-") || "lane"}`;
}

/** A lane's name: a hypha's short id, ten digits of a time and eight of a name. */
const LANE_NAME = /^([a-z0-9]+)-\d{10}-[0-9a-f]{8}$/;

/** Whether `name` has a lane's shape, whichever session it was made for. */
export function laneShaped(name: string): boolean {
	return LANE_NAME.test(name);
}

/**
 * The eight characters a session's id, or a lane's name, ends in:
 * those a start names a session's folder by.
 */
export const tailOf = (name: string): string =>
	name.replace(/-/g, "").slice(-8).toLowerCase();

/**
 * Whether `folder` is the one a spawn names for `session`: right in
 * the room's trees, of a lane's shape, and named by that session's
 * own id, for whatever hypha it was made.
 */
export function laneMadeFor(
	folder: string,
	session: string,
	room: RoomLayout = roomLayout(),
): boolean {
	const hypha = LANE_NAME.exec(basename(folder))?.[1];
	return hypha !== undefined && roomLaneFor(hypha, session, room) === folder;
}
