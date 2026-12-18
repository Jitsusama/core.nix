/**
 * Packs a scratch past one archive's bounds whole, in parts, where
 * its carry may.
 *
 * A carry packs its quest's scratch into one archive first, as it
 * always has (scratch-packed.ts), and most go whole in it. Where
 * something stayed for its size and the carry may pack parts, the
 * scratch is walked again by the same rules on bounds no scratch on
 * record reaches, and what goes is written as parts (scratch-parts.ts)
 * under `bulk/<this machine>/` right in the scratch: each a tar closed
 * at a part's bounds, a file larger than a part alone in one, the
 * session's list first and what it keeps last, as one archive has
 * them. The done file then names the parts, each with its bytes and
 * their SHA-256, and no archive; the one written first is taken away.
 *
 * A carry may pack parts only on two words, each its owner's alone
 * ({@link laysFor}): its node's, in the order to carry, that its
 * road for large files reaches the machine the session lands on; and
 * that machine's harness's, in what its arrival takes, that it lays a
 * scratch that came in parts, and lays them once they land after its
 * session started, as a node sends them (arrival-takes.ts). With
 * either missing the one archive goes as before and what is past it
 * stays, named.
 *
 * The parts are a second copy of what goes, on the disk the session
 * leaves, until the node has sent them. So before a byte is written
 * the disk is read as `df` reads it, and no part is written that
 * would take it past {@link DISK_MOST} hundredths, the line no
 * machine's disk is let cross. Where parts can't go (the disk, more
 * parts than a done file names, a link where their folder is to lie,
 * a part that can't be written) the one archive stands as it was
 * packed and its done file says why under `partsNot`.
 *
 * One archive goes gzipped (scratch-gzipped.ts) on a third word,
 * the harness's of the machine the session lands on that its
 * arrival unzips one: the archive is gzipped beside itself where it
 * was packed, the plain one taken away, and its done file names the
 * gzipped file. Where it can't be gzipped the plain one goes as it
 * was packed, which every machine lays. Parts go as they were
 * written.
 *
 * A file is read as one archive reads it, through no link and asked
 * where it lies, but a piece at a time, and its header says the size
 * it had when it was opened: one longer by the time it is read goes
 * as it was, and one shorter is taken back out of its part and stays,
 * named. A part's sum is counted as it is written.
 */

import { createHash, type Hash } from "node:crypto";
import { constants } from "node:fs";
import {
	type FileHandle,
	lstat,
	mkdir,
	open,
	readdir,
	readlink,
	realpath,
	rm,
	statfs,
} from "node:fs/promises";
import { join } from "node:path";
import { count } from "../../ui/count.ts";
import { errnoOf } from "../files/errno.ts";
import {
	scratchAheadSaid,
	scratchGzippedSaid,
	scratchHiddenNamesSaid,
	scratchPartsAwaitedSaid,
	scratchPartsSaid,
} from "./arrival-takes.ts";
import { messageOf } from "./message.ts";
import type { Going as GoingTo } from "./room-takes.ts";
import { unread } from "./scratch-folders.ts";
import {
	type AlsoGoes,
	BOUNDS,
	type Bounds,
	BULK,
	packedSaid,
	type Stayed,
	type StayedSaid,
	type StayedWeighed,
	WHY,
} from "./scratch-goes.ts";
import { blocksOf, type Going, saidAt, sizeOf } from "./scratch-going.ts";
import { gzipFile, gzippedNameOf } from "./scratch-gzipped.ts";
import {
	liesAt,
	packedBeside,
	planned,
	READ_AS_FILE,
	type ScratchPacked,
	scratchArchiveOf,
} from "./scratch-packed.ts";
import {
	PART_BOUNDS,
	PARTS_MOST,
	type Part,
	partsFolderOf,
	scratchPartOf,
} from "./scratch-parts.ts";
import { WEIGHED_FOR_MS, WEIGHED_MOST } from "./scratch-tagged.ts";
import { BLOCK, endOfArchive, headerOf, paddingAfter } from "./scratch-tar.ts";

/** What the machine a carry goes to lays of its scratch. */
export interface Lays extends AlsoGoes {
	/**
	 * The machine the carry leaves, by name, where it may pack its
	 * scratch in parts; left out, or nothing, where it may not.
	 */
	readonly parts?: string | undefined;
	/** Whether it unzips an archive that crossed gzipped. */
	readonly gzipped?: boolean | undefined;
	/**
	 * The pass ahead its scratch follows, where one stands at the
	 * machine it goes to and that machine places one
	 * (scratch-ahead-packed.ts): the machine it leaves and the one it
	 * goes to, by name, and the pass's number.
	 */
	readonly ahead?: AheadStands | undefined;
}

