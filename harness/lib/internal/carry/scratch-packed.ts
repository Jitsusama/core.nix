/**
 * Packs a quest's scratch into the one archive a carry takes of it,
 * and says what stayed.
 *
 * The session that leaves asks this once its jobs are stopped, so no
 * command of its own still writes there. The scratch is walked by
 * what each entry is on the disk, never through a link, and each file
 * is opened so that a link put in its place since is refused. What
 * goes and what stays is scratch-goes.ts's to say; this file holds to
 * its bounds in the order they bite:
 *
 * - an entry right in the scratch that would take the archive past
 *   its count of entries stays whole, and the walk of it ends there,
 *   so a folder of a million files costs no more than the bound;
 * - past the archive's bytes the largest files stay, the largest
 *   first, so the many small ones a session wrote by hand go.
 *
 * A file is read whole before its header is written, since a file a
 * command of another session still writes may be longer by then, and
 * a header that says other than what follows it reads as a broken
 * archive where it lands. The archive is written off the caller's
 * thread, which a host shares between its conversations.
 */

import { constants, type Dirent } from "node:fs";
import { type FileHandle, lstat, open, readdir, rm } from "node:fs/promises";
import { join } from "node:path";
import { errnoOf } from "../files/errno.ts";
import { messageOf } from "./message.ts";
import {
	BOUNDS,
	type Bounds,
	isHarnessOwn,
	isKeptAs,
	type Stayed,
	type StayedSaid,
	saidOf,
	staysByName,
	WHY,
} from "./scratch-goes.ts";
import {
	BLOCK,
	endOfArchive,
	fitsHeader,
	headerOf,
	paddingAfter,
} from "./scratch-tar.ts";

/** A done file's word of the scratch its carry packed. */
export interface ScratchPacked extends StayedSaid {
	/** The archive's name, beside the done file. */
	readonly file: string;
	/** How many files it holds, and their bytes. */
	readonly files: number;
	readonly bytes: number;
}

/** What packing a scratch needs. */
export interface Packing {
	/** The quest's scratch folder. */
	readonly scratch: string;
	/** The folder the archive is written in. */
	readonly into: string;
	/** The archive's name there. */
	readonly name: string;
	/** The trees the carry takes, which go by their own road. */
	readonly taken: readonly string[];
	/** The bounds it is held to; {@link BOUNDS} unless a test names its own. */
	readonly bounds?: Bounds;
}

/** The name of the archive of `session`'s scratch, beside its done file. */
export function scratchArchiveOf(session: string): string {
	return `${session}.scratch.tar`;
}

/**
 * Packs the scratch at `scratch` for `session`'s carry into the
 * staging folder `into`, less the trees at `taken`: what its done
 * file says of it, and the archive's name where one was written, for
 * the carry to place. Nothing where no scratch was named or it held
 * nothing.
 */
export async function packedBeside(
	scratch: string | undefined,
	into: string,
	session: string,
	taken: readonly string[],
): Promise<
	| { readonly said: ScratchPacked; readonly placed: readonly string[] }
	| undefined
> {
	if (scratch === undefined) return undefined;
	const name = scratchArchiveOf(session);
	const said = await packScratch({ scratch, into, name, taken });
	if (said === undefined) return undefined;
	const wrote = await lstat(join(into, name)).catch(() => undefined);
	return { said, placed: wrote === undefined ? [] : [name] };
}

/** One entry that goes, and where it lies on the disk. */
interface Going {
	readonly path: string;
	readonly at: string;
	readonly folder: boolean;
	readonly size: number;
	readonly modified: number;
}

/** The quest's temporary folder, and the cache the harness keeps in it. */
const TMP = "tmp";
const TMP_CACHE = "jiti";

/** How a file is opened: no link followed, no pipe waited on. */
const READ_AS_FILE =
	constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK;

/**
 * Packs the scratch into its archive and answers what a done file
 * says of it; nothing where the scratch isn't a folder there, or
 * holds nothing that goes or stays. Where the archive can't be
 * written it is taken away and the answer names it with nothing in
 * it and why, so the machine it lands on says it wasn't laid.
 */
