/**
 * The home folder by every name the machine gives it. Not written yet:
 * each answer here is what the fence did before it read a mount table,
 * so the cases beside it fail on what they ask.
 */

import type { Disk } from "./fence-disk.ts";

/** The other names the mount table gives the home folder `home`. */
export function otherHomeNames(_home: string, _disk: Disk): string[] {
	return [];
}

/** `args` with each mount in the home laid again by its other names. */
export function heldByEachName(
	args: readonly string[],
	_home: string,
	_disk: Disk,
): string[] {
	return [...args];
}

/** `path` by the home's own name, where it is named by one of `others`. */
export function byHomeName(
	path: string,
	_home: string,
	_others: readonly string[],
): string {
	return path;
}
