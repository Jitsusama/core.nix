/**
 * The doors a machine's owner lays into the agent fence, read and
 * weighed (`fence-doors.ts` says what a door is and lays it).
 *
 * The machine says them in a file only root can write,
 * `/etc/pi-sandbox/fence-doors.json`, as `{"doors": {"NAME": "FOLDER"}}`.
 * A file of its own beside the machine's grants, not a key in them: a
 * harness older than this one refuses a grants file whole for a key it
 * doesn't know, and would take every grant from a machine that named a
 * door. It is honoured under the grants' own check (`rootOnlyJson`):
 * a plain file, root's and writable by root alone, in a folder that is
 * the same. One entry that can't be taken refuses the whole file,
 * naming the entry, as a grant's does.
 *
 * A name is one path part, and is never one that is, holds or lies in
 * a door the fence lays itself or keeps out, the GitHub door's sessions
 * or pi's own folder there (`meets`, as a grant below the runtime folder
 * is weighed). A folder is absolute, in its plainest form and under
 * `/run`, where only root makes a path; never a runtime folder or a
 * home or anything in one, nor anything that is, holds or lies in a
 * socket the fence keeps out. It and each folder above it up to `/run`
 * must be a folder, no link, root's and writable by root alone, as a
 * unit of root's lays one, so no account's command puts a socket of its
 * own where a fenced command will look. A folder that isn't there is
 * skipped without a word, so a machine whose relay isn't up, or has
 * none, is as it was.
 */

import { dirname, isAbsolute, normalize } from "node:path";
import {
	GRANT_DISK,
	type GrantDisk,
	type GrantPlace,
	rootOnlyJson,
} from "../sandbox/machine-grants.ts";
import { NEVER_THROUGH } from "./fence.ts";
import type { MachineDoor } from "./fence-doors.ts";
import { KEPT_OUT, meets } from "./fence-grants.ts";
import { FENCE_RUNTIME_FOLDER, LET_THROUGH } from "./fence-let-through.ts";
import { plainRuntimeDir } from "./fence-runtime-dir.ts";

/** Where a machine's owner writes the doors its fence lays. */
export const MACHINE_DOORS = "/etc/pi-sandbox/fence-doors.json";

/** What reads a machine's doors for a session's place, unless `machineDoors`. */
export type DoorsReader = (place: GrantPlace) => readonly MachineDoor[];

/** A door's name: one path part, begun by a letter or a digit. */
const NAME = /^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$/u;

/** The folder every door's folder lies under, which only root writes. */
const RUN = "/run";

/** The folder every account's runtime folder lies in. */
const RUNTIME_FOLDERS = "/run/user";

/** The mode bits that let a group or anyone else write. */
const WRITABLE_BY_OTHERS = 0o022;

/** The names in the runtime folder no door may be, hold or lie in. */
const NAMES_TAKEN: readonly string[] = [
	...LET_THROUGH,
	...KEPT_OUT,
	FENCE_RUNTIME_FOLDER,
];

/**
 * The doors the machine lays for the session at `place`, read from
 * `path`: none unless only root could have written it and every entry
 * is one the fence can take.
 */
export function machineDoors(
	place: GrantPlace,
	path: string = MACHINE_DOORS,
	disk: GrantDisk = GRANT_DISK,
): readonly MachineDoor[] {
	const taken = rootOnlyJson(path, disk);
	// A machine with no doors file is most machines, and says nothing.
	if (taken === undefined) return [];
	const refused = (why: string): readonly MachineDoor[] => {
		disk.say(`the agent fence lays no door from ${path}: ${why}`);
		return [];
	};
	if ("refused" in taken) return refused(taken.refused);
	const named = doorsNamed(taken.given);
	if (named === undefined)
		return refused('it isn\'t {"doors": {NAME: FOLDER}}');
	const doors: MachineDoor[] = [];
	for (const [name, folder] of named) {
		const why = nameRefusal(name) ?? folderRefusal(folder, place, disk);
		if (why === ABSENT) continue;
		if (why) return refused(`${JSON.stringify(name)} ${why}`);
		doors.push({ name, folder: folder as string });
	}
	return doors;
}

/** The entries of a file's `doors`, or none where it is of another shape. */
function doorsNamed(given: unknown): [string, unknown][] | undefined {
	const object = (value: unknown): value is Record<string, unknown> =>
		typeof value === "object" && value !== null && !Array.isArray(value);
	if (!object(given)) return undefined;
	if (Object.keys(given).some((key) => key !== "doors")) return undefined;
	return object(given.doors) ? Object.entries(given.doors) : undefined;
}

/** Why no door is laid at `name`, or none where one may be. */
function nameRefusal(name: string): string | undefined {
	if (!NAME.test(name)) {
		return "isn't a name of one path part, begun by a letter or a digit";
	}
	const met = NAMES_TAKEN.find((own) => meets(name, own));
	return met === undefined
		? undefined
		: `is, holds or lies in ${met}, which the fence lays or keeps out itself`;
}

/** What says a door's folder isn't there, so the door is skipped unsaid. */
const ABSENT = "absent";

/**
 * Why `folder` is no door's folder for the session at `place`, `ABSENT`
 * where it or a folder above it isn't there, or none where it is one.
 */
function folderRefusal(
	folder: unknown,
	place: GrantPlace,
	disk: GrantDisk,
): string | undefined {
	const said = `names ${JSON.stringify(folder)}, which`;
	if (typeof folder !== "string") return `${said} is no path`;
	if (
		!isAbsolute(folder) ||
		normalize(folder) !== folder ||
		folder.endsWith("/")
	) {
		return `${said} isn't absolute and in its plainest form`;
	}
	// landrun splits a rule's value at each comma.
	if (folder.includes(",")) return `${said} holds a comma`;
	if (!folder.startsWith(`${RUN}/`)) return `${said} isn't under ${RUN}`;
	const runtime = plainRuntimeDir(place.runtimeDir);
	if (
		meets(folder, RUNTIME_FOLDERS) ||
		(runtime !== undefined && meets(folder, runtime))
	) {
		return `${said} is, holds or lies in a runtime folder`;
	}
	if (meets(folder, place.home)) return `${said} is, holds or lies in a home`;
	const kept = NEVER_THROUGH.find(
		(name) => name.startsWith("/") && meets(folder, name),
	);
	if (kept !== undefined) {
		return `${said} is, holds or lies in ${kept}, which the fence keeps out`;
	}
	return standingRefusal(folder, disk);
}

/**
 * Why `folder`, or a folder above it below `/run`, isn't one root alone
 * laid, the highest first; `ABSENT` where one isn't there.
 */
function standingRefusal(folder: string, disk: GrantDisk): string | undefined {
	const above = dirname(folder);
	const earlier = above === RUN ? undefined : standingRefusal(above, disk);
	if (earlier !== undefined) return earlier;
	const found = disk.lstat(folder);
	if (found === undefined) return ABSENT;
	const said = `names ${JSON.stringify(folder)}, which`;
	if (found.kind !== "folder") return `${said} is no folder`;
	if (found.uid !== disk.rootSeenAs()) return `${said} isn't root's`;
	if ((found.mode & WRITABLE_BY_OTHERS) !== 0) {
		return `${said} is writable by more than root`;
	}
	return undefined;
}