export async function packScratch(
	packing: Packing,
): Promise<ScratchPacked | undefined> {
	const bounds = packing.bounds ?? BOUNDS;
	const plan = await planned(packing, bounds);
	if (plan === undefined) return undefined;
	const { within, stayed } = plan;
	if (within.length === 0 && stayed.length === 0) return undefined;
	const file = join(packing.into, packing.name);
	try {
		const wrote = await written(file, within, stayed, bounds);
		return { file: packing.name, ...wrote, ...saidOf(stayed) };
	} catch (error) {
		await rm(file, { force: true });
		const why = `the archive couldn't be written (${messageOf(error)})`;
		return {
			file: packing.name,
			files: 0,
			bytes: 0,
			...saidOf([{ path: "./", why }]),
		};
	}
}

/**
 * What of the scratch at `scratch` stays when a carry packs it, less
 * the trees at `taken`, as far as a walk tells: a file that can't be
 * read as it is packed is named only then. Nothing where the scratch
 * is no folder there. A session is told of these before it goes
 * (stays-scratch.ts).
 */
export async function staysOf(
	scratch: string,
	taken: readonly string[],
): Promise<readonly Stayed[] | undefined> {
	const plan = await planned({ scratch, taken, into: "", name: "" }, BOUNDS);
	return plan?.stayed;
}

/**
 * Walks the scratch: what goes within the bounds, and what stays;
 * nothing where the scratch is no folder there.
 */
async function planned(
	packing: Packing,
	bounds: Bounds,
): Promise<
	{ readonly within: readonly Going[]; readonly stayed: Stayed[] } | undefined
> {
	const top = await entriesOf(packing.scratch).catch(unread);
	if (top === undefined) return undefined;
	if (typeof top === "string") {
		return { within: [], stayed: [{ path: "./", why: top }] };
	}
	const stayed: Stayed[] = [];
	const going: Going[] = [];
	for (const entry of top) {
		if (isHarnessOwn(entry.name)) {
			if (!isKeptAs(entry.name, entry.isDirectory())) {
				stayed.push({ path: named(entry.name, entry), why: WHY.kept });
			}
			continue;
		}
		if (await isIdleTmp(packing.scratch, entry)) continue;
		const own: Going[] = [];
		const room = bounds.entries - going.length;
		const fits = await walked(
			packing,
			entry,
			"",
			{ own, stayed, room },
			bounds,
		);
		if (fits) going.push(...own);
		else
			stayed.push({
				path: named(entry.name, entry),
				why: WHY.pastEntries(bounds),
			});
	}
	return { within: withinBytes(going, stayed, bounds), stayed };
}

/**
 * Whether `entry` right in the scratch is the quest's temporary
 * folder holding nothing but the cache the harness compiles into:
 * every loaded quest has one, so it is named as staying only where a
 * command wrote there.
 */
async function isIdleTmp(scratch: string, entry: Dirent): Promise<boolean> {
	if (entry.name !== TMP || !entry.isDirectory()) return false;
	const held = await readdir(join(scratch, TMP)).catch(() => undefined);
	return held?.every((name) => name === TMP_CACHE) ?? false;
}

/** The entries of `folder` by name, or nothing where it is no folder. */
async function entriesOf(folder: string): Promise<Dirent[] | undefined> {
	try {
		const at = await lstat(folder);
		if (!at.isDirectory()) return undefined;
		const entries = await readdir(folder, { withFileTypes: true });
		return entries.sort((a, b) => (a.name < b.name ? -1 : 1));
	} catch (error) {
		if (errnoOf(error) === "ENOENT") return undefined;
		throw error;
	}
}

/** `path` as a record names it: a folder's ends `/`. */
function named(path: string, entry: Dirent): string {
	return entry.isDirectory() ? `${path}/` : path;
}

/** What a walk gathers: what goes, what stays, and its room in entries. */
interface Walk {
	readonly own: Going[];
	readonly stayed: Stayed[];
	readonly room: number;
}

/**
 * Walks `entry` of the folder `under` (none: the scratch itself),
 * gathering what goes of it and naming what stays; answers false,
 * the walk ended, once it would take more entries than there is room
 * for.
 */
async function walked(
	packing: Packing,
	entry: Dirent,
	under: string,
	walk: Walk,
	bounds: Bounds,
): Promise<boolean> {
	const path = under === "" ? entry.name : `${under}/${entry.name}`;
	const at = join(packing.scratch, ...path.split("/"));
	if (packing.taken.includes(at)) return true;
	const why =
		staysByName(entry.name, under === "") ??
		(await staysAs(entry, at, path, bounds));
	if (typeof why === "string") {
		walk.stayed.push({ path: named(path, entry), why });
		return true;
	}
	if (walk.own.length >= walk.room) return false;
	const inside = entry.isDirectory()
		? await entriesOf(at).catch(unread)
		: undefined;
	if (typeof inside === "string") {
		walk.stayed.push({ path: named(path, entry), why: inside });
		return true;
	}
	walk.own.push({ path, at, folder: entry.isDirectory(), ...why });
	for (const inner of inside ?? []) {
		if (!(await walked(packing, inner, path, walk, bounds))) return false;
	}
	return true;
}

