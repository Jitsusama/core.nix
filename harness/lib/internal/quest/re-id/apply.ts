/**
 * One hypha's record moved to its new id on this machine's disk.
 *
 * Under the record's lock every file of it that reads as text has its
 * mentions of the ids moving in this pass said as their new ids, its
 * own among them: the README's `id:`, each document's `quest:`, and
 * whatever its bodies, its Journey and its attachments say. Then the
 * folder takes the new id as its name. The folder is renamed after
 * the lock is let go, since a lock kept inside the folder is released
 * by its path. A pass stopped between the two leaves a README that
 * names the new id in a folder named for the old, which discovery
 * still lists and the next pass finishes ({@link planReId}).
 *
 * What is asked of the caller, right before anything is written, is
 * whether the record must after all be left: the node's share of a
 * record can be made again by hand at any moment, and a rename under
 * a live share deletes the record on every machine sharing it.
 */

import {
	existsSync,
	lstatSync,
	readdirSync,
	readFileSync,
	renameSync,
} from "node:fs";
import { basename, dirname, join } from "node:path";
import { atomicWriteFile, withQuestLock } from "../io.ts";
import { withMentionsMoved } from "./mentions.ts";
import type { Move } from "./plan.ts";

/**
 * The most of one file read for mentions. A larger file is a capture
 * or a dump, not a record's own words, and is left as written.
 */
const MOST_READ_BYTES = 4 * 1024 * 1024;

/** What became of one move. */
export type Applied =
	| { moved: Move; files: number; mentions: number }
	| { left: Move; why: string };

/**
 * Every plain file under `dir`, links and names opening with a dot
 * passed over: the workflow's own `.writing` folders and lock files
 * are no part of what a record says.
 */
function filesUnder(dir: string): string[] {
	const found: string[] = [];
	for (const entry of readdirSync(dir, { withFileTypes: true })) {
		if (entry.name.startsWith(".")) continue;
		const path = join(dir, entry.name);
		if (entry.isDirectory()) found.push(...filesUnder(path));
		else if (entry.isFile()) found.push(path);
	}
	return found;
}

/**
 * The text of the file at `path`, or nothing where it is too large to
 * read or holds bytes that are no text: written back as text, such a
 * file would not be the file it was.
 */
function textOf(path: string): string | undefined {
	if (lstatSync(path).size > MOST_READ_BYTES) return undefined;
	const bytes = readFileSync(path);
	const text = bytes.toString("utf8");
	return Buffer.from(text, "utf8").equals(bytes) ? text : undefined;
}

/**
 * Move one record. `moving` is every id moving in this pass, so a
 * mention of another record that moves is carried too. `held` is
 * asked once the lock is held and says why the record must be left
 * after all, or nothing.
 */
export function applyMove(
	move: Move,
	moving: ReadonlySet<string>,
	held: () => string | undefined,
): Applied {
	const to = join(dirname(move.dir), move.to);
	const named = basename(move.dir) === move.to;
	if (!named && existsSync(to))
		return { left: move, why: `${to} is there already` };
	let files = 0;
	let mentions = 0;
	const why = withQuestLock(move.dir, () => {
		const reason = held();
		if (reason !== undefined) return reason;
		for (const path of filesUnder(move.dir)) {
			const text = textOf(path);
			if (text === undefined) continue;
			const moved = withMentionsMoved(text, moving);
			if (moved.mentions === 0) continue;
			atomicWriteFile(path, moved.text);
			files += 1;
			mentions += moved.mentions;
		}
		return undefined;
	});
	if (why !== undefined) return { left: move, why };
	if (!named) renameSync(move.dir, to);
	return { moved: move, files, mentions };
}
