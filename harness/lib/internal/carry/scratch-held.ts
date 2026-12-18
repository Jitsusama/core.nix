/**
 * Holds the archive a carried scratch came in against that scratch:
 * whether each file and folder it holds stands there, which files
 * stand newer, and the archive's size and SHA-256. scratch-taken.ts
 * takes the archive away by what this says, and says why and when.
 *
 * The archive is read twice: whole, to sum it, then entry by entry,
 * each file's bytes held against the file of its name in the
 * scratch. A file stands where it is a plain file reached through no
 * link, in a folder that is the scratch's own, with the same bytes;
 * or with others and written later than the one that came, by the
 * laying's own rule (scratch-laid.ts), later to the millisecond than
 * the second its entry names. Each such file is flushed to the disk,
 * and then each folder from the one it lies in up to the scratch's
 * top, so every name the archive goes for is on the disk before it
 * goes. A volume that can't flush a folder is passed over, as a
 * moved file's is (files/move-file.ts).
 *
 * Any doubt is a why, and the archive stays: an entry that can't be
 * read as one a carry packs; one that doesn't stand, or stands
 * changed and no newer; two that stand as one file, as names that
 * differ only in case do on a disk that folds it, since one of the
 * two then has no copy but the archive's; more files newer than a
 * record names; bytes after the archive's end that aren't nothing;
 * a size other than its done file gives it; and an archive that
 * changed while it was read.
 */

import { createHash } from "node:crypto";
import {
	closeSync,
	fstatSync,
	fsyncSync,
	openSync,
	readSync,
	realpathSync,
	type Stats,
} from "node:fs";
import { basename, dirname, join } from "node:path";
import { cutWhole, oneLine, plainQuotes } from "../../mesh/one-line.ts";
import { count } from "../../ui/count.ts";
import { errnoOf } from "../files/errno.ts";
import { syncFolder } from "../files/move-file.ts";
import { messageOf } from "./message.ts";
import { type Bounds, WHY } from "./scratch-goes.ts";
import { READ_AS_FILE, READ_AT_ONCE } from "./scratch-laid.ts";
import {
	BLOCK,
	paddingAfter,
	readHeader,
	type TarEntry,
} from "./scratch-tar.ts";
import { withPlain } from "./scratch-unzipped.ts";

/**
 * The most files standing newer that a record names; an archive
 * with more is kept, since each older copy that goes is named.
 */
const MOST_NEWER = 200;

/** The most of a file's path that a why says. */
const MOST_SAID = 120;

/** Why an archive is kept that isn't the file its holding read. */
export const NOT_AS_READ = "it is no longer the file that was read";

/** `text` on one line, cut, inside quotes it can't close. */
export const quoted = (text: string): string =>
	`"${plainQuotes(cutWhole(oneLine(text), MOST_SAID))}"`;

/** An archive as a record names one. */
export interface ArchiveSaid {
	readonly file: string;
	readonly bytes: number;
	readonly sha256: string;
}

/** How what stands is flushed to the disk: a file held open, a folder by its path. */
export interface Flush {
	readonly file: (fd: number) => void;
	readonly folder: (path: string) => void;
}

/** Each as the system does it, a folder passed over where its volume can't. */
const FLUSH: Flush = { file: fsyncSync, folder: syncFolder };

/** An archive to hold against a scratch. */
export interface Holding {
	/** Where the archive is opened. */
	readonly archive: string;
	readonly scratch: string;
	readonly bounds: Bounds;
	/** The bytes its done file gives it, where it gives any. */
	readonly bytes?: number;
	/** {@link FLUSH} unless a test names its own. */
	readonly flush?: Flush;
	/**
	 * For the machine a scratch left (settle-scratch.ts), which asks
	 * what of the scratch the archive holds a copy of: told how each
	 * file and folder the archive holds stands, and one that is gone
	 * is then no lack, since what is gone needs no copy. A file that
	 * stands is told as it `stood` before its bytes were read, so a
	 * writing of it since shows against that.
	 */
	readonly leftHere?: (entry: TarEntry, how: Stands, stood?: Stats) => void;
}

/**
 * How what an entry names stands in the scratch: a folder as itself
 * or gone; a file the same, newer where it differs and was written
 * later, changed where it differs and wasn't, joined where an earlier
 * entry stood as that very file, or gone.
 */
export type Stands = "same" | "newer" | "changed" | "joined" | "gone";

/** An archive held against its scratch, each file it holds standing there. */
export interface Held {
	readonly archive: ArchiveSaid;
	/** The files that stand newer, whose older copy goes with the archive. */
	readonly newer: readonly string[];
	/** The archive as it stood while it was read. */
	readonly stood: Stats;
}

/** Whether `one` and `other` are one file, unchanged between the two looks. */
export function sameFile(one: Stats, other: Stats): boolean {
	return (
		one.dev === other.dev &&
		one.ino === other.ino &&
		one.size === other.size &&
		one.mtimeMs === other.mtimeMs
	);
}