/** A pass ahead that stands at the machine a carry goes to. */
export interface AheadStands {
	/** The machine the carry leaves. */
	readonly from: string;
	/** The machine it goes to, where the pass stands. */
	readonly to: string;
	/** The number of the pass that stands there whole. */
	readonly pass: number;
}

/** What of a carry the packing of its scratch reads. */
interface Leaving extends Lays {
	readonly scratch?: string | undefined;
	readonly session: { readonly id: string };
}

/** A done file's word of a scratch that went in one archive, or none. */
interface InOne extends ScratchPacked {
	/** Why it went in no parts, where its carry might have packed some. */
	readonly partsNot?: string;
	/** Why it crossed plain, where the machine it leaves for unzips one. */
	readonly gzippedNot?: string;
}

/** A done file's word of a scratch that went in parts. */
interface InParts extends StayedSaid, StayedWeighed {
	readonly files: number;
	readonly bytes: number;
	readonly parts: readonly Part[];
}

/** A disk as `df` reads it: the bytes in use, and those still to write. */
interface Disk {
	readonly used: number;
	readonly free: number;
}

/** What the packing is held to; a test names its own. */
export interface Limits {
	/** The one archive's bounds. */
	readonly one: Bounds;
	/** The bounds a scratch that goes in parts is walked on. */
	readonly wide: Bounds;
	/** What a part is closed at. */
	readonly part: { readonly bytes: number; readonly entries: number };
	/** The most parts a done file names. */
	readonly most: number;
	/** Reads the disk a folder lies on. */
	readonly disk: (folder: string) => Promise<Disk>;
}

/**
 * The bounds a scratch that goes in parts is walked on: every file
 * a header can size (twelve octal digits, under 64 GiB), as many
 * entries as a walk weighs, and no bound on the bytes of all.
 */
export const WIDE: Bounds = {
	archiveBytes: Number.MAX_SAFE_INTEGER,
	fileBytes: 8 ** 12 - 1,
	entries: 500_000,
};

/** The hundredths of the disk a session leaves that parts may take it to. */
const DISK_MOST = 70;

/** How many bytes of a file are read at once. */
const READ_AT_ONCE = 1024 * 1024;

/** The two blocks a part ends with. */
const END = 2 * BLOCK;

/** The mode the parts' folders are made with: setgid, their group writing. */
const FOLDER_MODE = 0o2770;

/** The mode a part is made with: its owner's to write, its group's to read. */
const PART_MODE = 0o640;

/** How a part is made: new, and through no link. */
const NEW_FILE =
	constants.O_WRONLY |
	constants.O_CREAT |
	constants.O_EXCL |
	constants.O_NOFOLLOW;

/** How a folder is opened to set its mode: itself, through no link. */
const AS_FOLDER =
	constants.O_RDONLY | constants.O_DIRECTORY | constants.O_NOFOLLOW;

/** What a part's name ends with, after its number. */
const PART_ENDS = ".tar";

/** Why a file stays that ended before the size it was opened at. */
const SHORTENED = "it was shortened while it was packed";

/** What a carry's packing is held to. */
export const LIMITS: Limits = {
	one: BOUNDS,
	wide: WIDE,
	part: PART_BOUNDS,
	most: PARTS_MOST,
	disk: diskAt,
};

/**
 * What the carry `going` names may pack of its scratch, as fields to
 * spread. In parts: the machine it leaves, `machine`, where its
 * node's order says its bulk road reaches the machine it goes to
 * and that machine's own word says its arrival lays parts, and lays
 * them once they land after its session started: a node sends them
 * behind the session, so a landing that reads its parts only as it
 * comes on would call each one missing. A hidden name below the
 * top: where that machine's own word says its arrival lays one. Its
 * one archive gzipped: where that word says its arrival unzips one.
 * After a pass ahead: where its node's order numbers the pass that
 * stands at that machine and the machine's own word says its
 * arrival places one. No word stands in for another.
 */
export function laysFor(going: GoingTo, machine: string): Lays {
	const lays =
		scratchPartsSaid(going.takes) && scratchPartsAwaitedSaid(going.takes);
	const { to, ahead: pass } = going;
	const places = pass !== undefined && scratchAheadSaid(going.takes);
	return {
		...(going.bulk === true && lays ? { parts: machine } : {}),
		...(places ? { ahead: { from: machine, to, pass } } : {}),
		...(scratchHiddenNamesSaid(going.takes) ? { hiddenGoes: true } : {}),
		...(scratchGzippedSaid(going.takes) ? { gzipped: true } : {}),
	};
}

