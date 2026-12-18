/**
 * The records a pass is about to move, kept whole first in a folder
 * its caller names and read back against the store.
 *
 * A move rewrites a record's files and renames its folder, and nothing
 * of the pass undoes one. So each record's folder is copied as it
 * stands, under its old id, and every file of the copy is then read
 * against the record's: a record whose copy differs is said, and the
 * caller moves nothing. Putting a record back is its copy moved to
 * where the record was.
 */

import {
	cpSync,
	existsSync,
	lstatSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	readlinkSync,
} from "node:fs";
import { join } from "node:path";
import type { Move } from "./plan.ts";

/** Where the records were kept and how much, or the first that differs. */
export type Kept =
	| { at: string; records: number; files: number }
	| { differs: string };

/** Every entry under `dir` that is no folder, by its path from `dir`. */
function under(dir: string, from = ""): string[] {
	const found: string[] = [];
	for (const entry of readdirSync(join(dir, from), { withFileTypes: true })) {
		const path = join(from, entry.name);
		if (entry.isDirectory()) found.push(...under(dir, path));
		else found.push(path);
	}
	return found.sort();
}

/** Whether the entries at `one` and `other` hold the same. */
function same(one: string, other: string): boolean {
	const link = lstatSync(one).isSymbolicLink();
	if (link !== lstatSync(other).isSymbolicLink()) return false;
	if (link) return readlinkSync(one) === readlinkSync(other);
	return readFileSync(one).equals(readFileSync(other));
}

/** Copy the folder `from` as `to`, its links kept as links. */
function copyWhole(from: string, to: string): void {
	cpSync(from, to, {
		recursive: true,
		verbatimSymlinks: true,
		preserveTimestamps: true,
	});
}

/**
 * Copy the folder of each record in `moves` into `into`, under the id
 * the record has now, and read each copy back. A folder already there
 * under a record's id is another pass's copy, and is never written
 * over: the call throws, and with it the pass ends. `copy` is how one
 * folder is copied, for a test to copy one wrongly.
 */
export function keepWhole(
	moves: readonly Move[],
	into: string,
	copy: (from: string, to: string) => void = copyWhole,
): Kept {
	mkdirSync(into, { recursive: true });
	let files = 0;
	for (const move of moves) {
		const kept = join(into, move.from);
		if (existsSync(kept)) throw new Error(`${kept} is there already`);
		copy(move.dir, kept);
		const there = under(move.dir);
		if (there.join("\n") !== under(kept).join("\n"))
			return { differs: move.from };
		for (const path of there)
			if (!same(join(move.dir, path), join(kept, path)))
				return { differs: join(move.from, path) };
		files += there.length;
	}
	return { at: into, records: moves.length, files };
}
