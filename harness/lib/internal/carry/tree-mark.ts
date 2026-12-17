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
 * tree of this one (arrival-place.ts), so no tree is laid under a
 * mark that would let another hypha's settle take it.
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
	readFileSync,
	writeSync,
} from "node:fs";
import { basename, dirname, join } from "node:path";
import { isQuest } from "../quest/workspace/above.ts";
import type { HeldFolder } from "./held-folder.ts";
import { messageOf } from "./message.ts";

/** The file a hypha's cut leaves in its tree's folder, naming the hypha. */
export const MARK = ".quest";

/** The longest a mark is read: a hypha's id is far shorter. */
const MARK_BYTES = 200;

/** Why a mark that is no file says nothing, as a place's refusal says it. */
const NO_FILE = `in a folder whose ${MARK} is no file of its own, which says nothing of whose the folder is`;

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
	/** Something of the name stands that is no file of its own, or can't be read. */
	| { readonly kind: "unread" }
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
		const found = fstatSync(file);
		if (!found.isFile()) return { kind: "unread" };
		if (found.size > MARK_BYTES) return { kind: "says", said: "" };
		return { kind: "says", said: readFileSync(file, "utf8").trim() };
	} catch (error) {
		return (error as NodeJS.ErrnoException).code === "ENOENT"
			? { kind: "none" }
			: { kind: "unread" };
	} finally {
		if (file !== undefined) closeSync(file);
	}
}

/** Why what a mark `read` as isn't `hypha`'s; nothing where it is, or none stands. */
function notOf(read: Read, hypha: string | undefined): string | undefined {
	if (read.kind === "none") return undefined;
	if (read.kind === "unread") return NO_FILE;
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
 * Marks the folder held as `into` with `hypha`, where no mark stands
 * there; one of the same hypha stays as it stood. Answers what the
 * tree's line says where the folder is left unmarked.
 */
export function markFolder(
	into: Pick<HeldFolder, "at">,
	hypha: string,
): string | undefined {
	const unmarked = (why: string) =>
		`Its folder couldn't be marked as ${hypha}'s${why} ${STAYS}`;
	let file: number | undefined;
	try {
		// Made only where nothing of the name stands, so never through a
		// link and never over another's.
		file = openSync(
			join(into.at, MARK),
			constants.O_WRONLY |
				constants.O_CREAT |
				constants.O_EXCL |
				constants.O_NOFOLLOW,
			0o644,
		);
		writeSync(file, `${hypha.toLowerCase()}\n`);
		return undefined;
	} catch (error) {
		if ((error as NodeJS.ErrnoException).code !== "EEXIST") {
			return unmarked(`: ${messageOf(error)}.`);
		}
		const stands = notOf(markIn(into.at), hypha);
		return stands === undefined
			? undefined
			: unmarked(`, since it lies ${stands}, by now.`);
	} finally {
		if (file !== undefined) closeSync(file);
	}
}
