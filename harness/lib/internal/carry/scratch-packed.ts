/**
 * Packs a quest's scratch into the one archive a carry takes of it,
 * and says what stayed.
 *
 * The session that leaves asks this once its jobs are stopped, so no
 * command of its own still writes there. A fenced command of another
 * session of the quest still may, and a carry reads as the account,
 * so the scratch is walked by what each entry is on the disk, never
 * through a link, each file is opened so that a link put in its
 * place since is refused, and a file opened is asked where it lies:
 * one reached through a link put where a folder on its way stood
 * since the walk stays. What goes and what stays is scratch-goes.ts's
 * to say; this file holds to its bounds in the order they bite:
 *
 * - an entry right in the scratch that would take the archive past
 *   its count of entries stays whole, named alone, and the walk of
 *   it ends at the first entry past the count; each folder met is
 *   listed whole, and an entry that stays counts for nothing;
 * - past the archive's bytes the largest files stay, the largest
 *   first, so the many small ones a session wrote by hand go.
 *
 * A file is read whole before its header is written, since a file a
 * command of another session still writes may be longer by then, and
 * a header that says other than what follows it reads as a broken
 * archive where it lands. The archive is written off the caller's
 * thread, which a host shares between its conversations.
 *
 * A session is told its scratch is under the cache, and on a machine
 * whose scratches lie under another root what it wrote under the
 * cache lies in a folder of the quest's apart from the scratch. That
 * folder's entries go as the scratch's own do, by the same rules and
 * within the same bounds, and are laid in the scratch where they
 * land; what stays of it is named under the folder.
 */

import { constants, type Dirent } from "node:fs";
import {
	type FileHandle,
	lstat,
	open,
	readdir,
	readlink,
	realpath,
	rm,
} from "node:fs/promises";
import { basename, join, relative, sep } from "node:path";
import { errnoOf } from "../files/errno.ts";
import { cacheWorkspacesRoot } from "../quest/workspace/workspace-root.ts";
import { messageOf } from "./message.ts";
import { holdsOthers, WHY_OTHERS } from "./scratch-bulk.ts";
import {
	BOUNDS,
	type Bounds,
	isHarnessOwn,
	isKeptAs,
	isMadeAgain,
	isTmpCache,
	type Stayed,
	type StayedSaid,
	saidOf,
	staysByName,
	WHY,
} from "./scratch-goes.ts";
import {
	type Entry,
	KEEP_NAME,
	KEEPS_NONE,
	type Keep,
	keepIn,
	keptAt,
	NOT_THERE,
} from "./scratch-keep.ts";
import {
	bytesUnder,
	isTagged,
	WEIGHED_FOR_MS,
	WEIGHED_MOST,
	type Weighing,
} from "./scratch-tagged.ts";
import {
	BLOCK,
	endOfArchive,
	fitsHeader,
	headerOf,
	paddingAfter,
} from "./scratch-tar.ts";

/** A done file's word of the scratch its carry packed. */
export interface ScratchPacked extends StayedSaid {
	/**
	 * The archive's name, beside the done file; left out where the
	 * scratch held nothing, so none was written.
	 */
	readonly file?: string;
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
	/**
	 * The trees the carry was given and left where they stood: each
	 * that stands in the scratch stays, named and needed, whatever it
	 * holds and wherever there it lies ({@link leftIn}).
	 */
	readonly left?: readonly string[];
	/**
	 * The quest's folder under the cache's own workspaces, whose
	 * entries go as the scratch's own; found by the scratch's name
	 * unless a test names its own.
	 */
	readonly apart?: string;
	/** The bounds it is held to; {@link BOUNDS} unless a test names its own. */
	readonly bounds?: Bounds;
}

/** The name of the archive of `session`'s scratch, beside its done file. */
export function scratchArchiveOf(session: string): string {
	return `${session}.scratch.tar`;
}

