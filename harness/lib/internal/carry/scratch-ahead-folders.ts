/**
 * The folders a pass ahead's files are laid in, taken out of and
 * moved from (scratch-ahead-laid.ts, scratch-ahead-placed.ts), held
 * open so nothing is led out of them.
 *
 * The passes' folder lies under `bulk/<the machine left>/` in a
 * hypha's scratch, where a fenced command of another session of the
 * hypha can write, and the scratch its files are placed into is
 * that command's to write too. So each folder gone into is opened
 * through no link, from the scratch down, and what is done in it
 * goes by the folder as it is held (scratch-laid.ts's rule for
 * every writer into a scratch): a link put where one stood since
 * is never gone through. Where a system gives a held folder no path
 * of its own, as off Linux, each is gone by where it stood, and
 * whoever moves or removes there looks again first ({@link stillAt}).
 */

import {
	closeSync,
	existsSync,
	fstatSync,
	lstatSync,
	mkdirSync,
	openSync,
} from "node:fs";
import { join } from "node:path";
import { removeNamedIn } from "../files/remove-tree.ts";
import { HELD_PATHS, HOLD_FOLDER } from "./scratch-laid.ts";

/** A folder held open. */
export interface HeldFolder {
	readonly fd: number;
	/** Where it stood when it was opened. */
	readonly path: string;
	/** The folder it was opened in; none for the one a walk begins at. */
	readonly above?: HeldFolder;
}

/** Why nothing is done in a folder that no longer stands where it was opened. */
export const FOLDER_MOVED = "its folder here is not the one that was looked at";

/** Whether this system gives a folder held open a path of its own, looked at once. */
const BY_HELD = existsSync(HELD_PATHS);

/** Whether this system gives a folder held open a path of its own. */
export const byHeld = (): boolean => BY_HELD;

/** The path `held` is gone by: its own as it is held, or where it stood. */
export function pathOf(held: HeldFolder): string {
	return byHeld() ? `${HELD_PATHS}/${held.fd}` : held.path;
}

/** The name `name` in the folder `held`, by the folder as it is held. */
export function nameIn(held: HeldFolder, name: string): string {
	return join(pathOf(held), name);
}

/**
 * Empties the folder `name` in `held`, whatever stands at its name
 * there, and makes it, by the folder as it is held.
 */
export function madeEmptyIn(held: HeldFolder, name: string): void {
	removeNamedIn(pathOf(held), name);
	mkdirSync(nameIn(held, name));
}

/** Whether `held`, and each folder it was opened through, stands where it did. */
export function stillAt(held: HeldFolder): boolean {
	const at = lstatSync(held.path, { throwIfNoEntry: false });
	const open = fstatSync(held.fd);
	const same =
		at?.isDirectory() === true && at.ino === open.ino && at.dev === open.dev;
	return same && (held.above === undefined || stillAt(held.above));
}

/**
 * Holds open the folder `name` in `above`, or the folder at `name`
 * where a walk begins there, through no link: it throws where a
 * link or no folder stands at its name.
 */
export function heldIn(name: string, above?: HeldFolder): HeldFolder {
	if (above === undefined)
		return { fd: openSync(name, HOLD_FOLDER), path: name };
	const fd = openSync(nameIn(above, name), HOLD_FOLDER);
	return { fd, path: join(above.path, name), above };
}

/** Lets `held` go, and each folder it was opened through. */
export function letGo(held: HeldFolder | undefined): void {
	for (let one = held; one !== undefined; one = one.above) closeSync(one.fd);
}

/**
 * Holds open the folder `within` leads to from the folder at `top`,
 * a name at a time and each through no link; it throws where one
 * of them is a link or no folder, with none left held.
 */
export function heldUnder(top: string, within: readonly string[]): HeldFolder {
	let held = heldIn(top);
	try {
		for (const name of within) held = heldIn(name, held);
	} catch (error) {
		letGo(held);
		throw error;
	}
	return held;
}
