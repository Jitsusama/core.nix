/**
 * Moving what a tree set aside held that was no checkout's out of it,
 * before the rest goes.
 *
 * Each file goes, under its own path, to a folder of the tree's name
 * in the folder beside the trees set aside (`stranded-kept/`), with a
 * copy of the `.git-was` that names the repository the tree was cut
 * from. That folder is on the trees' own volume, so a move is a rename:
 * it takes no room, a tree that is mostly a build's output costs the
 * disk nothing more as it goes, and a file is at every moment in one
 * place or the other. On a room the state folder is the lane's home,
 * which may be memory and goes with the lane, so nothing is moved
 * there.
 *
 * Whatever ran in a tree named everything in it, and may have put a
 * link where a folder stood, so no folder is taken on trust: every one
 * on the way to a file, and to where it goes, is looked at and must be
 * a folder of its own, made one name at a time where it is missing. A
 * link moved out earlier, as a link, is so never walked through by a
 * later move. A swap between the look and the move is a race this
 * narrows and doesn't close. By default the fence binds back, to
 * write in, only the trees a session holds, so no fenced command
 * writes beside the trees set aside to run it; a work root the fence
 * is told to leave writable whole was not settled here.
 */

import {
	lstatSync,
	mkdirSync,
	renameSync,
	unlinkSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { pathInTree, readPlain } from "../plain-file.ts";
import { oneLine, plainWords } from "../stranded.ts";
import { GIT_WAS } from "./checkout-read.ts";
import { bytesOf } from "./folders.ts";

/**
 * How a move out of one tree ended: what went, the room it took on
 * the disk, and what stopped it.
 */
export type MovedOut =
	| { moved: string[]; bytes: number }
	| { moved: string[]; bytes: number; stuck: string; why: string };

/** How many files are moved before the thread is given up once. */
const MOVES_A_TURN = 256;

/** Whether a folder of its own, no link to one, stands at `path`. */
export function isOwnFolder(path: string): boolean {
	try {
		return lstatSync(path).isDirectory();
	} catch {
		// Nothing there.
		return false;
	}
}

/** What a thrown thing says, as one plain line. */
export function messageOf(error: unknown): string {
	return plainWords(error instanceof Error ? error.message : String(error));
}

/** The code a failed call on the file system gave, or nothing. */
export function codeOf(error: unknown): unknown {
	return error instanceof Error && "code" in error ? error.code : undefined;
}

/**
 * The folder at `path` as one of its own, made where nothing stands
 * there. Throws where anything else does: a link is never followed.
 */
export function ownFolderAt(path: string): void {
	try {
		mkdirSync(path);
	} catch (error) {
		if (codeOf(error) !== "EEXIST") throw error;
	}
	if (!isOwnFolder(path)) throw new Error(`${path} is no folder of its own`);
}

/**
 * Where the file `path` of a tree goes under `out`, every folder on
 * the way a folder of its own, made where it is missing.
 */
function placeIn(out: string, path: string): string {
	const names = path.split("/");
	if (names.some((name) => name === "" || name === "." || name === "..")) {
		throw new Error("its path is no path in a tree");
	}
	let at = out;
	for (const name of names.slice(0, -1)) {
		at = join(at, name);
		ownFolderAt(at);
	}
	return join(out, path);
}

/**
 * Move each of `paths` out of `tree` to the same path under `out`, a
 * folder of the tree's own name in the kept-out folder, a copy of the
 * tree's `.git-was` made there first. It stops at the first that won't
 * go and says which and why; nothing that stood under `out` before is
 * replaced. The thread is given up every few hundred files: a tree
 * whose checkout was slow moves out most of what it holds, and a
 * host's own sweep runs on the thread its sessions share. `until` is
 * asked each time it is, and what it answers stops the move there.
 */
export async function moveOut(
	tree: string,
	paths: readonly string[],
	out: string,
	until?: () => string | undefined,
): Promise<MovedOut> {
	const moved: string[] = [];
	let bytes = 0;
	let at = GIT_WAS;
	try {
		// The folder beside the trees set aside, then the kept-out folder
		// in it, then the tree's own: each looked at before the next is made.
		if (!isOwnFolder(dirname(dirname(out)))) {
			throw new Error(`${dirname(dirname(out))} is no folder of its own`);
		}
		ownFolderAt(dirname(out));
		ownFolderAt(out);
		const was = readPlain(join(tree, GIT_WAS));
		if (was === undefined) throw new Error("it is no plain file by now");
		const copy = join(out, GIT_WAS);
		// One left short, as by a disk that filled under the run that
		// began this move, is written again; a whole one is made once.
		if (readPlain(copy) !== was) {
			if (lstatSync(copy, { throwIfNoEntry: false }) !== undefined) {
				unlinkSync(copy);
			}
			writeFileSync(copy, was, { flag: "wx" });
		}
		for (const path of paths) {
			at = path;
			const from = pathInTree(tree, path);
			if (from === undefined) {
				throw new Error("a link stands on the way to it");
			}
			const to = placeIn(out, path);
			if (lstatSync(to, { throwIfNoEntry: false }) !== undefined) {
				throw new Error(`something already stands at ${to}`);
			}
			const room = bytesOf(lstatSync(from));
			renameSync(from, to);
			moved.push(path);
			bytes += room;
			if (moved.length % MOVES_A_TURN === 0 && moved.length < paths.length) {
				await new Promise((next) => setImmediate(next));
				const stopped = until?.();
				if (stopped !== undefined) {
					at = paths[moved.length] ?? path;
					throw new Error(`the run stopped for ${stopped}`);
				}
			}
		}
	} catch (error) {
		return { moved, bytes, stuck: oneLine(at), why: messageOf(error) };
	}
	return { moved, bytes };
}