/**
 * Each name the archive of `session`'s scratch may stand under
 * beside a done file: its own, and the one it crosses gzipped
 * under. A carry that places either takes the other away.
 */
export function archivesOf(session: string): string[] {
	const plain = scratchArchiveOf(session);
	return [plain, gzippedNameOf(plain)];
}

/**
 * Packs the carry's scratch into the staging folder `into`, less the
 * trees that `went` and naming those `left` (scratch-packed.ts's
 * `packedBeside`): in one archive, or, where something stayed for
 * its size and the carry may pack parts, whole in parts under the
 * scratch, with nothing to place. What its done file says of it, and
 * the archive's name where one is to be placed: the name it crosses
 * gzipped under, where the carry may gzip it. One that gzips no
 * smaller, or whose gzipping fails, goes plain, and its done file
 * says why under `gzippedNot`.
 */
export async function packedWhole(
	carrying: Leaving,
	into: string,
	trees: readonly [readonly string[], readonly string[]],
	limits: Partial<Limits> = {},
): Promise<
	| { readonly said: InOne | InParts; readonly placed: readonly string[] }
	| undefined
> {
	const packed = await packedPlain(carrying, into, trees, limits);
	const [name] = packed?.placed ?? [];
	if (packed === undefined || name === undefined || !carrying.gzipped) {
		return packed;
	}
	const crosses = gzippedNameOf(name);
	// It goes as it was packed: plain, which every machine lays.
	const plain = async (gzippedNot: string) => {
		await rm(join(into, crosses), { force: true }).catch(() => undefined);
		return { ...packed, said: { ...packed.said, gzippedNot } };
	};
	try {
		const wrote = await gzipFile(join(into, name), join(into, crosses));
		// No smaller, it would cross no sooner and be unzipped for nothing.
		if (wrote >= (await lstat(join(into, name))).size) {
			return plain("it gzips no smaller");
		}
	} catch (error) {
		return plain(`its gzipping failed: ${messageOf(error)}`);
	}
	// Unplaced, the plain one goes with the folder it was packed in.
	await rm(join(into, name), { force: true }).catch(() => undefined);
	return { said: { ...packed.said, file: crosses }, placed: [crosses] };
}

/** Packs as {@link packedWhole} does, every archive plain. */
async function packedPlain(
	carrying: Leaving,
	into: string,
	[went, left]: readonly [readonly string[], readonly string[]],
	limits: Partial<Limits> = {},
): Promise<
	| { readonly said: InOne | InParts; readonly placed: readonly string[] }
	| undefined
> {
	const held = { ...LIMITS, ...limits };
	const { scratch, parts: machine } = carrying;
	const session = carrying.session.id;
	const { hiddenGoes } = carrying;
	const lays = { bounds: held.one, hiddenGoes };
	const one = await packedBeside(scratch, into, session, went, left, lays);
	if (scratch === undefined || machine === undefined) return one;
	if (one === undefined || !stayedForSize(one.said, held.one)) return one;
	const walk = { scratch, into: "", name: "", taken: went, left };
	const packing = { ...walk, hiddenGoes };
	const weigh = { left: WEIGHED_MOST, until: Date.now() + WEIGHED_FOR_MS };
	const plan = await planned(packing, held.wide, weigh);
	if (plan === undefined || fitsOne(plan.within, held.one)) return one;
	const folder = partsFolderOf(scratch, machine);
	const names = { folder, session, machine };
	const split = splitOf(plan.within, held.part);
	let wrote: Wrote | string;
	try {
		wrote =
			(await whyNoParts(scratch, machine, split, held)) ??
			(await written(names, plan, scratch, held));
	} catch (error) {
		await ownTakenOut(names).catch(() => undefined);
		wrote = `its parts couldn't be written (${messageOf(error)})`;
	}
	if (typeof wrote === "string") {
		return { ...one, said: { ...one.said, partsNot: wrote } };
	}
	await rm(join(into, scratchArchiveOf(session)), { force: true });
	return { said: { ...wrote, ...packedSaid(plan.stayed) }, placed: [] };
}

/**
 * Whether anything `said` names stayed for its size, by the bounds
 * the archive was held to; where it names only some, as if one did.
 */
function stayedForSize(said: ScratchPacked, bounds: Bounds): boolean {
	const sized = [
		WHY.large(bounds),
		WHY.pastBytes(bounds),
		WHY.pastEntries(bounds),
	];
	return (
		said.more !== undefined ||
		said.stayed.some(({ why }) => sized.includes(why))
	);
}

