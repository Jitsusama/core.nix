/**
 * The mark a hypha's tree on a room bears in its folder, as an
 * arrival reads and leaves one.
 *
 * A room's tree lies as the `src` of a folder in the trees its
 * sessions share, and the room's own cut leaves a file in that
 * folder naming the hypha it cut the tree for. A settle lets such a
 * tree go, once its session is carried on, only where that mark names
 * the session's hypha (KP0L6A, 17 December): without one a checkout
 * of its own reads as one a person made, and stays. An arrival made
 * such trees and marked none, so every tree a carry brought to a room
 * stayed there for good. So an arrival that makes a folder's `src`
 * leaves the mark a cut would: the id of the hypha its carry is of,
 * in small letters, on a line.
 *
 * Which hypha that is comes from where the handover lies, in that
 * hypha's scratch, and not from the done file, which a fenced command
 * can write: it is the same folder a settle reads the hypha from, so
 * the two agree or no tree goes.
 *
 * A mark is never written over, and never through a link: it is made
 * only where no file of the name stands, in the folder the tree was
 * renamed into, held open (held-folder.ts). One that stands is read
 * as a file of its own, to a bound, and what it says is said to
 * nobody unless it is a hypha's id, since a fenced command on a room
 * can write there too. A folder marked as another hypha's takes no
 * tree of this one (arrival-place.ts). One whose mark came between
 * that look and the marking stays under it and is said: a settle lets
 * a tree go only for the hypha both its mark and its session's done
 * file name, so such a tree stays on the room.
 *
 * A mark that stands empty is none: a write cut short, by a full disk
 * or a killed arrival, leaves one, and read as a mark it would refuse
 * the hypha's own return for good. It refuses nothing and is filled
 * by the next arrival that marks the folder.
 *
 * Nothing here refuses a tree that is already in its place: one whose
 * folder couldn't be marked arrives, and its line says what that
 * costs.
 */

import {
	closeSync,
	constants,
	fstatSync,
	openSync,
	readSync,
	writeSync,
} from "node:fs";
import { basename, dirname, join } from "node:path";
import { isQuest } from "../quest/workspace/above.ts";
import { type HeldFolder, saidOfHeld } from "./held-folder.ts";

/** The file a hypha's cut leaves in its tree's folder, naming the hypha. */
export const MARK = ".quest";

/** The longest a mark is read: a hypha's id is far shorter. */
const MARK_BYTES = 200;

/** How a refusal ends where a mark says nothing of whose its folder is. */
const SAYS_NOTHING = "which says nothing of whose the folder is";

/** Why a mark that is no file says nothing, as a place's refusal says it. */
const NO_FILE = `in a folder whose ${MARK} is no file of its own, ${SAYS_NOTHING}`;

/** What the system names a failure by: its own word, never a file's. */
const CODE = /^E[A-Z0-9]+$/;

/** How a tree's line ends where its folder isn't marked. */
const STAYS =
	"Unmarked so, the tree stays on this machine when its session is carried on, until a sweep or a hand takes it.";

/**
 * The hypha the carry at `from` is of: the one its handover folder
 * lies in the scratch of, or nothing where that folder is no hypha's.
 */
export function markedFor(from: string): string | undefined {
	const hypha = basename(dirname(dirname(from)));
	return isQuest(hypha) ? hypha : undefined;
}

/** What a folder's mark is read as. */
type Read =
	/** None stands there. */
	| { readonly kind: "none" }
	/** A file of the name stands empty, as a write cut short leaves one. */
	| { readonly kind: "empty" }
	/**
	 * Something of the name stands that is no file of its own, or, where
	 * `code` says why, a file that can't be read.
	 */
	| { readonly kind: "unread"; readonly code?: string }
	/** A file of its own, and what it says. */
	| { readonly kind: "says"; readonly said: string };

/**
 * The mark in the folder `at`, opened as a file and never through a
 * link: what was opened is what is read, so nothing put in its place
 * since leads the read elsewhere or holds it.
 */
