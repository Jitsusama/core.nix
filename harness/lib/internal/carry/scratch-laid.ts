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
 * A folder that brings a cache's tag is the one thing passed over
 * and laid on from. This harness packs none its session's list
 * doesn't keep, but one from before the tag was known packs such a
 * folder under any name no rule knew, and machines hold different
 * harnesses for days; a build may write its tag while the pack
 * walks, too. A tag marks what is made again and is no way to run
 * a laid file, so nothing wants the laying stopped: the folder is
 * named as staying, made again, and nothing of it from its tag on
 * is laid. What sorted before the tag there is laid
 * already, and stays.
 *
 * What stands in the scratch already is the landing machine's to
 * keep. Nothing is written or read through a link standing there, on
 * the way or at the last name. A fenced command of the quest may
 * write the scratch while it is laid, so each folder laid into is
 * held open and gone by as it is held, and a link put where it stood
 * since is never gone through. Where a system gives a held folder no
 * path of its own, each folder on the way is looked at again before
 * a file is made and before it is renamed, which leaves an instant.
 *
 * A plain file standing there that was written later than the one
 * that comes stays, named as newer here. A file is laid with the
 * time it was last written where it left, so a session that comes
 * back finds which of two copies is the later by this machine's own
 * file times. A file dated ahead of this clock is laid as written
 * now and replaces nothing that stands: the archive's times are its
 * own word. Each file takes the mode this account's files take,
 * whatever the archive says of it.
 *
 * No file is held whole: one is read from the archive a piece at a
 * time, whether it is weighed against what stands or written, so a
 * file of any size is laid in the room a small one takes.
 *
 * It is read and written on the caller's thread: an arrival is a
 * program of its own, with no session beside it.
 */

import { randomUUID } from "node:crypto";
import {
	closeSync,
	constants,
	existsSync,
	fstatSync,
	fsyncSync,
	futimesSync,
	lstatSync,
	mkdirSync,
	openSync,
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
	packedSaidIn,
	type Stayed,
	type StayedNames,
	type StayedSaid,
	type StayedWeighed,
	saidOf,
	WHY,
	whyNotLaid,
} from "./scratch-goes.ts";
import { plainNameOf } from "./scratch-gzipped.ts";
import {
	KEEP_NAME,
	KEEP_READ,
	KEEPS_NONE,
	type Keep,
	keepOf,
} from "./scratch-keep.ts";
import type { Stands } from "./scratch-laid-stands.ts";
import { scratchArchiveOf } from "./scratch-packed.ts";
import { opensAsTag, TAG_NAME, TAG_READ } from "./scratch-tagged.ts";
import {
	BLOCK,
	paddingAfter,
	readHeader,
	type TarEntry,
} from "./scratch-tar.ts";

/** An arrival's word of the scratch its carry brought. */
export interface ScratchLaid extends StayedSaid {
	/**
	 * Whether the archive was read to its end and laid, or its done
	 * file says there was none to lay ({@link noneToLay}).
	 */
	readonly laid: boolean;
	/** How many files stand as they came, and their bytes. */
	readonly files: number;
	readonly bytes: number;
	/**
	 * What its done file says stayed where the scratch was packed, on
	 * the machine it left ({@link withPacked}), with what it weighed
	 * of them; `stayedNeeded` then counts the needed of both.
	 */
	readonly packed?: StayedNames & StayedWeighed;
	/** Set where what wasn't laid lies in parts that stay here. */
	readonly partsHere?: true;
}

/**
 * How an archive's why opens where it wasn't beside its done file as
 * the arrival laid it: the one why a later landing mends
 * (scratch-late.ts).
 */
export const ARCHIVE_ABSENT = "the archive isn't here";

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
	/** Why it wasn't laid where it isn't there, in its arrival's words. */
	readonly absent?: string;
	/**
	 * What its done file says went beside the archive and wasn't
	 * laid, as parts it names too (scratch-parts-laid.ts): said with
	 * what stayed, and the scratch then isn't laid whole whatever the
	 * archive held.
	 */
	readonly unlaid?: readonly Stayed[];
}

/**
 * The name of the archive `handover` says its scratch came in, beside
 * the done file, or nothing where it says none: only the one name a
 * carry of its session writes is taken, or that name as one crosses
 * gzipped (scratch-gzipped.ts), whatever else it says.
 */
export function archiveNamedIn(handover: Handover): string | undefined {
	const file = isRecord(handover.scratch) ? handover.scratch.file : undefined;
	if (typeof file !== "string") return undefined;
	return plainNameOf(file) === scratchArchiveOf(handover.session)
		? file
		: undefined;
}

