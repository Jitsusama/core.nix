/**
 * Counts the folder a session's passes ahead were laid in, and
 * moves what it holds into the scratch, for the arrival that places
 * it (scratch-ahead-placed.ts).
 *
 * Each entry is moved by a rename, a folder at a time where none
 * stands at its name, so placing costs by the entries it meets and
 * not by the bytes. Both ends lie in a scratch a fenced command of
 * the hypha can write, so each folder moved from and into is held
 * open, through no link, and every look and rename goes by the
 * folder as it is held (scratch-ahead-folders.ts): a folder swapped
 * for a link since stops the move, and nothing is put where the
 * link leads.
 *
 * What isn't moved stays in the folder it came in, as the only
 * copy here of what the session left: a file that stands newer in
 * the scratch, or one whose name a link or a folder holds there. A
 * file the scratch already holds byte for byte is taken out of the
 * folder, and said as nothing. A move stopped part-way, by a fault
 * or a kill, is one a second asking goes on with: what was moved is
 * in the scratch, the rest still in the folder.
 */

import {
	closeSync,
	lstatSync,
	openSync,
	readdirSync,
	readSync,
	renameSync,
	rmdirSync,
	type Stats,
	unlinkSync,
} from "node:fs";
import { join } from "node:path";
import {
	byHeld,
	FOLDER_MOVED,
	type HeldFolder,
	heldIn,
	nameIn,
	pathOf,
	stillAt,
} from "./scratch-ahead-folders.ts";
import { type Whole, wholeOf } from "./scratch-counted.ts";
import { type Stayed, WHY } from "./scratch-goes.ts";
import { READ_AS_FILE } from "./scratch-laid.ts";

/** How many bytes of two files are held against each other at once. */
const HELD_AT_ONCE = 1024 * 1024;

/** What of a folder stayed in it as the rest was moved. */
export interface Put {
	/** The files that stayed, and their bytes. */
	files: number;
	bytes: number;
	readonly stayed: Stayed[];
}

/** What the folder at `folder` holds in all: each plain file and its bytes. */
export function countedIn(folder: string): Whole & { readonly others: number } {
	const files: [string, number][] = [];
	let others = 0;
	const walk = (at: string, path: string) => {
		for (const entry of readdirSync(at, { withFileTypes: true })) {
			const said = path === "" ? entry.name : `${path}/${entry.name}`;
			const lies = join(at, entry.name);
			if (entry.isDirectory()) walk(lies, said);
			else if (entry.isFile()) files.push([said, lstatSync(lies).size]);
			else others += 1;
		}
	};
	walk(folder, "");
	return { ...wholeOf(files), others };
}

/** Whether the plain files at `one` and `other` hold the same bytes. */
function sameBytes(one: string, other: string): boolean {
	const a = openSync(one, READ_AS_FILE);
	try {
		const b = openSync(other, READ_AS_FILE);
		try {
			const here = Buffer.alloc(HELD_AT_ONCE);
			const there = Buffer.alloc(HELD_AT_ONCE);
			for (let at = 0; ; ) {
				const got = readSync(a, here, 0, here.length, at);
				const also = readSync(b, there, 0, there.length, at);
				if (got !== also) return false;
				if (got === 0) return true;
				if (!here.subarray(0, got).equals(there.subarray(0, got))) {
					return false;
				}
				at += got;
			}
		} finally {
			closeSync(b);
		}
	} finally {
		closeSync(a);
	}
}

/**
 * Why the file that came at `came` isn't put over what `stood` is
 * at `over`; nothing where it is; and none said where what stands
 * already holds its bytes.
 */
function whyKept(came: string, over: string, stood: Stats): string | undefined {
	if (stood.isSymbolicLink()) return "a link stands at its name here";
	if (stood.isDirectory()) return "a folder stands at its name here";
	if (!stood.isFile()) return `what stands at its name here is ${WHY.other}`;
	const comes = lstatSync(came);
	if (stood.mtimeMs <= comes.mtimeMs) return undefined;
	return stood.size === comes.size && sameBytes(came, over) ? "" : WHY.newer;
}

/**
 * Moves the entry `name` of the folder `from` into the folder `to`,
 * by the folders as they are held; where they have no path of their
 * own, only while each still stands where it was opened.
 */
function moved(from: HeldFolder, to: HeldFolder, name: string): void {
	if (!(byHeld() || (stillAt(from) && stillAt(to)))) {
		throw new Error(FOLDER_MOVED);
	}
	renameSync(nameIn(from, name), nameIn(to, name));
}

/**
 * Moves what the folder `name` of `from` holds into the folder of
 * that name in `to`, each held open through no link, and takes the
 * one it came in away where nothing stayed in it.
 */
function putWithin(
	[from, to]: readonly [HeldFolder, HeldFolder],
	name: string,
	said: string,
	placed: Put,
): void {
	const came = heldIn(name, from);
	try {
		const over = heldIn(name, to);
		try {
			put(came, over, said, placed);
		} finally {
			closeSync(over.fd);
		}
	} finally {
		closeSync(came.fd);
	}
	try {
		rmdirSync(nameIn(from, name));
	} catch {
		// It holds what stayed, which is said: it stays with them.
	}
}

/**
 * Moves each entry of the folder `from` into the folder `to`, whose
 * path in the scratch is `path`: by a rename where nothing stands
 * at its name, into the folder that stands there where both are
 * one, and over a plain file that isn't newer. What isn't moved
 * stays in `from` and is counted and named in `placed`.
 */
export function put(
	from: HeldFolder,
	to: HeldFolder,
	path: string,
	placed: Put,
): void {
	for (const entry of readdirSync(pathOf(from), { withFileTypes: true })) {
		const came = nameIn(from, entry.name);
		const over = nameIn(to, entry.name);
		const said = path === "" ? entry.name : `${path}/${entry.name}`;
		const stood = lstatSync(over, { throwIfNoEntry: false });
		if (stood === undefined) {
			moved(from, to, entry.name);
		} else if (entry.isDirectory() && stood.isDirectory()) {
			putWithin([from, to], entry.name, said, placed);
		} else if (entry.isDirectory()) {
			const held = countedIn(came);
			placed.files += held.files;
			placed.bytes += held.bytes;
			const why = "what stands at its name here is no folder";
			placed.stayed.push({ path: `${said}/`, why });
		} else {
			const why = whyKept(came, over, stood);
			if (why === undefined) {
				moved(from, to, entry.name);
			} else if (why === "") {
				unlinkSync(came);
			} else {
				placed.files += 1;
				placed.bytes += lstatSync(came).size;
				placed.stayed.push({ path: said, why });
			}
		}
	}
}