function markIn(at: string): Read {
	let file: number | undefined;
	try {
		file = openSync(
			join(at, MARK),
			constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK,
		);
		if (!fstatSync(file).isFile()) return { kind: "unread" };
		// Read to the bound and a byte past it, whatever size it has by
		// now: one that runs on names nobody.
		const held = Buffer.alloc(MARK_BYTES + 1);
		const took = readSync(file, held, 0, held.length, 0);
		if (took === 0) return { kind: "empty" };
		if (took > MARK_BYTES) return { kind: "says", said: "" };
		return { kind: "says", said: held.toString("utf8", 0, took).trim() };
	} catch (error) {
		const { code } = error as NodeJS.ErrnoException;
		if (code === "ENOENT") return { kind: "none" };
		// A link refuses the open as one: no file of its own.
		return code === undefined || code === "ELOOP" || !CODE.test(code)
			? { kind: "unread" }
			: { kind: "unread", code };
	} finally {
		if (file !== undefined) closeSync(file);
	}
}

/** Why what a mark `read` as isn't `hypha`'s; nothing where it is, or none stands. */
function notOf(read: Read, hypha: string | undefined): string | undefined {
	if (read.kind === "none" || read.kind === "empty") return undefined;
	if (read.kind === "unread") {
		return read.code === undefined
			? NO_FILE
			: `in a folder whose ${MARK} can't be read (${read.code}), ${SAYS_NOTHING}`;
	}
	const named = read.said.toUpperCase();
	// Only an id is said back: the rest of a mark is anyone's words.
	if (!isQuest(named)) return "in a folder whose mark names no hypha";
	return named === hypha?.toUpperCase()
		? undefined
		: `in a folder marked as ${read.said}'s, not the hypha this carry is of`;
}

/**
 * Why no tree of `hypha` is put in `folder` for the mark it bears, as
 * a place's refusal says it; nothing where it bears that hypha's, or
 * none. A carry of no hypha is refused every marked folder.
 */
export function markRefused(
	folder: string,
	hypha: string | undefined,
): string | undefined {
	return notOf(markIn(folder), hypha);
}

/**
 * How a tree's line says its folder was left unmarked, and what that
 * costs: `why` follows the folder, from its own mark of punctuation.
 */
export function leftUnmarked(why: string): string {
	return `Its folder couldn't be marked${why} ${STAYS}`;
}

/**
 * Marks the folder held as `into` with `hypha`, where no mark stands
 * there or one stands empty; one of the same hypha stays as it stood.
 * `dir` is where the folder lies, which a failure is said by. Answers
 * what the tree's line says where the folder is left unmarked.
 */
export function markFolder(
	into: Pick<HeldFolder, "at">,
	hypha: string,
	dir: string = into.at,
): string | undefined {
	const unmarked = (why: string) => leftUnmarked(` as ${hypha}'s${why}`);
	const failed = (error: unknown) =>
		unmarked(`: ${saidOfHeld(into, dir, error)}.`);
	const at = join(into.at, MARK);
	const says = `${hypha.toLowerCase()}\n`;
	let file: number | undefined;
	try {
		// Made only where nothing of the name stands, so never through a
		// link and never over another's.
		file = openSync(
			at,
			constants.O_WRONLY |
				constants.O_CREAT |
				constants.O_EXCL |
				constants.O_NOFOLLOW,
			0o644,
		);
		writeSync(file, says);
		return undefined;
	} catch (error) {
		if ((error as NodeJS.ErrnoException).code !== "EEXIST")
			return failed(error);
	} finally {
		if (file !== undefined) closeSync(file);
	}
	const stands = markIn(into.at);
	if (stands.kind !== "empty") {
		const why = notOf(stands, hypha);
		return why === undefined
			? undefined
			: unmarked(`, since it lies ${why}, by now.`);
	}
	// An empty one is nobody's mark: filled, only while what is opened is
	// still a file of its own that holds nothing.
	try {
		file = openSync(
			at,
			constants.O_WRONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK,
		);
		const found = fstatSync(file);
		if (!found.isFile() || found.size > 0) {
			return unmarked(", since its mark was written as it was filled.");
		}
		writeSync(file, says);
		return undefined;
	} catch (error) {
		return failed(error);
	} finally {
		if (file !== undefined) closeSync(file);
	}
}