/**
 * What an arrival says of a scratch `handover` says held nothing:
 * that it names no archive, no file that went, an empty list of what
 * stayed and a count of none needed, each as said and none taken as
 * read. None to lay, and nothing stayed here. Nothing where it says
 * nothing of a scratch, as an older harness's done file and a
 * resting session's do, or says one in another shape.
 */
export function noneToLay(handover: Handover): ScratchLaid | undefined {
	const { scratch } = handover;
	if (!isRecord(scratch)) return undefined;
	const { file, files, stayed, stayedNeeded } = scratch;
	if (file !== undefined || files !== 0 || stayedNeeded !== 0) return undefined;
	if (!Array.isArray(stayed) || stayed.length > 0) return undefined;
	return { laid: true, files: 0, bytes: 0, ...saidOf([]) };
}

/**
 * `laid` with what `handover` says stayed where its scratch was
 * packed, where it says any: whoever turns the machine it left down
 * reads the arrival's word alone, and what the packing left is only
 * there. Its needed are counted with those the laying left.
 */
export function withPacked(laid: ScratchLaid, handover: Handover): ScratchLaid {
	const said = packedSaidIn(handover.scratch);
	if (said === undefined) return laid;
	const { stayedNeeded, ...packed } = said;
	return { ...laid, stayedNeeded: laid.stayedNeeded + stayedNeeded, packed };
}

/**
 * What an arrival says on its own streams of `laid`, or nothing where
 * the archive was laid and nothing stayed. One that wasn't laid whole
 * ends on where the rest is: on `from`, the machine that carried it,
 * while that machine stands, or in the parts that stay here.
 */
export function laidSaid(laid: ScratchLaid, from: string): string | undefined {
	if (laid.laid && laid.stayed.length === 0) return undefined;
	const named = laid.stayed.map(({ path, why }) => `${path} (${why})`);
	const more = laid.more === undefined ? "" : `, and ${laid.more} more`;
	const stayed = `${named.join("; ")}${more}`;
	if (laid.laid) {
		return `its hypha's scratch was laid but for these, which stay as they stand here: ${stayed}`;
	}
	const rest = laid.partsHere
		? "is in the parts that stay here, and an arrival of it asked again lays on from them"
		: `is on ${from} while that machine stands`;
	return `its hypha's scratch wasn't laid whole: ${stayed}; what wasn't laid ${rest}`;
}

/** How the archive is opened: no link followed, no pipe waited on. */
export const READ_AS_FILE =
	constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK;

/** How a file is laid: made new, through no link. */
const WRITE_NEW =
	constants.O_WRONLY |
	constants.O_CREAT |
	constants.O_EXCL |
	constants.O_NOFOLLOW;

/** How a folder is held open: as a folder, through no link. */
export const HOLD_FOLDER =
	constants.O_RDONLY | constants.O_DIRECTORY | constants.O_NOFOLLOW;

/** Where a system gives each file a program holds open a path. */
export const HELD_PATHS = "/proc/self/fd";

/** The most folders held open at once, but for those on the way to one. */
const HELD_MOST = 64;

/** Why a folder stays that was moved while the archive was laid. */
const NOT_LOOKED_AT = "its folder here is not the one the laying looked at";

/** The most of an entry's path said where the laying ends at it. */
const PATH_SAID = 120;

/** How many bytes of a file are read from the archive at once. */
export const READ_AT_ONCE = 1024 * 1024;

/** An archive held open, and the bytes it holds. */
interface Opened {
	readonly fd: number;
	readonly size: number;
}

/** Where archives are laid, when, and the bounds each is held to. */
interface Into {
	readonly scratch: string;
	readonly now: number;
	readonly bounds: Bounds;
	/**
	 * Set where each file is flushed to the disk before it takes its
	 * name, and one standing that holds what comes where it stands:
	 * what it came in is taken away, so it is the only copy.
	 */
	readonly durable?: true;
}

/** A scratch being laid into, an archive at a time. */
interface LaidInto {
	/**
	 * Lays the archive held open as the next of the scratch's;
	 * answers why it ended before its end.
	 */
	readonly lay: (archive: Opened) => string | undefined;
	/**
	 * Lets the scratch go and says what was laid and what stayed,
	 * `ended` with it: laid whole only where nothing ended it, and
	 * `also` with it, which ends nothing.
	 */
	readonly said: (
		ended: readonly Stayed[],
		also?: readonly Stayed[],
	) => ScratchLaid;
	/** Where the laying stands, to be taken up from (scratch-laid-stands.ts). */
	readonly stands: () => Stands;
}