/** Fills `into` from the file held as `fd`, from `at` on. */
function filled(fd: number, into: Buffer, at: number): Buffer {
	for (let read = 0; read < into.length; ) {
		const got = readSync(fd, into, read, into.length - read, at + read);
		if (got === 0) throw new Error("it ended while it was read");
		read += got;
	}
	return into;
}

/** The pieces of the `size` bytes from `at` on of the file held as `fd`. */
function* piecesOf(fd: number, at: number, size: number): Generator<Buffer> {
	const held = Buffer.alloc(Math.min(size, READ_AT_ONCE));
	for (let read = 0; read < size; read += held.length) {
		const piece = held.subarray(0, Math.min(held.length, size - read));
		yield filled(fd, piece, at + read);
	}
}

/** The SHA-256 of the `size` bytes of the archive held as `fd`. */
function sumOf(fd: number, size: number): string {
	const sum = createHash("sha256");
	for (const piece of piecesOf(fd, 0, size)) sum.update(piece);
	return sum.digest("hex");
}

/** Whether the file held as `fd` holds nothing but nothing from `at` to its `size`. */
function endsAt(fd: number, at: number, size: number): boolean {
	const nothing = Buffer.alloc(Math.min(size - at, READ_AT_ONCE));
	for (const piece of piecesOf(fd, at, size - at)) {
		if (!piece.equals(nothing.subarray(0, piece.length))) return false;
	}
	return true;
}

/** A file's bytes, where they lie in the archive held open. */
interface Body {
	readonly fd: number;
	readonly at: number;
	readonly size: number;
}

/** Whether the file held as `fd` holds `body`'s bytes, which are as many. */
function sameBytes(fd: number, body: Body): boolean {
	const stands = Buffer.alloc(Math.min(body.size, READ_AT_ONCE));
	let at = 0;
	for (const piece of piecesOf(body.fd, body.at, body.size)) {
		if (!filled(fd, stands.subarray(0, piece.length), at).equals(piece)) {
			return false;
		}
		at += piece.length;
	}
	return true;
}

/** What of a scratch a holding has looked at. */
interface Looked {
	/** The scratch's real path. */
	readonly top: string;
	/** Each folder asked of, and whether it is the scratch's own. */
	readonly folders: Map<string, boolean>;
	/** Each file an entry stood as, by its place on the disk. */
	readonly files: Set<string>;
	readonly flush: Flush;
}

/**
 * Whether `folder` is itself a folder of the scratch, reached through
 * no link: its real path is its own, the scratch's being real.
 */
function ownFolder(folder: string, known: Map<string, boolean>): boolean {
	const before = known.get(folder);
	if (before !== undefined) return before;
	let own = false;
	try {
		own = realpathSync(folder) === folder;
	} catch {
		// Not there: nothing stands in it.
	}
	known.set(folder, own);
	return own;
}

/**
 * How what `entry` names stands in the scratch `looked` at: a folder
 * as itself or gone; a file the same as `body`, newer where it
 * differs and was written later, changed where it differs and
 * wasn't, joined where an earlier entry stood as that very file, or
 * gone. A file that stands is flushed to the disk, and `seen` as it
 * stood before its bytes were read.
 */
function standingAs(
	looked: Looked,
	entry: TarEntry,
	body: Body,
	seen: (stood: Stats) => void,
): Stands {
	const { top, folders } = looked;
	const names = entry.path.split("/");
	if (names.some((name) => name === "" || name === "." || name === "..")) {
		return "gone";
	}
	if (entry.folder) {
		return ownFolder(join(top, ...names), folders) ? "same" : "gone";
	}
	if (!ownFolder(join(top, ...names.slice(0, -1)), folders)) return "gone";
	let fd: number;
	try {
		fd = openSync(join(top, ...names), READ_AS_FILE);
	} catch {
		// Not there, a link, or not to be opened: it doesn't stand as it came.
		return "gone";
	}
	try {
		const stood = fstatSync(fd);
		if (!stood.isFile()) return "gone";
		const place = `${stood.dev}:${stood.ino}`;
		if (looked.files.has(place)) return "joined";
		looked.files.add(place);
		const same = stood.size === body.size && sameBytes(fd, body);
		// Newer as the laying says it: later than the second the entry names.
		if (!same && !(stood.mtimeMs > entry.modified * 1000)) return "changed";
		looked.flush.file(fd);
		seen(stood);
		return same ? "same" : "newer";
	} finally {
		closeSync(fd);
	}
}

/**
 * Flushes the scratch's top and each folder between it and a folder
 * `looked` found to be the scratch's own, so the name of every file
 * and folder that stood is on the disk.
 */
function flushed(looked: Looked): void {
	const each = new Set([looked.top]);
	for (const [folder, own] of looked.folders) {
		for (let at = folder; own && !each.has(at); at = dirname(at)) each.add(at);
	}
	for (const folder of each) looked.flush.folder(folder);
}

/** What an archive holds that doesn't stand as it came: how many, and the first. */
interface Lacking {
	count: number;
	first?: string;
}

