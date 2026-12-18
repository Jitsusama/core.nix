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
 * - a hidden name below the top that goes is walked once all that
 *   is not hidden has been, each on the room that left, so a tool's
 *   hidden folder of many entries stays itself and costs the folder
 *   it lies in nothing;
 * - past the archive's bytes the largest files stay, the largest
 *   first, so the many small ones a session wrote by hand go, those
 *   under a hidden name before the rest (scratch-going.ts).
 *
 * A file is read whole before its header is written, since a file a
 * command of another session still writes may be longer by then, and
 * a header that says other than what follows it reads as a broken
 * archive where it lands. The archive is written off the caller's
 * thread, which a host shares between its conversations.
 *
 * The first header an archive holds carries a stamp of its own
 * packing (scratch-tar.ts). The machine a session lands on lays the
 * archive and lets its copy go, and a share sends a file of one name
 * again only where its bytes changed, so a scratch that didn't
 * change before its session next left that machine for the same one
 * would pack to the bytes the share already sent, and its archive
 * would never cross. The price is that such a scratch crosses whole
 * each time, and is laid again against files that already stand.
 * Its done file says the stamp, so the machine it lands on takes a
 * file under the archive's name for this packing's only where its
 * first header carries it (archive-stands.ts).
 * An archive that holds no entry has no header to carry one, and is
 * the same two blocks of nothing each time: a scratch of which
 * nothing goes and something stays still waits, where it lands a
 * second time, for an archive that doesn't come (crossing.ts).
 *
 * A session is told its scratch is under the cache, and on a machine
 * whose scratches lie under another root what it wrote under the
 * cache lies in a folder of the quest's apart from the scratch. That
 * folder's entries go as the scratch's own do, by the same rules and
 * within the same bounds, and are laid in the scratch where they
 * land; what stays of it is named under the folder.
 */

import { randomBytes } from "node:crypto";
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
import { join, sep } from "node:path";
import { errnoOf } from "../files/errno.ts";
import { messageOf } from "./message.ts";
import { holdsOthers, WHY_OTHERS } from "./scratch-bulk.ts";
import {
	apartOf,
	entriesOf,
	leftIn,
	unread,
	whyNoFolder,
} from "./scratch-folders.ts";
import {
	type AlsoGoes,
	BOUNDS,
	type Bounds,
	isHarnessOwn,
	isKeptAs,
	isMadeAgain,
	isTmpCache,
	packedSaid,
	type Stayed,
	type StayedSaid,
	type StayedWeighed,
	saidOf,
	staysByFolder,
	staysByName,
	WHY,
} from "./scratch-goes.ts";
import {
	type Apart,
	type Going,
	inOrder,
	saidAt,
	sizeOf,
	withinBytes,
} from "./scratch-going.ts";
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
import { weighStayed } from "./scratch-weighed.ts";

/** A done file's word of the scratch its carry packed. */
export interface ScratchPacked extends StayedSaid, StayedWeighed {
	/**
	 * The archive's name, beside the done file; left out where the
	 * scratch held nothing, so none was written.
	 */
	readonly file?: string;
	/** How many files it holds, and their bytes. */
	readonly files: number;
	readonly bytes: number;
	/**
	 * What this packing wrote into the archive's first header that no
	 * other packing does; left out where the archive holds no entry.
	 * It is no time and not in the shape of the done file's own
	 * `stamp`: a reader holds it against the archive's first header
	 * and reads nothing else from it.
	 */
	readonly stamp?: string;
}