/** Whether `going` is within one archive's bounds, so it went in it. */
function fitsOne(going: readonly Going[], bounds: Bounds): boolean {
	const bytes = going.reduce((sum, one) => sum + blocksOf(one), END);
	return (
		going.length <= bounds.entries &&
		bytes <= bounds.archiveBytes &&
		going.every((one) => one.size <= bounds.fileBytes)
	);
}

/**
 * `going` in its order, cut into parts: one is closed at its entries,
 * or before the entry that would take it past its bytes, so a file
 * larger than a part lies alone in one.
 */
export function splitOf(
	going: readonly Going[],
	part: Limits["part"],
): Going[][] {
	const parts: Going[][] = [];
	let bytes = END;
	for (const one of going) {
		const last = parts.at(-1);
		const takes = blocksOf(one);
		if (
			last === undefined ||
			last.length >= part.entries ||
			bytes + takes > part.bytes
		) {
			parts.push([one]);
			bytes = END + takes;
		} else {
			last.push(one);
			bytes += takes;
		}
	}
	return parts;
}

/**
 * Why the scratch goes in no parts, asked before one is written:
 * more of them than a done file names, a disk they would take past
 * its line, or a link where their folder is to lie. Makes the
 * folder where nothing refuses.
 */
export async function whyNoParts(
	scratch: string,
	machine: string,
	split: readonly (readonly Going[])[],
	held: Limits,
): Promise<string | undefined> {
	if (split.length > held.most) {
		return `it would go in ${count(split.length, "part")}, and a carry writes ${held.most} at most`;
	}
	const bytes = split.flat().reduce((sum, one) => sum + blocksOf(one), 0);
	const need = bytes + split.length * END;
	const { used, free } = await held.disk(scratch);
	if ((used + need) * 100 > DISK_MOST * (used + free)) {
		return `its ${count(split.length, "part")}, ${need} bytes in all, would take the disk it leaves past ${DISK_MOST} hundredths`;
	}
	for (const named of [BULK, `${BULK}/${machine}`]) {
		const path = join(scratch, ...named.split("/"));
		const stood = await lstat(path).catch(() => undefined);
		if (stood === undefined) {
			await mkdir(path, { mode: FOLDER_MODE });
			// The umask narrowed it, so it is set on the folder held open.
			const made = await open(path, AS_FOLDER);
			await made.chmod(FOLDER_MODE).finally(() => made.close());
		} else if (!stood.isDirectory()) {
			return `the folder its parts go in, ${named}, is a link or no folder`;
		}
	}
	return undefined;
}

/** The disk `folder` lies on, as `df` reads it for this account. */
async function diskAt(folder: string): Promise<Disk> {
	const { bsize, blocks, bfree, bavail } = await statfs(folder);
	return { used: (blocks - bfree) * bsize, free: bavail * bsize };
}

/** Where a session's parts lie, and whose they are. */
export interface Names {
	readonly folder: string;
	readonly session: string;
	/** The machine left, which the folder is named for. */
	readonly machine: string;
	/** The name of part `n`, where they are named as no carry's are. */
	readonly part?: (n: number) => string;
}

/** Takes out each part of the session's own that lies in its folder. */
async function ownTakenOut({ folder, session }: Names): Promise<void> {
	const opens = `${session}.scratch.`;
	for (const name of await readdir(folder)) {
		if (!name.startsWith(opens) || !name.endsWith(PART_ENDS)) continue;
		const n = name.slice(opens.length, -PART_ENDS.length);
		if (/^[0-9]+$/.test(n)) await rm(join(folder, name), { force: true });
	}
}

/** What was written of a scratch in parts. */
export interface Wrote {
	readonly files: number;
	readonly bytes: number;
	readonly parts: readonly Part[];
}

/** A part being written: where the next byte goes, and the sum so far. */
interface Writing {
	readonly handle: FileHandle;
	bytes: number;
	hash: Hash;
}

/** A part that couldn't be written, which ends the packing in parts. */
class Unwritten extends Error {}

/**
 * Writes what `plan` says goes as the session's parts, an earlier
 * carry's taken out first, naming in `plan.stayed` each file that
 * can't be read or isn't what the walk found. Parts named as no
 * carry's are, a pass ahead's, leave a carry's where they lie: a
 * carry ordered while a pass still packs writes its own meanwhile,
 * which its done file names.
 */