/** A file's bytes, where they lie in an archive held open. */
interface Body {
	readonly fd: number;
	readonly at: number;
	readonly size: number;
}

/** A folder a tag marked, and what came of it that was not laid. */
interface Cache {
	readonly path: string;
	/** The bytes of its tag and of each file passed over since. */
	bytes: number;
}

/** What a laying holds from one archive of a scratch to the next. */
interface Reading {
	/** Which archive is read, counted from one. */
	archive: number;
	/** The session's list, once the first archive brought one. */
	keep: Keep;
	/** That list as it was read. */
	list?: Buffer;
	/** Each folder a tag marked, of which nothing more is laid. */
	readonly caches: Cache[];
}

/** A folder of the scratch held open. */
interface Held {
	readonly fd: number;
	/** Where it stood when it was opened. */
	readonly path: string;
	/** The folder it lies in; none for the scratch itself. */
	readonly above?: Held;
}

/** Where the laying stands: what it laid, and what stayed. */
interface Laid {
	files: number;
	bytes: number;
	readonly stayed: Stayed[];
	/** Each folder of the scratch that stays, said once. */
	readonly stays: Set<string>;
	/** Each folder being laid into, by its path in the scratch. */
	readonly held: Map<string, Held>;
	/** Whether a held folder has a path of its own to go by. */
	readonly byHeld: boolean;
	/** Whether each file is flushed before it takes its name. */
	readonly durable: boolean;
}

/**
 * Lays the archive into the scratch. Where it isn't there, or doesn't
 * hold up, the answer says it wasn't laid and names the archive with
 * why; an arrival is never stopped by one.
 */
export function layScratch(laying: Laying): ScratchLaid {
	const { scratch, now } = laying;
	const bounds = laying.bounds ?? BOUNDS;
	const into = layingInto({ scratch, now, bounds });
	const why = readInto(laying, bounds, into);
	const ended =
		why === undefined ? [] : [{ path: basename(laying.archive), why }];
	return into.said([...ended, ...(laying.unlaid ?? [])]);
}

/**
 * The scratch `into` names, to lay archives into as one scratch:
 * the session's list is the first archive's first entry, and a
 * folder a tag marked in one is passed over in each after it. An
 * archive that can't be laid is answered with why and stops
 * nothing. It is taken up from `from`, where an earlier laying
 * of the same archives stood.
 */
export function layingInto(into: Into, from?: Stands): LaidInto {
	const laid: Laid = {
		files: from?.files ?? 0,
		bytes: from?.bytes ?? 0,
		stayed: [...(from?.stayed ?? [])],
		stays: new Set(from?.stays),
		held: new Map(),
		byHeld: existsSync(HELD_PATHS),
		durable: into.durable === true,
	};
	const list =
		from?.keep === undefined ? undefined : Buffer.from(from.keep, "base64");
	const reading: Reading = {
		archive: from?.archives ?? 0,
		keep: list === undefined ? KEEPS_NONE : keepOf(list),
		caches: (from?.caches ?? []).map((one) => ({ ...one })),
		...(list === undefined ? {} : { list }),
	};
	const lay = (archive: Opened) => {
		try {
			if (!laid.held.has("")) {
				const root = heldAt(into.scratch);
				if (root === undefined) return "the scratch here is no folder";
				laid.held.set("", root);
			}
			reading.archive += 1;
			return readEntries(archive, into, laid, reading);
		} catch (error) {
			return `the laying failed (${messageOf(error)})`;
		}
	};
	const said = (ended: readonly Stayed[], also: readonly Stayed[] = []) => {
		letGo(laid, true);
		const caches = reading.caches.map(cacheSaid);
		return {
			laid: ended.length === 0,
			files: laid.files,
			bytes: laid.bytes,
			...saidOf([...laid.stayed, ...caches, ...ended, ...also]),
		};
	};
	const stands = (): Stands => ({
		archives: reading.archive,
		files: laid.files,
		bytes: laid.bytes,
		stayed: [...laid.stayed],
		stays: [...laid.stays],
		caches: reading.caches.map((one) => ({ ...one })),
		...(reading.list && { keep: reading.list.toString("base64") }),
	});
	return { lay, said, stands };
}

