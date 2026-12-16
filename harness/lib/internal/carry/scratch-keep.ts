/**
 * A session's list of what it keeps of the folders a carry leaves as
 * made again: the file `KEEP` right in its hypha's scratch.
 *
 * A carry leaves the hypha's temporary folder, build output and a
 * folder a cache's tag marks (scratch-goes.ts), and the machine they
 * lie on is then turned down. Some of what such a folder holds is
 * made only at a cost: a release binary a measurement ran against, a
 * run's output a command wrote under `tmp`. So a session names those
 * paths in `KEEP`, one to a line, each from the scratch's top, and a
 * path it names goes: a folder with all it holds, or one file.
 *
 * The list takes a path out of «made again» and out of nothing else.
 * A hidden name, a name for a secret, a link, a checkout and the
 * harness's own names stay whatever it says, on the way to a path as
 * at it, and each such path is named as staying and needed.
 *
 * It is a stranger's list on both machines: a fenced command can
 * write one, and the machine a scratch lands on reads it from the
 * archive, which is the leaving session's word. So it is read only
 * as a plain file right in the scratch, through no link, once before
 * the walk; it is held to {@link BYTES_MOST} and {@link LINES_MOST},
 * past either of which nothing is kept; and a line that is no path
 * under the scratch is passed over. Where it lands the list counts
 * only as the archive's first entry, which is where a carry packs
 * it, so the paths it names are judged by it before any is laid.
 */

import type { Dirent } from "node:fs";
import { lstat } from "node:fs/promises";
import { join } from "node:path";
import { type Stayed, WHY, whyNotLaid } from "./scratch-goes.ts";
import { openingOf } from "./scratch-tagged.ts";

/** The list's name, right in a scratch. */
export const KEEP_NAME = "KEEP";

/** The most bytes a list is read to; a longer one keeps nothing. */
const BYTES_MOST = 64 * 1024;

/** The most lines a list holds; a longer one keeps nothing. */
const LINES_MOST = 256;

/** The paths a session keeps, each from the scratch's top. */
export interface Keep {
	/** Whether `path` is one it names, or lies under one. */
	holds(path: string): boolean;
	/**
	 * The paths it names under the folder `path`, the scratch itself
	 * for none: each once, and none that lies under another.
	 */
	under(path: string): readonly string[];
}

/** A list that keeps nothing. */
export const KEEPS_NONE: Keep = { holds: () => false, under: () => [] };

/**
 * `line` as a path from the scratch's top, or nothing where it is
 * none: one from the root, one that climbs, one with an empty name
 * in it. A folder may be named with a slash last.
 */
function pathIn(line: string): string | undefined {
	const path = line.trim().replace(/\/$/, "");
	const parts = path.split("/");
	const named = (part: string) => part !== "" && part !== "." && part !== "..";
	return parts.every(named) && !path.includes("\0") ? path : undefined;
}

/** Each path of `path` from its top down to itself. */
function downTo(path: string): string[] {
	const parts = path.split("/");
	return parts.map((_, at) => parts.slice(0, at + 1).join("/"));
}

/**
 * The list `held` holds, read as a stranger's: nothing kept where it
 * is longer than a list is read, and each line that is no path under
 * the scratch passed over.
 */
export function keepOf(held: Buffer): Keep {
	if (held.length > BYTES_MOST) return KEEPS_NONE;
	const lines = held.toString("utf8").split("\n");
	if (lines.at(-1) === "") lines.pop();
	if (lines.length > LINES_MOST) return KEEPS_NONE;
	const all = new Set(lines.map(pathIn).filter((path) => path !== undefined));
	const holds = (path: string) => downTo(path).some((upTo) => all.has(upTo));
	const above = (path: string) => downTo(path).slice(0, -1);
	const named = [...all].filter((path) => !above(path).some(holds)).sort();
	return {
		holds,
		under: (path) =>
			path === "" ? named : named.filter((one) => one.startsWith(`${path}/`)),
	};
}

/** What a walk asks of an entry: its name, and what it is on the disk. */
export type Entry = Pick<
	Dirent,
	"name" | "isDirectory" | "isFile" | "isSymbolicLink"
>;

/** What stands at `at`, looked at through no link, or nothing. */
const stoodAt = (at: string) => lstat(at).catch(() => undefined);

/**
 * What stands at `line`, a path a list names under the folder
 * `under` of `scratch`, which a carry leaves as made again: the
 * entry, for the walk to take up; or that it stays, and is needed,
 * where a name on the way to it or its own stays whatever a list
 * says, or a link or a checkout stands on the way; or nothing where
 * it isn't there.
 */
export async function keptAt(
	scratch: string,
	under: string,
	line: string,
): Promise<Entry | Stayed | undefined> {
	const why = whyNotLaid(line, true);
	if (why !== undefined) return { path: line, why, needed: true };
	const parts = line.split("/");
	const from = under === "" ? 0 : under.split("/").length;
	for (let at = from; at < parts.length - 1; at += 1) {
		const path = parts.slice(0, at + 1).join("/");
		const folder = join(scratch, ...parts.slice(0, at + 1));
		const stood = await stoodAt(folder);
		if (stood?.isSymbolicLink()) return { path, why: WHY.link, needed: true };
		if (!stood?.isDirectory()) return undefined;
		if ((await stoodAt(join(folder, ".git"))) !== undefined) {
			return { path: `${path}/`, why: WHY.checkout, needed: true };
		}
	}
	const stood = await stoodAt(join(scratch, ...parts));
	if (stood === undefined) return undefined;
	return {
		name: parts.at(-1) ?? line,
		isDirectory: () => stood.isDirectory(),
		isFile: () => stood.isFile(),
		isSymbolicLink: () => stood.isSymbolicLink(),
	};
}

/**
 * The list the scratch at `scratch` holds: nothing kept where its
 * `KEEP` is no plain file, isn't there or can't be read.
 */
export async function keepIn(scratch: string): Promise<Keep> {
	const held = await openingOf(join(scratch, KEEP_NAME), BYTES_MOST + 1);
	return held === undefined ? KEEPS_NONE : keepOf(held);
}
