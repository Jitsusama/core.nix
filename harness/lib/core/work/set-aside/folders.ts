/**
 * Walking a folder to count it, never through a link and never past a
 * bound, and naming the folders in the work state folder that the
 * harness never wrote.
 *
 * Such a folder is counted and named in the sweep's line and nothing
 * of it is taken: the harness can't know what a hand laid there, and
 * the list of what it does write is `../work-names.ts`. Every count a
 * sweep's line carries stops at `countedEntries` and says the folder
 * holds more: every host's sweep counts, hourly, on a thread its
 * conversations share.
 */

import { readdirSync, type Stats } from "node:fs";
import { lstat, opendir } from "node:fs/promises";
import { join } from "node:path";
import { resolvedPath } from "../in-use.ts";
import { SWEEP_NUMBERS } from "../sweep-numbers.ts";
import { WORK_NAMES } from "../work-names.ts";

/** The folder what a tree set aside held that was no checkout's is moved out to. */
export const KEPT_OUT = "stranded-kept";

/** A megabyte, as the sweep's lines count them. */
const MIB = 1024 * 1024;

/** The size of the blocks a file's count of them is in, whatever its disk's. */
const BLOCK_BYTES = 512;

/** One entry under a folder walked: where it is, from the top, and what. */
export interface WalkedEntry {
	/** Its path from the folder walked, `/` between its names. */
	readonly path: string;
	readonly seen: Stats;
}

/**
 * Every entry under `top`, folders before what they hold, a link as
 * itself and never what it names. Throws where a folder can't be
 * listed or an entry looked at, so a walk cut short never reads as a
 * whole one.
 */
export async function* entriesUnder(top: string): AsyncGenerator<WalkedEntry> {
	const waiting = [""];
	while (waiting.length > 0) {
		const within = waiting.pop() ?? "";
		const folder = await opendir(join(top, within));
		for await (const entry of folder) {
			const path = within === "" ? entry.name : `${within}/${entry.name}`;
			const seen = await lstat(join(top, path));
			if (seen.isDirectory()) waiting.push(path);
			yield { path, seen };
		}
	}
}

/** The room an entry takes on its disk, as `du` counts it. */
export function bytesOf(seen: Stats): number {
	return seen.blocks > 0 ? seen.blocks * BLOCK_BYTES : seen.size;
}

/** Bytes as whole megabytes. */
export function megabytes(bytes: number): number {
	return Math.round(bytes / MIB);
}

/** What a walk of one folder counted. */
export interface Measured {
	/** The entries that aren't folders. */
	files: number;
	bytes: number;
	/** Whether it holds more than was counted: the walk stopped at its bound, or couldn't go on. */
	more: boolean;
}

/** Count what the folder at `path` holds, walking at most `most` entries. */
export async function measured(
	path: string,
	most: number = SWEEP_NUMBERS.countedEntries,
): Promise<Measured> {
	const counted: Measured = { files: 0, bytes: 0, more: false };
	let walked = 0;
	try {
		for await (const entry of entriesUnder(path)) {
			if (walked === most) {
				counted.more = true;
				break;
			}
			walked += 1;
			if (!entry.seen.isDirectory()) counted.files += 1;
			counted.bytes += bytesOf(entry.seen);
		}
	} catch {
		// What couldn't be read is there all the same.
		counted.more = true;
	}
	return counted;
}

/** A folder in the work state folder that the harness never wrote. */
export interface UnknownFolder {
	name: string;
	/** The files counted in it. */
	files: number;
	mb: number;
	/** Set where it holds more than was counted. */
	more?: true;
}

/** Whether the harness writes an entry named `name` in the work state folder. */
function written(name: string): boolean {
	const row: { readonly in: string } | undefined = Object.hasOwn(
		WORK_NAMES,
		name,
	)
		? WORK_NAMES[name as keyof typeof WORK_NAMES]
		: undefined;
	return row?.in === "state";
}

/**
 * The folders in `dirs`, the work state folder and the folder the
 * trees lie in, that are on no row of {@link WORK_NAMES}, counted to
 * `most` entries between them and no further: one reached with none
 * left is named and says it holds more. A link is no folder of its own,
 * and a file is nobody's tree, so neither is named; a folder given
 * twice, or by two roads, is read once.
 */
export async function unknownFolders(
	dirs: readonly string[],
	most: number = SWEEP_NUMBERS.countedEntries,
): Promise<UnknownFolder[]> {
	const found: UnknownFolder[] = [];
	const read = new Set<string>();
	let left = most;
	for (const dir of dirs) {
		const real = resolvedPath(dir);
		if (read.has(real)) continue;
		read.add(real);
		let names: string[];
		// Listed on the thread, as one short folder is: a run with nothing
		// laid there then waits on no read at all.
		try {
			names = readdirSync(dir, { withFileTypes: true })
				.filter((entry) => entry.isDirectory() && !written(entry.name))
				.map((entry) => entry.name);
		} catch {
			// No such folder yet, so nothing was laid in it.
			continue;
		}
		for (const name of names.sort()) {
			const counted = await measured(join(dir, name), left);
			left = Math.max(0, left - counted.files);
			found.push({
				name,
				files: counted.files,
				mb: megabytes(counted.bytes),
				...(counted.more ? { more: true as const } : {}),
			});
		}
	}
	return found;
}
