/**
 * Lays the archive of a carried scratch into the quest's scratch
 * where its session lands, and says what was laid and what stayed.
 *
 * The archive is another machine's word, and a fenced command there
 * can write one, so nothing it says is taken: every bound is counted
 * here as it is read, every name is judged again by the rules it was
 * packed under (scratch-goes.ts), and only a plain file or a folder
 * is an entry at all (scratch-tar.ts). One entry that fails any of
 * these ends the laying there and it is said not laid: an archive
 * this harness packed holds no such entry, so the rest is trusted no
 * further. What was laid before it stays laid.
 *
 * What stands in the scratch already is the landing machine's to
 * keep. Nothing is written through a link standing there, on the way
 * or at the last name, and a plain file standing there that was
 * written later than the one that comes stays, named as newer here.
 * A file is laid with the time it was last written where it left, so
 * a session that comes back finds which of two copies is the later
 * by this machine's own file times; a time ahead of this clock is
 * read as now. Each file takes the mode this account's files take,
 * whatever the archive says of it.
 *
 * It is read and written on the caller's thread: an arrival is a
 * program of its own, with no session beside it.
 */

import { randomUUID } from "node:crypto";
import {
	closeSync,
	constants,
	fstatSync,
	futimesSync,
	lstatSync,
	mkdirSync,
	openSync,
	readFileSync,
	readSync,
	renameSync,
	rmSync,
	writeSync,
} from "node:fs";
import { basename, dirname, join } from "node:path";
import { errnoOf } from "../files/errno.ts";
import { isRecord } from "../record.ts";
import type { Handover } from "./handover.ts";
import { messageOf } from "./message.ts";
import {
	BOUNDS,
	type Bounds,
	type Stayed,
	type StayedSaid,
	saidOf,
	WHY,
	whyNotLaid,
} from "./scratch-goes.ts";
import { scratchArchiveOf } from "./scratch-packed.ts";
import {
	BLOCK,
	paddingAfter,
	readHeader,
	type TarEntry,
} from "./scratch-tar.ts";

/** An arrival's word of the scratch its carry brought. */
export interface ScratchLaid extends StayedSaid {
	/** Whether the archive was read to its end and laid. */
	readonly laid: boolean;
	/** How many files stand as they came, and their bytes. */
	readonly files: number;
	readonly bytes: number;
}

/** What laying an archive needs. */
export interface Laying {
	/** The archive, beside the done file that names it. */
	readonly archive: string;
	/** The quest's scratch folder here. */
	readonly scratch: string;
	/** This machine's clock, in milliseconds. */
	readonly now: number;
	/** The bounds it is held to; {@link BOUNDS} unless a test names its own. */
	readonly bounds?: Bounds;
}

/**
 * The name of the archive `handover` says its scratch came in, beside
 * the done file, or nothing where it says none: only the one name a
 * carry of its session writes is taken, whatever else it says.
 */
export function archiveNamedIn(handover: Handover): string | undefined {
	const { scratch } = handover;
	if (!isRecord(scratch)) return undefined;
	return scratch.file === scratchArchiveOf(handover.session)
		? scratch.file
		: undefined;
}

/**
 * What an arrival says on its own streams of `laid`, or nothing where
 * the archive was laid and nothing stayed.
 */
export function laidSaid(laid: ScratchLaid): string | undefined {
	if (laid.laid && laid.stayed.length === 0) return undefined;
	const named = laid.stayed.map(({ path, why }) => `${path} (${why})`);
	const more = laid.more === undefined ? "" : `, and ${laid.more} more`;
	const stayed = `${named.join("; ")}${more}`;
	return laid.laid
		? `its quest's scratch was laid but for these, which stay as they stand here: ${stayed}`
		: `its quest's scratch wasn't laid whole: ${stayed}`;
}

/** How the archive is opened: no link followed, no pipe waited on. */
const READ_AS_FILE =
	constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK;

/** How a file is laid: made new, through no link. */
const WRITE_NEW =
	constants.O_WRONLY |
	constants.O_CREAT |
	constants.O_EXCL |
	constants.O_NOFOLLOW;

/** The most of an entry's path said where the laying ends at it. */
const PATH_SAID = 120;

/** Where the laying stands: what it laid, and what stayed. */
interface Laid {
	files: number;
	bytes: number;
	readonly stayed: Stayed[];
	/** Each folder of the scratch asked after: where it is, or that it stays. */
	readonly folders: Map<string, string | undefined>;
}

/**
 * Lays the archive into the scratch. Where it isn't there, or doesn't
 * hold up, the answer says it wasn't laid and names the archive with
 * why; an arrival never waits for one.
 */
export function layScratch(laying: Laying): ScratchLaid {
	const laid: Laid = { files: 0, bytes: 0, stayed: [], folders: new Map() };
	const ended = readInto(laying, laid);
	if (ended !== undefined) {
		laid.stayed.push({ path: basename(laying.archive), why: ended });
	}
	return {
		laid: ended === undefined,
		files: laid.files,
		bytes: laid.bytes,
		...saidOf(laid.stayed),
	};
}