/**
 * Packs the scratch at `scratch` for `session`'s carry into the
 * staging folder `into`, less the trees at `taken`, naming each of
 * `left` that stands in it as staying: what its done file says of
 * it, and the archive's name where one was written, for the carry
 * to place. A scratch that isn't there, or is a folder
 * holding nothing that goes or stays, is said to have held nothing:
 * an arrival that is told nothing of a scratch can't tell that from
 * a done file an older harness wrote, and so says no count where the
 * count is none. Nothing where no scratch was named, and nothing of
 * one that holds no more than a tree at `taken`: the walk passes such
 * a tree over, and whether its work went is the carry's to say. A
 * tree of `left` that is gone from the scratch counts for nothing
 * either way: a scratch holding no more than its name held nothing.
 */
export async function packedBeside(
	scratch: string | undefined,
	into: string,
	session: string,
	taken: readonly string[],
	left: readonly string[] = [],
	bounds: Bounds = BOUNDS,
): Promise<
	| { readonly said: ScratchPacked; readonly placed: readonly string[] }
	| undefined
> {
	if (scratch === undefined) return undefined;
	const name = scratchArchiveOf(session);
	const packing = { scratch, into, name, taken, left, bounds };
	const said = await packScratch(packing);
	if (said === undefined) {
		const within = join(scratch, sep);
		if (taken.some((tree) => tree.startsWith(within))) return undefined;
		return { said: { files: 0, bytes: 0, ...saidOf([]) }, placed: [] };
	}
	const wrote = await lstat(join(into, name)).catch(() => undefined);
	return { said, placed: wrote === undefined ? [] : [name] };
}

/**
 * The paths of the trees a carry tried, as {@link packedBeside}
 * takes them: those that went, then those it left where they stood.
 */
export function wentThenLeft(
	trees: readonly { readonly kind: string; readonly path: string }[],
): [went: string[], left: string[]] {
	const pathsOf = (went: boolean) =>
		trees
			.filter((one) => (one.kind === "carried") === went)
			.map((one) => one.path);
	return [pathsOf(true), pathsOf(false)];
}

/** One entry that goes, and where it lies on the disk. */
export interface Going {
	readonly path: string;
	readonly at: string;
	readonly folder: boolean;
	readonly size: number;
	readonly modified: number;
	/** The quest's folder apart, where it was walked there. */
	readonly apart?: Apart;
	/** The session's list, as the walk read it: packed as it was read. */
	readonly list?: Buffer;
	/** Whether its session's list took it out of a folder left. */
	readonly kept?: boolean;
}

/** The quest's folder apart from its scratch, with entries to walk. */
interface Apart {
	/** The folder, as the disk names it through no link. */
	readonly root: string;
	/** The folder as a record names it, which what stays is named under. */
	readonly named: string;
}

/** `one` as a record names it where it stays. */
export function saidAt(one: Going): string {
	return one.apart ? `${one.apart.named}/${one.path}` : one.path;
}

/** The quest's temporary folder, and the cache the harness keeps in it. */
const TMP = "tmp";
const TMP_CACHE = "jiti";

/** How a file is opened: no link followed, no pipe waited on. */
export const READ_AS_FILE =
	constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK;

/**
 * Packs the scratch into its archive and answers what a done file
 * says of it; nothing where neither the scratch nor the quest's
 * folder apart holds anything that goes or stays. Where the archive
 * can't be written it is taken away and the answer names it with
 * nothing in it and why, so the machine it lands on says it wasn't
 * laid.
 */