export async function written(
	names: Names,
	plan: { readonly within: readonly Going[]; readonly stayed: Stayed[] },
	scratch: string,
	held: Limits,
): Promise<Wrote> {
	if (names.part === undefined) await ownTakenOut(names);
	const root = await realpath(scratch);
	// By the disk's own name for it, which a part is asked of as it opens.
	const folder = join(root, BULK, names.machine);
	const parts: Part[] = [];
	let files = 0;
	let bytes = 0;
	for (const going of splitOf(plan.within, held.part)) {
		const n = parts.length + 1;
		const file = names.part?.(n) ?? scratchPartOf(names.session, n);
		const part = await opened(join(folder, file));
		try {
			for (const one of going) {
				const took = await added(part, one, root, held.wide);
				if (typeof took === "string") {
					plan.stayed.push({ path: saidAt(one), why: took, ...sizeOf(one) });
				} else if (!one.folder) {
					files += 1;
					bytes += took;
				}
			}
			await put(part, endOfArchive());
		} finally {
			await part.handle.close();
		}
		parts.push({ file, bytes: part.bytes, sha256: part.hash.digest("hex") });
	}
	return { files, bytes, parts };
}

/**
 * The part made new at `path`, the disk's own name for where it is
 * to lie: one a link led elsewhere is taken out and ends the packing.
 */
async function opened(path: string): Promise<Writing> {
	const handle = await open(path, NEW_FILE, PART_MODE);
	const lies = await readlink(`/proc/self/fd/${handle.fd}`)
		.catch(() => realpath(path))
		.catch(() => undefined);
	if (lies !== path) {
		await handle.close();
		await rm(path, { force: true });
		throw new Unwritten("the folder they go in is not the scratch's own");
	}
	return { handle, bytes: 0, hash: createHash("sha256") };
}

/** Writes `bytes` at the end of `part`, counting them into its sum. */
async function put(part: Writing, bytes: Buffer): Promise<void> {
	try {
		for (let at = 0; at < bytes.length; ) {
			const { bytesWritten } = await part.handle.write(
				bytes,
				at,
				bytes.length - at,
				part.bytes + at,
			);
			at += bytesWritten;
		}
	} catch (error) {
		throw new Unwritten(messageOf(error));
	}
	part.hash.update(bytes);
	part.bytes += bytes.length;
}

/**
 * Adds `one` to `part`: answers a file's bytes, none for a folder,
 * or why it stays, with nothing of it left in the part.
 */
async function added(
	part: Writing,
	one: Going,
	root: string,
	wide: Bounds,
): Promise<number | string> {
	const before = { bytes: part.bytes, hash: part.hash.copy() };
	let took: number | string;
	try {
		took =
			one.folder || one.list
				? await addedHeld(part, one)
				: await addedFile(part, one, root, wide);
	} catch (error) {
		if (error instanceof Unwritten) throw error;
		took = errnoOf(error) === "ELOOP" ? WHY.link : unread(error);
	}
	if (typeof took === "string" && part.bytes !== before.bytes) {
		await part.handle.truncate(before.bytes).catch((error) => {
			throw new Unwritten(messageOf(error));
		});
		part.bytes = before.bytes;
		part.hash = before.hash;
	}
	return took;
}

/** Adds a folder, or the session's list as the walk read it. */
async function addedHeld(part: Writing, one: Going): Promise<number | string> {
	const held = one.list ?? Buffer.alloc(0);
	const header = headerOf({ ...one, size: held.length });
	if (header === undefined) return WHY.longPath;
	await put(part, header);
	await put(part, held);
	await put(part, Buffer.alloc(paddingAfter(held.length)));
	return held.length;
}

/** Adds the file `one`, read a piece at a time at the size it opens with. */
async function addedFile(
	part: Writing,
	one: Going,
	root: string,
	wide: Bounds,
): Promise<number | string> {
	const from = await open(one.at, READ_AS_FILE);
	try {
		if (!(await liesAt(from, one, root))) return WHY.moved;
		const stood = await from.stat();
		if (!stood.isFile()) return WHY.other;
		if (stood.size > wide.fileBytes) return WHY.large(wide);
		const header = headerOf({ ...one, size: stood.size });
		if (header === undefined) return WHY.longPath;
		await put(part, header);
		const piece = Buffer.alloc(Math.min(stood.size, READ_AT_ONCE));
		for (let at = 0; at < stood.size; ) {
			const want = Math.min(piece.length, stood.size - at);
			const { bytesRead } = await from.read(piece, 0, want, at);
			if (bytesRead === 0) return SHORTENED;
			await put(part, piece.subarray(0, bytesRead));
			at += bytesRead;
		}
		await put(part, Buffer.alloc(paddingAfter(stood.size)));
		return stood.size;
	} finally {
		await from.close();
	}
}