/** Reads the archive into `laid`; answers why it ended before its end. */
function readInto(laying: Laying, laid: Laid): string | undefined {
	const bounds = laying.bounds ?? BOUNDS;
	let archive: number;
	try {
		archive = openSync(laying.archive, READ_AS_FILE);
	} catch (error) {
		return errnoOf(error) === "ENOENT"
			? "the archive isn't here"
			: `the archive couldn't be opened (${errnoOf(error) ?? messageOf(error)})`;
	}
	try {
		const stood = fstatSync(archive);
		if (!stood.isFile()) return "the archive is no plain file";
		if (stood.size > bounds.archiveBytes) {
			return `the archive is ${WHY.pastBytes(bounds)}`;
		}
		const root = lstatSync(laying.scratch, { throwIfNoEntry: false });
		if (root === undefined || !root.isDirectory()) {
			return "the scratch here is no folder";
		}
		laid.folders.set("", laying.scratch);
		return readEntries(archive, laying, laid, bounds);
	} catch (error) {
		return `the laying failed (${messageOf(error)})`;
	} finally {
		closeSync(archive);
	}
}

/** Reads each entry of `archive` and lays it; answers why it ended early. */
function readEntries(
	archive: number,
	laying: Laying,
	laid: Laid,
	bounds: Bounds,
): string | undefined {
	let at = 0;
	for (let entries = 1; ; entries += 1) {
		const block = Buffer.alloc(BLOCK);
		const got = readSync(archive, block, 0, BLOCK, at);
		const read = readHeader(block.subarray(0, got));
		if (read.kind === "end") return undefined;
		if (read.kind === "refused") return endedAt(entries, read.why);
		const { entry } = read;
		const why = whyNot(entry, entries, bounds);
		if (why !== undefined) return endedAt(entries, why, entry.path);
		at += BLOCK;
		if (entry.folder) {
			folderOf(entry.path, laid);
			continue;
		}
		const held = Buffer.alloc(entry.size);
		if (readSync(archive, held, 0, entry.size, at) !== entry.size) {
			return endedAt(entries, "it ends inside a file", entry.path);
		}
		at += entry.size + paddingAfter(entry.size);
		layFile(entry, held, laying.now, laid);
	}
}

/** Why the entry numbered `entries` ends the laying, by a bound or its name. */
function whyNot(
	entry: TarEntry,
	entries: number,
	bounds: Bounds,
): string | undefined {
	if (entries > bounds.entries) return WHY.pastEntries(bounds);
	if (entry.size > bounds.fileBytes) return WHY.large(bounds);
	return whyNotLaid(entry.path);
}

/** Why the laying ended at the entry numbered `entry`, naming its path. */
function endedAt(entry: number, why: string, path?: string): string {
	const named =
		path === undefined
			? ""
			: ` ${JSON.stringify(path.length <= PATH_SAID ? path : `${path.slice(0, PATH_SAID)}...`)}`;
	return `entry ${entry} of the archive${named} can't be laid (${why}), so nothing after it was read`;
}

/**
 * Where the folder `path` of the scratch is, made where none stands,
 * or nothing where it stays: a link or a file stands at it or on the
 * way to it, named once at the highest such.
 */
function folderOf(path: string, laid: Laid): string | undefined {
	if (laid.folders.has(path)) return laid.folders.get(path);
	const above = folderOf(path.includes("/") ? dirname(path) : "", laid);
	const at = above === undefined ? undefined : standing(above, path, laid);
	laid.folders.set(path, at);
	return at;
}

/** The folder `path` under `above`, made if need be; nothing where it stays. */
function standing(above: string, path: string, laid: Laid): string | undefined {
	const at = join(above, basename(path));
	const stood = lstatSync(at, { throwIfNoEntry: false });
	if (stood === undefined) {
		mkdirSync(at);
		return at;
	}
	if (stood.isDirectory()) return at;
	const why = stood.isSymbolicLink()
		? "a link stands in its way here"
		: "a file stands where its folder goes here";
	laid.stayed.push({ path: `${path}/`, why });
	return undefined;
}

/**
 * Lays the file `entry` holding `held`, unless its folder stays or
 * what stands at its name is to be kept.
 */
function layFile(entry: TarEntry, held: Buffer, now: number, laid: Laid): void {
	const { path } = entry;
	const folder = folderOf(path.includes("/") ? dirname(path) : "", laid);
	if (folder === undefined) return;
	const at = join(folder, basename(path));
	const modified = Math.min(entry.modified * 1000, now);
	const stood = lstatSync(at, { throwIfNoEntry: false });
	if (stood !== undefined && !stood.isFile()) {
		const why = stood.isSymbolicLink()
			? "a link stands at its name here"
			: "a folder stands at its name here";
		laid.stayed.push({ path, why });
		return;
	}
	const same =
		stood !== undefined &&
		stood.size === held.length &&
		readFileSync(at).equals(held);
	if (stood !== undefined && !same && stood.mtimeMs > modified) {
		laid.stayed.push({ path, why: WHY.newer });
		return;
	}
	if (!same) writeBeside(at, held, now, modified);
	laid.files += 1;
	laid.bytes += held.length;
}

/**
 * Writes `held` under a name beside `at` and renames it there, so a
 * laying that is killed leaves no half of a file under its name.
 */
function writeBeside(
	at: string,
	held: Buffer,
	now: number,
	modified: number,
): void {
	const beside = `${at}.laying-${randomUUID()}`;
	rmSync(beside, { force: true });
	const file = openSync(beside, WRITE_NEW, 0o666);
	try {
		for (let wrote = 0; wrote < held.length; ) {
			wrote += writeSync(file, held, wrote);
		}
		futimesSync(file, now / 1000, modified / 1000);
	} finally {
		closeSync(file);
	}
	renameSync(beside, at);
}
