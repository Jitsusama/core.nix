/**
 * A cloud machine's layout said on one line, for what reports a
 * machine's config: its root, the bare repository that marks it, how
 * many further folders of repositories it tells, the path its trees
 * are reached by from a home and the opening its machines' names have. Untold, or unread for a reason, it says the
 * layout held before a config could tell one
 * (`layout-told-before.ts`), since that is what the machine then
 * goes by.
 *
 * Two things a config can do take every fence's hold off the work
 * folder a cloud machine's sessions share, and nothing else says
 * either, so the line does: a layout told that marks no cloud machine
 * here, on a machine the layout held before marks, and a root that is
 * a link, which is read as no folder (`place.ts`). Each says what to
 * tell instead.
 */

import { lstatSync } from "node:fs";
import type { RoomTold } from "../workplace/room.ts";
import { roomBefore } from "./layout.ts";
import { roomWorkFolder } from "./place.ts";

const LABEL = "Where a cloud machine keeps what its sessions share";

/** How many further folders of repositories a layout tells, in words. */
function further(count: number): string {
	if (count === 0) return "no further folder";
	return count === 1 ? "1 further folder" : `${count} further folders`;
}

/** How a layout's cloud machines are known by name, in words. */
function named(machines: string | undefined): string {
	return machines === undefined
		? "no cloud machine known by its name"
		: `a cloud machine known by a name that opens ${machines}`;
}

/** How a layout's trees are reached from a home, in words. */
function reached(link: readonly string[] | undefined): string {
	return link === undefined
		? "its trees reached from no home"
		: `its trees reached from a home by ~/${link.join("/")}`;
}

/** A layout in words. */
function where(layout: RoomTold): string {
	const { root, store, repositories, machines, link } = layout;
	return `under ${root}, marked by ${store} there, with ${further(repositories.length)} of repositories, ${reached(link)}, and ${named(machines)}`;
}

/** Whether a link stands at `path`; no where nothing does or it can't be read. */
function isLink(path: string): boolean {
	try {
		return (
			lstatSync(path, { throwIfNoEntry: false })?.isSymbolicLink() === true
		);
	} catch {
		// Unreadable: nothing can be said of it, so nothing is.
		return false;
	}
}

/**
 * What a layout in force leaves unkept on this machine, as a sentence
 * that says what to tell instead, or nothing where it leaves nothing.
 */
function unkept(told: RoomTold | undefined, held: RoomTold): string {
	const marksNone =
		told !== undefined && roomWorkFolder(undefined, told) === undefined;
	if (marksNone && roomWorkFolder(undefined, held) !== undefined) {
		return `. This machine is laid out as it was before a config could say, under ${held.root} and marked by ${held.store} there, and no fence keeps the work folder there while the config tells another layout: tell ${held.root} as the root and ${held.store} as the store, or move what the machine's sessions share`;
	}
	const { root } = told ?? held;
	return isLink(root)
		? `. ${root} is a link on this machine, and a root is read as the folder itself, so the machine is read as no cloud machine and no fence keeps a work folder under it: tell the folder the link leads to as the root`
		: "";
}

/**
 * The line for the layout a config `told`, or for none: untold, or
 * unread for `why`. `held` is the layout a machine goes by where its
 * config tells none.
 */
export function roomSaid(
	told: RoomTold | undefined,
	why: string | undefined,
	held: RoomTold = roomBefore(),
): string {
	const left = unkept(told, held);
	if (told !== undefined) return `${LABEL}: ${where(told)}${left}`;
	const before = `so as it was before a config could say, ${where(held)}${left}`;
	return why === undefined
		? `${LABEL}: none told, ${before}`
		: `${LABEL}: none read, since ${why}, ${before}`;
}