/** Why the archive stays for what is `gone`, `changed` and `joined`, or nothing where each is none. */
function whyLacking(
	gone: Lacking,
	changed: Lacking,
	joined: Lacking,
): string | undefined {
	const whys = [
		gone.first === undefined
			? undefined
			: `${count(gone.count, "file or folder", "files or folders")} it holds ${gone.count === 1 ? "doesn't" : "don't"} stand in the scratch, ${quoted(gone.first)} the first`,
		changed.first === undefined
			? undefined
			: `${count(changed.count, "file")} it holds ${changed.count === 1 ? "stands there changed and no newer than it" : "stand there changed and no newer than they"} came, ${quoted(changed.first)} the first`,
		joined.first === undefined
			? undefined
			: `${count(joined.count, "file")} it holds ${joined.count === 1 ? "stands" : "stand"} there as one file with another it holds, ${quoted(joined.first)} the first`,
	].filter((why) => why !== undefined);
	return whys.length === 0 ? undefined : whys.join("; ");
}

/**
 * Holds each file of the archive held as `fd`, `size` bytes, against
 * the scratch: the paths of those that stand newer, or why the
 * archive holds something the scratch doesn't.
 */
function heldAgainst(
	fd: number,
	size: number,
	holding: Holding,
): { readonly newer: readonly string[] } | { readonly why: string } {
	const { bounds } = holding;
	const looked: Looked = {
		top: realpathSync(holding.scratch),
		folders: new Map(),
		files: new Set(),
		flush: holding.flush ?? FLUSH,
	};
	const newer: string[] = [];
	const lacking: Record<"gone" | "changed" | "joined", Lacking> = {
		gone: { count: 0 },
		changed: { count: 0 },
		joined: { count: 0 },
	};
	let at = 0;
	for (let entries = 1; ; entries += 1) {
		const block = Buffer.alloc(BLOCK);
		const got = readSync(fd, block, 0, BLOCK, at);
		const read = readHeader(block.subarray(0, got));
		if (read.kind === "end") break;
		if (read.kind === "refused" || entries > bounds.entries) {
			return {
				why: `entry ${entries} of it can't be read as one a carry packs`,
			};
		}
		const { entry } = read;
		at += BLOCK;
		if (at + entry.size > size) return { why: "it ends inside a file" };
		const stood: Stats[] = [];
		const body = { fd, at, size: entry.size };
		const how = standingAs(looked, entry, body, (as) => stood.push(as));
		at += entry.size + paddingAfter(entry.size);
		holding.leftHere?.(entry, how, stood[0]);
		if (how === "newer") newer.push(entry.path);
		if (how === "same" || how === "newer") continue;
		if (how === "gone" && holding.leftHere !== undefined) continue;
		lacking[how].count += 1;
		lacking[how].first ??= entry.path;
	}
	// A header damaged into a block of nothing reads as the end, with
	// every file after it unlooked at.
	if (!endsAt(fd, at, size)) {
		return { why: "bytes follow its end that are no archive's" };
	}
	const why = whyLacking(lacking.gone, lacking.changed, lacking.joined);
	if (why !== undefined) return { why };
	if (newer.length > MOST_NEWER) {
		return {
			why: `more than ${MOST_NEWER} files it holds stand newer in the scratch, too many for its record to name each`,
		};
	}
	flushed(looked);
	return { newer };
}

/**
 * Holds `holding`'s archive against its scratch, or says why it
 * stays; nothing where no archive is there to open, which is another
 * asking's taking of it.
 */
export function held(
	holding: Holding,
): Held | { readonly why: string } | undefined {
	const { bounds } = holding;
	let fd: number;
	try {
		fd = openSync(holding.archive, READ_AS_FILE);
	} catch (error) {
		if (errnoOf(error) === "ENOENT") return undefined;
		return {
			why: `it couldn't be opened (${errnoOf(error) ?? messageOf(error)})`,
		};
	}
	try {
		const stood = fstatSync(fd);
		if (!stood.isFile()) return { why: "it is no plain file" };
		if (stood.size > bounds.archiveBytes) {
			return { why: `it is ${WHY.pastBytes(bounds)}` };
		}
		if (holding.bytes !== undefined && stood.size !== holding.bytes) {
			return {
				why: `it holds ${count(stood.size, "byte")} where its done file says ${holding.bytes}`,
			};
		}
		const sha256 = sumOf(fd, stood.size);
		const file = basename(holding.archive);
		// Summed and looked at as it crossed, and held against the
		// scratch as the plain archive it is (scratch-unzipped.ts).
		const against = withPlain(
			{ fd, size: stood.size },
			{ name: file, scratch: holding.scratch, most: bounds.archiveBytes },
			(plain) => heldAgainst(plain.fd, plain.size, holding),
		);
		if ("why" in against) return against;
		if (!sameFile(stood, fstatSync(fd))) return { why: NOT_AS_READ };
		return {
			archive: { file, bytes: stood.size, sha256 },
			newer: against.newer,
			stood,
		};
	} catch (error) {
		return {
			why: `it couldn't be held against the scratch (${messageOf(error)})`,
		};
	} finally {
		closeSync(fd);
	}
}
