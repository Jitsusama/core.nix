/**
 * The one file a folder holds that a sweep made again where it took a
 * tree a parked session stood in (tree-taken.ts): reading it, striking
 * a session that has been told its words, and clearing what the sweep
 * left so a tree can be cut there again.
 *
 * Apart from the sweep's tending of such folders, since a session's
 * start and a cut read the file and neither knows a sweep: both judge
 * what stands in a tree's place by the file's name alone, the one row
 * of `WORK_NAMES` written inside a tree's place.
 */

import {
	type Dirent,
	existsSync,
	lstatSync,
	readdirSync,
	rmdirSync,
	unlinkSync,
} from "node:fs";
import { join } from "node:path";
import { readPlain, writePlain } from "./plain-file.ts";
import { SWEEP_NUMBERS } from "./sweep-numbers.ts";
import type { WORK_NAMES } from "./work-names.ts";

/** The one file a folder made again holds, a name of `WORK_NAMES`. */
export const TREE_TAKEN = ".pi-tree-taken" satisfies keyof typeof WORK_NAMES;

/** The most of that file that is read: its words run to a few lines. */
const NOTE_LIMIT = 64 * 1024;

/** The most entries a cut looks at before it takes a folder as not the sweep's. */
const CLEARED_MOST = 256;

/** What the file in a folder made again holds. */
export interface TakenNote {
	/** When the folder was made again, as an ISO time. */
	at: string;
	/** The tree that stood there. */
	tree: string;
	/** The sessions parked there that have yet to be told. */
	sessions: string[];
	/** What each is told, a line an entry. */
	words: string[];
}

/** Whether a folder stands at `path`, and no link to one. */
export function isPlainFolder(path: string): boolean {
	return lstatSync(path, { throwIfNoEntry: false })?.isDirectory() === true;
}

/** Run a removal, answering whether it went: what it left stays. */
export function removed(remove: () => void): boolean {
	try {
		remove();
		return true;
	} catch {
		return false;
	}
}

/**
 * The file a folder made again holds, or nothing where none reads. Its
 * words are held to the lines and the length a sweep writes, whatever
 * wrote the file.
 */
export function readTakenNote(folder: string): TakenNote | undefined {
	try {
		const note: unknown = JSON.parse(
			readPlain(join(folder, TREE_TAKEN), NOTE_LIMIT) ?? "",
		);
		if (typeof note !== "object" || note === null) return undefined;
		const { at, tree, sessions, words } = note as Record<string, unknown>;
		const strings = (value: unknown): value is string[] =>
			Array.isArray(value) && value.every((one) => typeof one === "string");
		return typeof at === "string" &&
			typeof tree === "string" &&
			strings(sessions) &&
			strings(words)
			? {
					at,
					tree,
					sessions,
					words: words
						.slice(0, SWEEP_NUMBERS.takenLinesMost)
						.map((line) => line.slice(0, SWEEP_NUMBERS.takenLineChars - 1)),
				}
			: undefined;
	} catch {
		// No file, or one that isn't the sweep's: nothing to tell.
		return undefined;
	}
}

/** Write `note` as the file `folder` holds, answering whether it was. */
export function writeTakenNote(folder: string, note: TakenNote): boolean {
	return writePlain(
		join(folder, TREE_TAKEN),
		`${JSON.stringify(note, null, "\t")}\n`,
	);
}

/**
 * Strike `session` from the file `folder` holds, once it has been told
 * its words, and answer the file as it read: nothing where the folder
 * holds none or it was not for this session. The file goes with its
 * last name, so a folder every session has read holds nothing.
 */
export function strikeReader(
	folder: string,
	session: string,
): TakenNote | undefined {
	const note = readTakenNote(folder);
	if (note === undefined || !note.sessions.includes(session)) return undefined;
	const sessions = note.sessions.filter((one) => one !== session);
	if (sessions.length > 0) writeTakenNote(folder, { ...note, sessions });
	else removed(() => unlinkSync(join(folder, TREE_TAKEN)));
	return note;
}

/** What a sweep left at a tree's path: its files, and the folders below. */
export interface LeftAt {
	/** Each file of the sweep's own name, at the top or below it. */
	files: string[];
	/** Each folder below the top, one listed before what it holds. */
	folders: string[];
}

/**
 * What a sweep left at `path`, or nothing where it is not the sweep's
 * to clear: a folder with no `.git` that holds nothing but folders and
 * the sweep's own file. Anything else there is somebody's.
 */
export function leftAt(path: string): LeftAt | undefined {
	if (!isPlainFolder(path) || existsSync(join(path, ".git"))) {
		return undefined;
	}
	const files: string[] = [];
	const folders: string[] = [];
	const ours = (folder: string): boolean => {
		let entries: Dirent[];
		try {
			entries = readdirSync(folder, { withFileTypes: true });
		} catch {
			return false;
		}
		for (const entry of entries) {
			const at = join(folder, entry.name);
			if (files.length + folders.length >= CLEARED_MOST) return false;
			if (entry.isDirectory()) {
				folders.push(at);
				if (!ours(at)) return false;
			} else if (entry.isFile() && entry.name === TREE_TAKEN) files.push(at);
			else return false;
		}
		return true;
	};
	return ours(path) ? { files, folders } : undefined;
}

/**
 * Clear what a sweep `left` at a tree's path so a tree can be cut
 * there, and answer whether one now can. The top folder stays, as git
 * cuts into an empty one, and a session started in it keeps a folder
 * that stands; the folders below it go, so whoever cuts asks first
 * that nothing stands in one.
 */
export function clearLeft(left: LeftAt): boolean {
	const gone = left.files.map((file) => removed(() => unlinkSync(file)));
	// Each folder was listed before what it holds, so the last goes first.
	for (const folder of [...left.folders].reverse()) {
		gone.push(removed(() => rmdirSync(folder)));
	}
	return gone.every((went) => went);
}
