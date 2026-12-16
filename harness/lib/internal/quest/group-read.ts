/**
 * The group's read of what lies under a shared record's attachments.
 *
 * Where a machine shares its records by group, its node reads each as
 * that group and carries it to the machine the person reads it on. The
 * harness's own writers make a file there with the group's read. A
 * session's own shell needn't: a copy keeps its source's bits, so a
 * browser capture copied in stays owner-only, and a file moved in from
 * a temp folder keeps the group it was made in as well. Such a file
 * never crosses, and the session is told only in the node's log.
 *
 * So after a call the record watch gives the folder's group its read of
 * what lies there without it: a file is put in the folder's group and
 * read by it, a folder is put there and opened to it, and who else
 * may do what stays as it was. Only where the folder is shared by group, which is a
 * folder that hands its group to what is made in it and lets that group
 * read and search it; a folder of the person's own, on a machine that
 * shares nothing, is left exactly as it is.
 *
 * Nothing is followed: a link is left alone, with what it leads to, and
 * a mode is changed through the open file, opened refusing a link and
 * checked to be the file that was judged, so a name swapped for a link
 * between the look and the change moves nothing elsewhere. A dotted
 * name is a write in flight or a desktop's litter and is passed over.
 * What this account doesn't own it can't change, and doesn't try.
 *
 * And nothing outside the attachments is changed, by whatever road the
 * walk reached it. The harness does this outside the fence, for files a
 * fenced command laid, so a command must not be able to point it at a
 * file the fence hides and have that handed to the share's group. Two
 * roads would: a folder swapped for a link between its listing and the
 * walk into it, and a second name of the file laid under the
 * attachments. So the open file's own place is read, from the link the
 * kernel keeps for it or else by the path's real path held against the
 * open file, and it must lie under the attachments' own real path, read
 * once as the walk starts; and a file with more than one name is left
 * as it is. Each file so left is said, with why.
 *
 * A file or folder named for a secret is passed over as a dotted name
 * is: a node refuses to hand such a name to a worker, so the group's
 * read of it would carry nothing on and only open it.
 */

import {
	closeSync,
	constants,
	fchmodSync,
	fchownSync,
	fstatSync,
	lstatSync,
	openSync,
	readdirSync,
	readlinkSync,
	realpathSync,
	type Stats,
	statSync,
} from "node:fs";
import { join } from "node:path";
import { namesASecret } from "../carry/scratch-goes.ts";

/** A folder's bits where it is shared by group: setgid, read and search. */
const SHARED_BY_GROUP = 0o2050;

/** What the group needs of a file to read it. */
const GROUP_READS = 0o040;

/** What the group needs of a folder to read what it holds. */
const GROUP_OPENS = 0o050;

/** The bits of a folder's mode that are kept, its setgid among them. */
const FOLDER_BITS = 0o7777;

/**
 * The bits of a file's mode that are kept: who may do what, and never
 * that it runs as its owner or its group, which a change of group
 * drops and nothing here puts back.
 */
const FILE_BITS = 0o777;

/** How deep below the attachments the walk goes, a bound on a loop. */
const DEEPEST = 16;

/** Why a file under the attachments was left as it is. */
export type LeftBecause =
	| "it lies outside the attachments"
	| "it has another name";

/** How the walk lists a folder, and whom it tells what it left. */
export interface GroupReadWalk {
	/** The names `dir` holds; a test swaps a folder as it is listed. */
	readonly list?: (dir: string) => string[];
	/** Told each file the group can't read that was left so, and why. */
	readonly left?: (path: string, why: LeftBecause) => void;
}

/** The folder a shared attachments folder is, as far as this cares. */
interface Shared {
	readonly owner: number;
	readonly group: number;
	/** The attachments' own real path, which every change lies under. */
	readonly root: string;
	readonly list: (dir: string) => string[];
	readonly left: (path: string, why: LeftBecause) => void;
}

/**
 * Give the group of the folder `attachments` its read of every file and
 * folder below it that this account owns and the group can't read, and
 * say how many were changed. Nothing where the folder isn't shared by
 * group, isn't a folder or isn't there. `walk` is told what was left.
 */
export function giveTheGroupItsRead(
	attachments: string,
	walk: GroupReadWalk = {},
): number {
	const owner = process.getuid?.();
	if (owner === undefined) return 0;
	let folder: Stats;
	let root: string;
	try {
		folder = lstatSync(attachments);
		root = realpathSync(attachments);
	} catch {
		// No attachments, so nothing for a group to read.
		return 0;
	}
	const shared =
		folder.isDirectory() && (folder.mode & SHARED_BY_GROUP) === SHARED_BY_GROUP;
	if (!shared) return 0;
	return givenBelow(
		attachments,
		{
			owner,
			group: folder.gid,
			root,
			list: walk.list ?? ((dir) => readdirSync(dir)),
			left: walk.left ?? (() => undefined),
		},
		0,
	);
}