/** A folder passed over for its tag, as one that stayed. */
function cacheSaid({ path, bytes }: Cache): Stayed {
	return { path: `${path}/`, why: WHY.cache, needed: false, bytes };
}

/** Lays the archive `into` names; answers why it ended before its end. */
function readInto(
	laying: Laying,
	bounds: Bounds,
	into: LaidInto,
): string | undefined {
	let archive: number;
	try {
		archive = openSync(laying.archive, READ_AS_FILE);
	} catch (error) {
		return errnoOf(error) === "ENOENT"
			? (laying.absent ?? ARCHIVE_ABSENT)
			: `the archive couldn't be opened (${errnoOf(error) ?? messageOf(error)})`;
	}
	try {
		const stood = fstatSync(archive);
		if (!stood.isFile()) return "the archive is no plain file";
		if (stood.size > bounds.archiveBytes) {
			return `the archive is ${WHY.pastBytes(bounds)}`;
		}
		return into.lay({ fd: archive, size: stood.size });
	} catch (error) {
		return `the laying failed (${messageOf(error)})`;
	} finally {
		closeSync(archive);
	}
}

/** Reads each entry of `archive` and lays it; answers why it ended early. */
function readEntries(
	archive: Opened,
	into: Into,
	laid: Laid,
	reading: Reading,
): string | undefined {
	const { caches } = reading;
	let at = 0;
	for (let entries = 1; ; entries += 1) {
		const block = Buffer.alloc(BLOCK);
		const got = readSync(archive.fd, block, 0, BLOCK, at);
		const read = readHeader(block.subarray(0, got));
		if (read.kind === "end") return undefined;
		if (read.kind === "refused") return endedAt(entries, read.why);
		const { entry } = read;
		const kept = reading.keep.holds(entry.path);
		const passed = caches.find((one) => entry.path.startsWith(`${one.path}/`));
		const why = whyNot(entry, entries, into.bounds, passed ? undefined : kept);
		if (why !== undefined) {
			return endedAt(entries, why, passed ? undefined : entry.path);
		}
		at += BLOCK;
		if (at + entry.size > archive.size) {
			const named = passed ? undefined : entry.path;
			return endedAt(entries, "it ends inside a file", named);
		}
		if (passed) {
			if (entry.folder) continue;
			passed.bytes += entry.size;
			at += entry.size + paddingAfter(entry.size);
			continue;
		}
		if (entry.folder) {
			folderFor(entry.path, laid);
			continue;
		}
		const body = { fd: archive.fd, at, size: entry.size };
		at += entry.size + paddingAfter(entry.size);
		// A carry packs its session's list first, so it is read only there.
		if (reading.archive === 1 && entries === 1 && entry.path === KEEP_NAME) {
			reading.list = openingOf(body, KEEP_READ);
			reading.keep = keepOf(reading.list);
		}
		const cache = kept ? undefined : cacheTaggedBy(entry, body);
		if (cache !== undefined) {
			caches.push({ path: cache, bytes: entry.size });
			continue;
		}
		layFile(entry, body, into.now, laid);
	}
}

/**
 * Fills `into` from the archive held as `fd`, from `at` on. One
 * that ends first was shortened since it was looked at, and ends
 * the laying.
 */
function filled(fd: number, into: Buffer, at: number): Buffer {
	for (let read = 0; read < into.length; ) {
		const got = readSync(fd, into, read, into.length - read, at + read);
		if (got === 0) throw new Error("the archive ended inside a file");
		read += got;
	}
	return into;
}

/** The first bytes of `body`, `most` of them at most. */
function openingOf(body: Body, most: number): Buffer {
	return filled(body.fd, Buffer.alloc(Math.min(body.size, most)), body.at);
}

/**
 * The bytes of `body` a piece at a time, each read over the one
 * before it: a piece is its taker's only until the next is asked.
 */
function* piecesOf(body: Body): Generator<Buffer> {
	const held = Buffer.alloc(Math.min(body.size, READ_AT_ONCE));
	for (let at = 0; at < body.size; at += held.length) {
		const piece = held.subarray(0, Math.min(held.length, body.size - at));
		yield filled(body.fd, piece, body.at + at);
	}
}

/**
 * The folder the file `entry`, whose bytes are `body`, marks as a
 * cache: the one it lies in, where it is a tag. Nothing for a tag
 * right in the scratch, which a carry packs as any plain file, the
 * scratch being no folder it leaves.
 */