export async function packScratch(
	packing: Packing,
): Promise<ScratchPacked | undefined> {
	const bounds = packing.bounds ?? BOUNDS;
	const until = Date.now() + WEIGHED_FOR_MS;
	const plan = await planned(packing, bounds, { left: WEIGHED_MOST, until });
	if (plan === undefined) return undefined;
	const { within, stayed } = plan;
	if (within.length === 0 && stayed.length === 0) return undefined;
	const file = join(packing.into, packing.name);
	try {
		// A scratch that isn't there has no file to ask where it lies.
		const root = await realpath(packing.scratch).catch(() => packing.scratch);
		const wrote = await written(file, within, stayed, { bounds, root });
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
 * isn't there. A session is told of these before it goes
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
 * Walks the scratch, then the quest's folder apart: what goes within
 * the bounds, and what stays; nothing where the scratch isn't there
 * and that folder holds nothing. A scratch that is there and is no
 * folder stays whole. Given `weigh`, each folder left as build output
 * or as a cache says its bytes, as far as that has entries left.
 */
export async function planned(
	packing: Packing,
	bounds: Bounds,
	weigh?: Weighing,
): Promise<
	{ readonly within: readonly Going[]; readonly stayed: Stayed[] } | undefined
> {
	const top =
		(await entriesOf(packing.scratch).catch(unread)) ??
		(await whyNoFolder(packing.scratch));
	const stayed: Stayed[] =
		typeof top === "string" ? [{ path: "./", why: top }] : [];
	const going: Going[] = [];
	const own = typeof top === "object" ? top : [];
	// A list is the plain file of that very name, in whatever case a disk folds.
	const list = (entry: Dirent) => entry.name === KEEP_NAME && entry.isFile();
	const keep = own.some(list) ? await keepIn(packing.scratch) : KEEPS_NONE;
	stayed.push(...keep.amiss);
	if (keep.read) going.push(listGoing(packing.scratch, keep.read));
	const plan = { going, stayed, bounds, weigh, keep };
	await gathered(packing, own, plan);
	const apart = await apartOf(packing);
	if (Array.isArray(apart)) {
		stayed.push(...apart);
	} else {
		const held = new Set(own.map((entry) => entry.name.toLowerCase()));
		await gathered(packing, apart.entries, plan, { ...apart, held });
	}
	stayed.push(...(await leftIn(packing)));
	if (top === undefined && going.length === 0 && stayed.length === 0) {
		return undefined;
	}
	const within = withinBytes(going, stayed, bounds);
	// What a list took out of a folder left goes last, so a harness
	// from before the list, which ends at the first such path, lays
	// all the rest.
	const last = within.filter((one) => one.kept);
	return { within: [...within.filter((one) => !one.kept), ...last], stayed };
}

/**
 * The session's list as the archive's first entry, holding the bytes
 * the walk kept by: the machine it lands on reads it before any path
 * it names, and a list written again since the walk changes nothing.
 */
function listGoing(scratch: string, read: NonNullable<Keep["read"]>): Going {
	const at = join(scratch, KEEP_NAME);
	const { held: list, modified } = read;
	const size = list.length;
	return { path: KEEP_NAME, at, folder: false, size, modified, list };
}

/**
 * Each tree of `packing.left` that stands in the scratch, as one that
 * stays and is needed: nothing of it went by a bundle, and the carry
 * didn't look whether anything in it was changed. The walk names none
 * of them, since it would name one only where it reached it and found
 * a `.git` there: it stops at a folder that stays by its name, as the
 * quest's temporary folder and build output do, counting that folder
 * as made again, and it packs a folder git reads no tree in. One
 * that is gone stays nowhere; one that can't be looked at is named.
 */
async function leftIn(packing: Packing): Promise<Stayed[]> {
	const within = join(packing.scratch, sep);
	const stayed: Stayed[] = [];
	for (const tree of packing.left ?? []) {
		if (!tree.startsWith(within)) continue;
		let folder = true;
		try {
			folder = (await lstat(tree)).isDirectory();
		} catch (error) {
			const code = errnoOf(error);
			if (code === "ENOENT" || code === "ENOTDIR") continue;
		}
		const path = relative(packing.scratch, tree).split(sep).join("/");
		stayed.push({
			path: folder ? `${path}/` : path,
			why: WHY.left,
			needed: true,
		});
	}
	return stayed;
}

/** What a walk of top entries adds to: what goes, what stays. */
interface Plan {
	readonly going: Going[];
	readonly stayed: Stayed[];
	readonly bounds: Bounds;
	readonly weigh: Weighing | undefined;
	/** What the session's list keeps of the scratch itself. */
	readonly keep: Keep;
}

/**
 * Walks `entries`, those right in the scratch, or right in the
 * quest's folder `apart` where one is named, into `plan`. What stays
 * of that folder is named under it, and an entry of a name the
 * scratch holds too, in whatever case, stays whole: laid where it
 * lands it would lie over the scratch's own. So does one under a
 * name of the harness's own, which the harness keeps only in the
 * scratch. The session's list speaks of the scratch alone, so of
 * that folder it keeps nothing.
 */
async function gathered(
	packing: Packing,
	entries: readonly Dirent[],
	plan: Plan,
	apart?: Apart & { readonly held: ReadonlySet<string> },
): Promise<void> {
	const { going, stayed, bounds, weigh } = plan;
	const keep = apart ? KEEPS_NONE : plan.keep;
	// A tree left is named only where it lies in the scratch itself, so
	// one under the folder apart is walked as any folder there is.
	const from = apart ? { ...packing, scratch: apart.root, left: [] } : packing;
	const said = (path: string) => (apart ? `${apart.named}/${path}` : path);
	for (const entry of entries) {
		const whole = said(named(entry.name, entry));
		if (entry.name === KEEP_NAME && (keep.read ?? keep.long) !== undefined) {
			// A list that keeps by its lines went first, as it was read; one
			// longer than a list is read stays, for its session to cut.
			if (keep.long) stayed.push({ path: whole, why: keep.long });
			continue;
		}
		if (isHarnessOwn(entry.name)) {
			// The harness keeps its own in the scratch alone, so under the
			// folder apart such a name is a session's, and stays named.
			if (apart || !isKeptAs(entry.name, entry.isDirectory())) {
				stayed.push({ path: whole, why: WHY.kept });
			} else if (await holdsOthers(from.scratch, entry.name)) {
				stayed.push({ path: whole, why: WHY_OTHERS });
			}
			continue;
		}
		if (await isIdleTmp(from.scratch, entry)) continue;
		const twice = apart?.held.has(entry.name.toLowerCase()) === true;
		if (twice && staysByName(entry.name, true) === undefined) {
			stayed.push({ path: whole, why: WHY.twice });
			continue;
		}
		const own: Going[] = [];
		const inside: Stayed[] = [];
		const room = bounds.entries - going.length;
		const walk = { own, stayed: inside, room, weigh, keep };
		if (await walked(from, entry, "", walk, bounds)) {
			going.push(...own.map((one) => (apart ? { ...one, apart } : one)));
			stayed.push(...inside.map((one) => ({ ...one, path: said(one.path) })));
			continue;
		}
		stayed.push({ path: whole, why: WHY.pastEntries(bounds) });
	}
}

/**
 * The quest's folder under the cache's own workspaces, where the
 * scratch lies under another root, and its entries by name; or what
 * stays of it whole: the folder where it is a link to anywhere but
 * the scratch, since no link is followed, is no folder, or can't be
 * read. Nothing stays where it isn't there, holds nothing, or is the
 * scratch by another name.
 */
async function apartOf(
	packing: Packing,
): Promise<(Apart & { readonly entries: readonly Dirent[] }) | Stayed[]> {
	const { scratch } = packing;
	const named = packing.apart ?? join(cacheWorkspacesRoot(), basename(scratch));
	try {
		const root = await realpath(named);
		if (root === (await realpath(scratch).catch(() => scratch))) return [];
		if ((await lstat(named)).isSymbolicLink()) {
			return [{ path: named, why: WHY.link }];
		}
		const entries = await entriesOf(root);
		if (entries === undefined) return [{ path: named, why: WHY.noFolder }];
		return { root, named, entries };
	} catch (error) {
		if (errnoOf(error) === "ENOENT") return [];
		return [{ path: `${named}/`, why: unread(error) }];
	}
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

/**
 * Why a scratch that is there and is no folder stays whole, a link
 * to one too, since no link is followed. Nothing where it isn't
 * there. Asked once its entries were asked for and none answered, so
 * a folder met here came since.
 */
async function whyNoFolder(scratch: string): Promise<string | undefined> {
	try {
		const at = await lstat(scratch);
		if (at.isSymbolicLink()) return WHY.link;
		return at.isDirectory() ? WHY.moved : WHY.noFolder;
	} catch (error) {
		return errnoOf(error) === "ENOENT" ? undefined : unread(error);
	}
}

/** `path` as a record names it: a folder's ends `/`. */
function named(path: string, entry: Entry): string {
	return entry.isDirectory() ? `${path}/` : path;
}

/** What a walk gathers: what goes, what stays, and its room in entries. */
interface Walk {
	readonly own: Going[];
	readonly stayed: Stayed[];
	readonly room: number;
	/** The entries it may still weigh of what it leaves, where it weighs. */
	readonly weigh: Weighing | undefined;
	/** The paths its session keeps of what is left as made again. */
	readonly keep: Keep;
}

/**
 * Walks `entry` of the folder `under` (none: the scratch itself),
 * gathering what goes of it and naming what stays; answers false,
 * the walk ended, once it would take more entries than there is room
 * for. A folder left as made again is named whole, with the bytes it
 * holds less those its session keeps, and of it only the paths its
 * session keeps are walked.
 */
async function walked(
	packing: Packing,
	entry: Entry,
	under: string,
	walk: Walk,
	bounds: Bounds,
): Promise<boolean> {
	const path = under === "" ? entry.name : `${under}/${entry.name}`;
	const at = join(packing.scratch, ...path.split("/"));
	if (packing.taken.includes(at) || packing.left?.includes(at)) return true;
	if (isTmpCache(path)) return true;
	const kept = walk.keep.holds(path);
	const why =
		staysByName(entry.name, under === "", kept) ??
		(await staysAs(entry, { at, path, kept }, bounds));
	if (typeof why === "string") {
		const made = isMadeAgain(
			why,
			entry.isDirectory() || entry.isSymbolicLink(),
		);
		// The temporary folder is counted for its session by its entries.
		const weighed = made && entry.isDirectory() && why !== WHY.tmp;
		const bytes =
			weighed && walk.weigh ? await bytesUnder(at, walk.weigh) : undefined;
		const took =
			made && entry.isDirectory()
				? await keptUnder(packing, path, walk, bounds)
				: 0;
		walk.stayed.push({
			path: named(path, entry),
			why,
			needed: !made,
			...(bytes === undefined ? {} : { bytes: Math.max(0, bytes - took) }),
		});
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
 * Walks each path its session keeps under the folder `path`, which
 * stays as made again, naming once each that stays whatever a list
 * says and each where nothing stands; answers the bytes that go. A
 * kept path with more entries than there is room for stays itself,
 * named and needed, and the others go: the folder it lies in is
 * still one made again.
 */
async function keptUnder(
	packing: Packing,
	path: string,
	walk: Walk,
	bounds: Bounds,
): Promise<number> {
	let took = 0;
	const say = (one: Stayed) => {
		const said = (was: Stayed) => was.path === one.path && was.why === one.why;
		if (!walk.stayed.some(said)) walk.stayed.push(one);
	};
	for (const line of walk.keep.under(path)) {
		const kept = await keptAt(packing.scratch, path, line);
		if (kept === undefined || "why" in kept) {
			say(kept ?? { path: line, why: NOT_THERE, needed: false });
			continue;
		}
		const own: Going[] = [];
		const stayed: Stayed[] = [];
		const room = walk.room - walk.own.length;
		const above = line.slice(0, line.lastIndexOf("/"));
		const inside = { ...walk, own, stayed, room };
		if (!(await walked(packing, kept, above, inside, bounds))) {
			const why = WHY.pastEntries(bounds);
			say({ path: named(line, kept), why, needed: true });
			continue;
		}
		walk.own.push(...own.map((one) => ({ ...one, kept: true })));
		walk.stayed.push(...stayed);
		took += own.reduce((sum, one) => sum + one.size, 0);
	}
	return took;
}

/** Where an entry lies, and whether its session's list names it. */
interface Lying {
	readonly at: string;
	readonly path: string;
	readonly kept: boolean;
}

/**
 * Why `entry` stays by what it is, or its size and time where it
 * goes. A folder its session's list names goes whatever tag it holds.
 */
async function staysAs(
	entry: Entry,
	{ at, path, kept }: Lying,
	bounds: Bounds,
): Promise<string | { readonly size: number; readonly modified: number }> {
	if (entry.isSymbolicLink()) return WHY.link;
	if (!entry.isDirectory() && !entry.isFile()) return WHY.other;
	if (!fitsHeader(path, entry.isDirectory())) return WHY.longPath;
	try {
		if (entry.isDirectory()) {
			const inside = await lstat(join(at, ".git")).catch(() => undefined);
			if (inside !== undefined) return WHY.checkout;
			if (!kept && (await isTagged(at))) return WHY.cache;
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
export function unread(error: unknown): string {
	return `it couldn't be read (${errnoOf(error) ?? messageOf(error)})`;
}

/** The bytes `going` takes of an archive: its header, and a file's blocks. */
export function blocksOf(going: Going): number {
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
		.filter((one) => !one.folder && one.list === undefined)
		.sort((a, b) => b.size - a.size);
	const out = new Set<Going>();
	for (const one of largest) {
		if (total <= bounds.archiveBytes) break;
		out.add(one);
		total -= blocksOf(one);
		stayed.push({ path: saidAt(one), why: WHY.pastBytes(bounds) });
	}
	return going.filter((one) => !out.has(one));
}

/**
 * The mode the archive is opened with: a done file's, which the umask
 * then narrows for both, so whoever reads a handover's done file reads
 * the archive beside it. A machine's node may run as another account
 * of the handover folder's group, and its share passes over a file it
 * may not read, which leaves the arrival waiting for the archive.
 */
const AS_A_DONE_FILE = 0o666;

/**
 * Writes `going` as the archive at `file`, which must not stand yet,
 * naming in `stayed` each file that can't be read, outgrew a bound or
 * lies elsewhere since it was walked; answers the files written and
 * their bytes.
 */
async function written(
	file: string,
	going: readonly Going[],
	stayed: Stayed[],
	held: Holding,
): Promise<{ readonly files: number; readonly bytes: number }> {
	const { bounds } = held;
	const archive = await open(file, "wx", AS_A_DONE_FILE);
	let files = 0;
	let bytes = 0;
	let size = 2 * BLOCK;
	try {
		for (const one of going) {
			const read = one.folder
				? Buffer.alloc(0)
				: (one.list ?? (await heldIn(one, held)));
			if (typeof read === "string") {
				stayed.push({ path: saidAt(one), why: read });
				continue;
			}
			const takes = BLOCK + read.length + paddingAfter(read.length);
			const header = headerOf({ ...one, size: read.length });
			if (header === undefined || size + takes > bounds.archiveBytes) {
				stayed.push({ path: saidAt(one), why: WHY.pastBytes(bounds) });
				continue;
			}
			await archive.write(header);
			if (one.folder) {
				size += takes;
				continue;
			}
			await archive.write(read);
			await archive.write(Buffer.alloc(paddingAfter(read.length)));
			size += takes;
			files += 1;
			bytes += read.length;
		}
		await archive.write(endOfArchive());
	} finally {
		await archive.close();
	}
	return { files, bytes };
}

/** What a file is held to as it is read: the bounds, and where it lies. */
interface Holding {
	readonly bounds: Bounds;
	/** The scratch, as the disk names it through no link. */
	readonly root: string;
}

/**
 * Whether the file opened as `handle` lies at `one`'s path in the
 * folder it was walked in, the scratch at `root` or the quest's
 * folder apart: asked of the file as it is held open where a
 * system gives that a path, and otherwise of its path, which leaves
 * an instant.
 */
export async function liesAt(
	handle: FileHandle,
	one: Going,
	root: string,
): Promise<boolean> {
	const lies = await readlink(`/proc/self/fd/${handle.fd}`)
		.catch(() => realpath(one.at))
		.catch(() => undefined);
	return lies === join(one.apart?.root ?? root, ...one.path.split("/"));
}

/** The bytes of the file `one`, or why it stays. */
async function heldIn(one: Going, holding: Holding): Promise<Buffer | string> {
	const { bounds, root } = holding;
	let handle: FileHandle | undefined;
	try {
		handle = await open(one.at, READ_AS_FILE);
		if (!(await liesAt(handle, one, root))) return WHY.moved;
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