/** Give the group its read of what `dir` holds, and say how many changed. */
function givenBelow(dir: string, shared: Shared, depth: number): number {
	let names: string[];
	try {
		names = shared.list(dir);
	} catch {
		// A folder that went, or that this account can't list, holds
		// nothing this can change.
		return 0;
	}
	let given = 0;
	for (const name of names) {
		// A name no node hands a worker gains nothing by the group's read.
		if (name.startsWith(".") || namesASecret(name)) continue;
		const path = join(dir, name);
		const wants = wantedOf(path, shared);
		if (wants === undefined) continue;
		if (wants.lacks && widened(path, wants.seen, wants.bits, shared)) {
			given += 1;
		}
		if (wants.seen.isDirectory() && depth < DEEPEST) {
			given += givenBelow(path, shared, depth + 1);
		}
	}
	return given;
}

/**
 * What the group needs of `path` and whether it lacks it, for a file or
 * a folder this account owns; nothing for a link, anything else, or
 * what another account owns.
 */
function wantedOf(
	path: string,
	shared: Shared,
): { seen: Stats; bits: number; lacks: boolean } | undefined {
	let seen: Stats;
	try {
		seen = lstatSync(path);
	} catch {
		// Gone since it was listed.
		return undefined;
	}
	if (seen.uid !== shared.owner) return undefined;
	const bits = seen.isDirectory()
		? GROUP_OPENS
		: seen.isFile()
			? GROUP_READS
			: undefined;
	if (bits === undefined) return undefined;
	const lacks = (seen.mode & bits) !== bits || seen.gid !== shared.group;
	return { seen, bits, lacks };
}

/**
 * Where the open file `fd` itself lies, whatever `path` it was opened
 * by: the link the kernel keeps for an open file where it keeps one,
 * else the path's real path, when that is still the file that is open.
 * Nothing where neither says.
 */
function placeOf(fd: number, path: string, open: Stats): string | undefined {
	try {
		const kept = readlinkSync(`/proc/self/fd/${fd}`);
		if (kept.startsWith("/")) return kept;
	} catch {
		// No such link off Linux, or a /proc this can't read: ask the path.
	}
	try {
		const real = realpathSync(path);
		const there = statSync(real);
		return there.ino === open.ino && there.dev === open.dev ? real : undefined;
	} catch {
		// Gone, or swapped again: nothing says where the open file lies.
		return undefined;
	}
}

/**
 * Why the open file `fd`, opened by `path`, is left as it is: it lies
 * outside `root`, or can't be shown to lie in it, or it is a file with
 * another name, which may lie anywhere. Nothing where it may be changed.
 */
function leftBecause(
	fd: number,
	path: string,
	open: Stats,
	root: string,
): LeftBecause | undefined {
	if (!placeOf(fd, path, open)?.startsWith(`${root}/`)) {
		return "it lies outside the attachments";
	}
	return open.isFile() && open.nlink > 1 ? "it has another name" : undefined;
}

/**
 * Put the file or folder at `path`, last seen as `seen`, in the shared
 * folder's group with `bits` added to its mode, through the file itself
 * and only if it is still what was seen, lies under the attachments and
 * has no other name. Whether it was changed.
 */
function widened(
	path: string,
	seen: Stats,
	bits: number,
	shared: Shared,
): boolean {
	const how =
		constants.O_RDONLY |
		constants.O_NOFOLLOW |
		constants.O_NONBLOCK |
		(seen.isDirectory() ? constants.O_DIRECTORY : 0);
	let fd: number;
	try {
		fd = openSync(path, how);
	} catch {
		// A link now, gone, or one its owner can't open: left as it is.
		return false;
	}
	try {
		const open = fstatSync(fd);
		if (open.ino !== seen.ino || open.dev !== seen.dev) return false;
		if (open.uid !== shared.owner) return false;
		const why = leftBecause(fd, path, open, shared.root);
		if (why !== undefined) {
			shared.left(path, why);
			return false;
		}
		if (open.gid !== shared.group) fchownSync(fd, open.uid, shared.group);
		const kept = open.isDirectory() ? FOLDER_BITS : FILE_BITS;
		fchmodSync(fd, (open.mode & kept) | bits);
		return true;
	} catch {
		// A group this account isn't in, or a disk that takes no mode:
		// the file stays as it was, and the node says so in its log.
		return false;
	} finally {
		closeSync(fd);
	}
}