/**
 * Why `entry` at `at` stays by what it is, or its size and time where
 * it goes.
 */
async function staysAs(
	entry: Dirent,
	at: string,
	path: string,
	bounds: Bounds,
): Promise<string | { readonly size: number; readonly modified: number }> {
	if (entry.isSymbolicLink()) return WHY.link;
	if (!entry.isDirectory() && !entry.isFile()) return WHY.other;
	if (!fitsHeader(path, entry.isDirectory())) return WHY.longPath;
	try {
		if (entry.isDirectory()) {
			const inside = await lstat(join(at, ".git")).catch(() => undefined);
			if (inside !== undefined) return WHY.checkout;
		}
		const stood = await lstat(at);
		if (entry.isFile() && stood.size > bounds.fileBytes)
			return WHY.large(bounds);
		return {
			size: entry.isFile() ? stood.size : 0,
			modified: Math.floor(stood.mtimeMs / 1000),
		};
	} catch (error) {
		return unread(error);
	}
}

/** Why a file or folder that couldn't be read stays. */
function unread(error: unknown): string {
	return `it couldn't be read (${errnoOf(error) ?? messageOf(error)})`;
}

/** The bytes `going` takes of an archive: its header, and a file's blocks. */
function blocksOf(going: Going): number {
	return BLOCK + going.size + paddingAfter(going.size);
}

/**
 * `going` less its largest files, the largest first, until what is
 * left fits the archive's bytes; each left out is named in `stayed`.
 */
function withinBytes(
	going: readonly Going[],
	stayed: Stayed[],
	bounds: Bounds,
): Going[] {
	let total = going.reduce((sum, one) => sum + blocksOf(one), 2 * BLOCK);
	const largest = going
		.filter((one) => !one.folder)
		.sort((a, b) => b.size - a.size);
	const out = new Set<Going>();
	for (const one of largest) {
		if (total <= bounds.archiveBytes) break;
		out.add(one);
		total -= blocksOf(one);
		stayed.push({ path: one.path, why: WHY.pastBytes(bounds) });
	}
	return going.filter((one) => !out.has(one));
}

/**
 * Writes `going` as the archive at `file`, which must not stand yet,
 * naming in `stayed` each file that can't be read or outgrew a bound
 * since it was walked; answers the files written and their bytes.
 */
async function written(
	file: string,
	going: readonly Going[],
	stayed: Stayed[],
	bounds: Bounds,
): Promise<{ readonly files: number; readonly bytes: number }> {
	const archive = await open(file, "wx", 0o600);
	let files = 0;
	let bytes = 0;
	let size = 2 * BLOCK;
	try {
		for (const one of going) {
			const held = one.folder ? Buffer.alloc(0) : await heldIn(one, bounds);
			if (typeof held === "string") {
				stayed.push({ path: one.path, why: held });
				continue;
			}
			const takes = BLOCK + held.length + paddingAfter(held.length);
			const header = headerOf({ ...one, size: held.length });
			if (header === undefined || size + takes > bounds.archiveBytes) {
				stayed.push({ path: one.path, why: WHY.pastBytes(bounds) });
				continue;
			}
			await archive.write(header);
			if (one.folder) {
				size += takes;
				continue;
			}
			await archive.write(held);
			await archive.write(Buffer.alloc(paddingAfter(held.length)));
			size += takes;
			files += 1;
			bytes += held.length;
		}
		await archive.write(endOfArchive());
	} finally {
		await archive.close();
	}
	return { files, bytes };
}

/** The bytes of the file `one`, or why it stays. */
async function heldIn(one: Going, bounds: Bounds): Promise<Buffer | string> {
	let handle: FileHandle | undefined;
	try {
		handle = await open(one.at, READ_AS_FILE);
		const stood = await handle.stat();
		if (!stood.isFile()) return WHY.other;
		if (stood.size > bounds.fileBytes) return WHY.large(bounds);
		const held = await handle.readFile();
		return held.length > bounds.fileBytes ? WHY.large(bounds) : held;
	} catch (error) {
		return errnoOf(error) === "ELOOP" ? WHY.link : unread(error);
	} finally {
		await handle?.close();
	}
}