/** What packing a scratch needs, and what the machine it goes to lays. */
export interface Packing extends AlsoGoes {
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
 * `held` says the bounds, where a caller names its own, and what the
 * machine the carry goes to lays.
 */
export async function packedBeside(
	scratch: string | undefined,
	into: string,
	session: string,
	taken: readonly string[],
	left: readonly string[] = [],
	held: Pick<Packing, "bounds" | "hiddenGoes"> = {},
): Promise<
	| { readonly said: ScratchPacked; readonly placed: readonly string[] }
	| undefined
> {
	if (scratch === undefined) return undefined;
	const name = scratchArchiveOf(session);
	const packing = { ...held, scratch, into, name, taken, left };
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
		return { file: packing.name, ...wrote, ...packedSaid(stayed) };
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
 * (stays-scratch.ts), by what `lays` says the machine it goes to
 * lays, as the packing goes by.
 */
export async function staysOf(
	scratch: string,
	taken: readonly string[],
	lays: AlsoGoes = {},
): Promise<readonly Stayed[] | undefined> {
	const packing = { ...lays, scratch, taken, into: "", name: "" };
	return (await planned(packing, BOUNDS))?.stayed;
}

/**
 * Walks the scratch, then the quest's folder apart: what goes within
 * the bounds, and what stays; nothing where the scratch isn't there
 * and that folder holds nothing. A scratch that is there and is no
 * folder stays whole. Given `weigh`, each folder left as build output
 * or as a cache says its bytes, as far as that has entries left, and
 * once the walk is done each needed path that stays says its own
 * (scratch-weighed.ts). A hidden name that goes is walked after all
 * that is not hidden, so it takes no entry another needs.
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
	const plan: Plan = { going, stayed, bounds, weigh, keep, later: [] };
	await gathered(packing, own, plan);
	const apart = await apartOf(packing);
	if (Array.isArray(apart)) {
		stayed.push(...apart);
	} else {
		const held = new Set(own.map((entry) => entry.name.toLowerCase()));
		await gathered(packing, apart.entries, plan, { ...apart, held });
	}
	await putOffTaken(plan);
	stayed.push(...(await leftIn(packing)));
	if (top === undefined && going.length === 0 && stayed.length === 0) {
		return undefined;
	}
	const within = inOrder(withinBytes(going, stayed, bounds));
	if (!weigh) return { within, stayed };
	const place = {
		scratch: packing.scratch,
		apart: Array.isArray(apart) ? undefined : apart.named,
	};
	return { within, stayed: await weighStayed(place, stayed) };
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

/** What a walk of top entries adds to: what goes, what stays. */
interface Plan {
	readonly going: Going[];
	readonly stayed: Stayed[];
	readonly bounds: Bounds;
	readonly weigh: Weighing | undefined;
	/** What the session's list keeps of the scratch itself. */
	readonly keep: Keep;
	/** The hidden entries that go, each put off until the rest is walked. */
	readonly later: Later[];
}

/** An entry of the folder `under`, in the quest's folder `apart` or not. */
interface Later {
	readonly from: Packing;
	readonly entry: Entry;
	readonly under: string;
	readonly apart: Apart | undefined;
}

/**
 * Walks `one` into `plan` on the room it has left; false where it
 * has more entries than that, and then nothing of it is taken. A
 * hidden entry met below it is put off where `puts` says so.
 */
async function taken(plan: Plan, one: Later, puts: boolean): Promise<boolean> {
	const { from, entry, under, apart } = one;
	const own: Going[] = [];
	const inside: Stayed[] = [];
	const later: Walk["later"] = puts ? [] : undefined;
	const keep = apart ? KEEPS_NONE : plan.keep;
	const room = plan.bounds.entries - plan.going.length;
	const walk = { own, stayed: inside, room, weigh: plan.weigh, keep, later };
	if (!(await walked(from, entry, under, walk, plan.bounds))) return false;
	const said = (path: string) => (apart ? `${apart.named}/${path}` : path);
	plan.going.push(...own.map((went) => (apart ? { ...went, apart } : went)));
	plan.stayed.push(...inside.map((was) => ({ ...was, path: said(was.path) })));
	plan.later.push(...(later ?? []).map((met) => ({ ...met, from, apart })));
	return true;
}

/**
 * Walks each hidden entry the walk put off, on the room all that is
 * not hidden left: one with more entries than that stays itself,
 * named and needed, and costs the folder it lies in nothing.
 */
async function putOffTaken(plan: Plan): Promise<void> {
	for (const one of plan.later.splice(0)) {
		if (await taken(plan, one, false)) continue;
		const path = named(`${one.under}/${one.entry.name}`, one.entry);
		plan.stayed.push({
			path: one.apart ? `${one.apart.named}/${path}` : path,
			why: WHY.pastEntries(plan.bounds),
			needed: true,
		});
	}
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
	const { stayed, bounds } = plan;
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
		if (await taken(plan, { from, entry, under: "", apart }, true)) continue;
		stayed.push({ path: whole, why: WHY.pastEntries(bounds) });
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
	/** Where it puts off a hidden entry that goes; none where it walks one. */
	readonly later?: Pick<Later, "entry" | "under">[] | undefined;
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
		staysByName(entry.name, under === "", kept, packing) ??
		staysByFolder(under, entry.name) ??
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
	// A hidden name that goes waits until all that is not hidden has room.
	if (walk.later && under !== "" && entry.name.startsWith(".")) {
		walk.later.push({ entry, under });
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
		const kept = await keptAt(packing.scratch, path, line, packing);
		if (kept === undefined || "why" in kept) {
			say(kept ?? { path: line, why: NOT_THERE, needed: false });
			continue;
		}
		const own: Going[] = [];
		const stayed: Stayed[] = [];
		const room = walk.room - walk.own.length;
		const above = line.slice(0, line.lastIndexOf("/"));
		// What a list keeps is walked whole, a hidden name below it too.
		const inside = { ...walk, own, stayed, room, later: undefined };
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
 * their bytes, and the stamp its first header carries where it
 * wrote one.
 */
async function written(
	file: string,
	going: readonly Going[],
	stayed: Stayed[],
	held: Holding,
): Promise<Pick<ScratchPacked, "files" | "bytes" | "stamp">> {
	const { bounds } = held;
	const archive = await open(file, "wx", AS_A_DONE_FILE);
	let files = 0;
	let bytes = 0;
	let size = 2 * BLOCK;
	const stamp = stampOfPacking();
	let stamped = false;
	try {
		for (const one of going) {
			const read = one.folder
				? Buffer.alloc(0)
				: (one.list ?? (await heldIn(one, held)));
			if (typeof read === "string") {
				stayed.push({ path: saidAt(one), why: read, ...sizeOf(one) });
				continue;
			}
			const takes = BLOCK + read.length + paddingAfter(read.length);
			const header = headerOf(
				{ ...one, size: read.length },
				stamped ? "" : stamp,
			);
			if (header === undefined || size + takes > bounds.archiveBytes) {
				const why = WHY.pastBytes(bounds);
				stayed.push({ path: saidAt(one), why, ...sizeOf(one) });
				continue;
			}
			await archive.write(header);
			stamped = true;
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
	return { files, bytes, ...(stamped && { stamp }) };
}

/**
 * What one packing writes that no other does, within the thirty-one
 * bytes a header holds of it: when it packed, and bytes of chance,
 * since two packings may read one clock the same.
 */
function stampOfPacking(): string {
	return `${Date.now().toString(36)}-${randomBytes(8).toString("hex")}`;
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
