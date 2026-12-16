/**
 * The quest's temporary folder as the disk holds it, for a carry
 * that asks whether a session wrote anything in it.
 *
 * Every loaded quest has one, and the harness keeps its own there
 * (scratch-goes.ts's `isTmpOwn`), so that the folder stands says
 * nothing. It is named as staying only where something else lies in
 * it, and for a machine that doesn't lay it, where it stays whole,
 * it is needed only for what is lost with it: a count by its name
 * alone would hold every machine whose sessions ran a command.
 */

import type { Dirent } from "node:fs";
import { lstat, readdir } from "node:fs/promises";
import { join } from "node:path";
import { isTmpOwn, isTmpPrivate, staysByName, WHY } from "./scratch-goes.ts";

const TMP = "tmp";

/** The entries right in the folder at `at`, or nothing where it can't be read. */
const heldIn = (at: string): Promise<Dirent[] | undefined> =>
	readdir(at, { withFileTypes: true }).catch(() => undefined);

/**
 * Whether `entry` right in the scratch is the quest's temporary
 * folder holding nothing but the harness's own: every loaded quest
 * has one, so it is named as staying only where a command wrote
 * there.
 */
export async function isIdleTmp(
	scratch: string,
	entry: Dirent,
): Promise<boolean> {
	if (entry.name !== TMP || !entry.isDirectory()) return false;
	const held = await heldIn(join(scratch, TMP));
	return held?.every((one) => isTmpOwn(`${TMP}/${one.name}`)) ?? false;
}

/**
 * Whether the quest's temporary folder at `at`, which stays whole,
 * holds anything lost with its machine: a file or a folder right in
 * it that is not the harness's own, not build output by its name,
 * and not one `passed` says went another way (a tree the carry took
 * or left, which is said for itself, or a path its session's list
 * sent). A link, a pipe, a socket or a device there is a run's
 * leaving, and so is what its owner alone may read. A folder that
 * can't be read may hold a session's files, so it is needed.
 */
export async function tmpIsNeeded(
	at: string,
	passed: (name: string) => boolean,
): Promise<boolean> {
	const held = await heldIn(at);
	if (held === undefined) return true;
	for (const one of held) {
		const path = `${TMP}/${one.name}`;
		if (isTmpOwn(path) || passed(one.name)) continue;
		if (!one.isFile() && !one.isDirectory()) continue;
		if (one.isDirectory() && staysByName(one.name, false) === WHY.built) {
			continue;
		}
		const stood = await lstat(join(at, one.name)).catch(() => undefined);
		if (stood === undefined || !isTmpPrivate(path, stood.mode)) return true;
	}
	return false;
}