function cacheTaggedBy(entry: TarEntry, body: Body): string | undefined {
	if (basename(entry.path) !== TAG_NAME || !entry.path.includes("/")) {
		return undefined;
	}
	return opensAsTag(openingOf(body, TAG_READ))
		? dirname(entry.path)
		: undefined;
}

/**
 * Why the entry numbered `entries` ends the laying, by a bound or its
 * name, `kept` saying the archive's own list names it. One that is
 * passed over, `kept` left out, is held to the bounds alone: it is
 * laid under no name.
 */
function whyNot(
	entry: TarEntry,
	entries: number,
	bounds: Bounds,
	kept: boolean | undefined,
): string | undefined {
	if (entries > bounds.entries) return WHY.pastEntries(bounds);
	if (entry.size > bounds.fileBytes) return WHY.large(bounds);
	return kept === undefined ? undefined : whyNotLaid(entry.path, kept);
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
 * The folder at `at` held open, said to stand at `path` in `above`,
 * or nothing where a link or no folder stands there.
 */
function heldAt(at: string, path = at, above?: Held): Held | undefined {
	try {
		const fd = openSync(at, HOLD_FOLDER);
		return above === undefined ? { fd, path } : { fd, path, above };
	} catch (error) {
		const code = errnoOf(error) ?? "";
		if (["ENOENT", "ENOTDIR", "ELOOP"].includes(code)) return undefined;
		throw error;
	}
}

/**
 * The name `name` in the folder `held`: by the folder as it is held
 * where that has a path, and otherwise by where it stood.
 */
function nameIn(held: Held, name: string, laid: Laid): string {
	return join(laid.byHeld ? `${HELD_PATHS}/${held.fd}` : held.path, name);
}

/** Whether `held`, and each folder above it, stands where it was opened. */
function stillAt(held: Held): boolean {
	const at = lstatSync(held.path, { throwIfNoEntry: false });
	const open = fstatSync(held.fd);
	const same =
		at?.isDirectory() === true && at.ino === open.ino && at.dev === open.dev;
	return same && (held.above === undefined || stillAt(held.above));
}

/** Closes each folder held but the scratch itself, and that too for `all`. */
function letGo(laid: Laid, all = false): void {
	for (const [path, held] of laid.held) {
		if (path === "" && !all) continue;
		closeSync(held.fd);
		laid.held.delete(path);
	}
}

/**
 * Lets go of the folder `path` and of each held under it, and says
 * once that it stays: it isn't the folder the laying looked at.
 */
function moved(path: string, laid: Laid): undefined {
	for (const [under, held] of laid.held) {
		if (under !== path && !under.startsWith(`${path}/`)) continue;
		closeSync(held.fd);
		laid.held.delete(under);
	}
	laid.stays.add(path);
	laid.stayed.push({
		path: path === "" ? "./" : `${path}/`,
		why: NOT_LOOKED_AT,
	});
	return undefined;
}

/**
 * The folder `path` as {@link folderOf} answers it, once no more
 * folders are held open than {@link HELD_MOST} and those on its way.
 */
function folderFor(path: string, laid: Laid): Held | undefined {
	if (laid.held.size > HELD_MOST) letGo(laid);
	return folderOf(path, laid);
}

/**
 * The folder `path` of the scratch, held open and made where none
 * stands, or nothing where it stays: a link or a file stands at it or
 * on the way to it, named once at the highest such, or it is gone by
 * its path and no longer stands where it was opened.
 */
function folderOf(path: string, laid: Laid): Held | undefined {
	if (laid.stays.has(path)) return undefined;
	const known = laid.held.get(path);
	if (known !== undefined) {
		return laid.byHeld || stillAt(known) ? known : moved(path, laid);
	}
	const above = folderOf(path.includes("/") ? dirname(path) : "", laid);
	const at = above === undefined ? undefined : standing(above, path, laid);
	if (at === undefined) laid.stays.add(path);
	else laid.held.set(path, at);
	return at;
}

/** The folder `path` in `above`, made if need be; nothing where it stays. */
function standing(above: Held, path: string, laid: Laid): Held | undefined {
	const name = basename(path);
	const at = nameIn(above, name, laid);
	const stood = lstatSync(at, { throwIfNoEntry: false });
	if (stood !== undefined && !stood.isDirectory()) {
		const why = stood.isSymbolicLink()
			? "a link stands in its way here"
			: "a file stands where its folder goes here";
		laid.stayed.push({ path: `${path}/`, why });
		return undefined;
	}
	if (stood === undefined) makeFolder(at);
	const held = heldAt(at, join(above.path, name), above);
	if (held === undefined) {
		laid.stayed.push({ path: `${path}/`, why: NOT_LOOKED_AT });
	}
	return held;
}

/** Makes the folder at `at`, unless another arrival made it since the look. */
function makeFolder(at: string): void {
	try {
		mkdirSync(at);
	} catch (error) {
		if (errnoOf(error) !== "EEXIST") throw error;
	}
}

/**
 * Lays the file `entry`, whose bytes are `body`, unless its folder
 * stays or what stands at its name is to be kept.
 */
function layFile(entry: TarEntry, body: Body, now: number, laid: Laid): void {
	const { path } = entry;
	const within = path.includes("/") ? dirname(path) : "";
	const folder = folderFor(within, laid);
	if (folder === undefined) return;
	const name = basename(path);
	const sure = laid.durable;
	const kept = whyKept(nameIn(folder, name, laid), entry, body, { now, sure });
	if (typeof kept === "string") {
		laid.stayed.push({ path, why: kept });
		return;
	}
	const modified = Math.min(entry.modified * 1000, now);
	if (!(kept || writeBeside({ folder, name, body, now, modified }, laid))) {
		moved(within, laid);
		return;
	}
	laid.files += 1;
	laid.bytes += body.size;
}

/**
 * Why what stands at `at` is kept, or whether it already holds what
 * comes: a link, a folder or what is neither is never written over,
 * and a plain file that differs stays where it was written later, or
 * where the one that comes is dated ahead of this clock.
 */
function whyKept(
	at: string,
	entry: TarEntry,
	body: Body,
	{ now, sure }: { readonly now: number; readonly sure: boolean },
): string | boolean {
	const stood = lstatSync(at, { throwIfNoEntry: false });
	if (stood === undefined) return false;
	if (stood.isSymbolicLink()) return "a link stands at its name here";
	if (stood.isDirectory()) return "a folder stands at its name here";
	if (!stood.isFile()) return `what stands at its name here is ${WHY.other}`;
	if (stood.size === body.size && holds(at, body, sure)) return true;
	const comes = entry.modified * 1000;
	if (comes > now) return WHY.ahead;
	return stood.mtimeMs > comes ? WHY.newer : false;
}

/**
 * Whether the plain file at `at` holds the bytes of `body`, read
 * through no link and waiting on no pipe, whatever was put there
 * since the look; one that does is flushed where `sure` is set.
 */
function holds(at: string, body: Body, sure: boolean): boolean {
	let file: number;
	try {
		file = openSync(at, READ_AS_FILE);
	} catch {
		return false;
	}
	try {
		const stood = fstatSync(file);
		if (!stood.isFile() || stood.size !== body.size) return false;
		const here = Buffer.alloc(Math.min(body.size, READ_AT_ONCE));
		let at = 0;
		for (const comes of piecesOf(body)) {
			const stands = here.subarray(0, comes.length);
			const got = readSync(file, stands, 0, comes.length, at);
			if (got !== comes.length || !stands.equals(comes)) return false;
			at += got;
		}
		if (sure) fsyncSync(file);
		return true;
	} finally {
		closeSync(file);
	}
}

/** A file to write beside its name: where, what, and its times. */
interface Writing {
	readonly folder: Held;
	readonly name: string;
	readonly body: Body;
	readonly now: number;
	readonly modified: number;
}

/**
 * Writes `body` under a name beside its own and renames it there, so
 * a laying that is killed leaves no half of a file under its name,
 * and one whose write fails leaves none beside it. Answers false,
 * nothing renamed, where its folder is gone by path and no longer
 * stands where it was opened.
 */
function writeBeside(writing: Writing, laid: Laid): boolean {
	const { folder, name, body, now, modified } = writing;
	const beside = nameIn(folder, `${name}.laying-${randomUUID()}`, laid);
	const file = openSync(beside, WRITE_NEW, 0o666);
	try {
		for (const piece of piecesOf(body)) {
			for (let wrote = 0; wrote < piece.length; ) {
				wrote += writeSync(file, piece, wrote);
			}
		}
		futimesSync(file, now / 1000, modified / 1000);
		// Dated ahead, it is never laid over (WHY.ahead), so never left short.
		if (laid.durable || modified === now) fsyncSync(file);
	} catch (error) {
		rmSync(beside, { force: true });
		throw error;
	} finally {
		closeSync(file);
	}
	if (!(laid.byHeld || stillAt(folder))) return false;
	renameSync(beside, nameIn(folder, name, laid));
	return true;
}
