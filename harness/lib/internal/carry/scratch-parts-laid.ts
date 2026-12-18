/**
 * Lays the parts of a carried scratch into the quest's scratch where
 * its session lands, and takes each away once it is laid.
 *
 * A scratch past one archive's bounds comes in parts (scratch-parts.ts),
 * which the node brings to `bulk/<the machine left>/` right in the
 * scratch once the session is started here, each held to the sum
 * its done file says. That is the node's word and the done file's, and a
 * fenced command of the quest writes that folder too, so neither is
 * taken: each part is opened as a plain file through no link, in a
 * folder that is the scratch's own through no link, and its bytes
 * and their SHA-256 are counted here against the done file's. The
 * folder is held open and gone by as it is held, so a link put
 * where it stood since is never gone through; where a system gives
 * a held folder no path of its own it is gone by as it is named and
 * looked at again before each part is opened, which leaves an
 * instant. Every part still to lay is so counted before any is
 * laid: what a scratch holds is only known whole, so one of which a
 * part is missing or damaged is laid no further.
 *
 * The sums are against a part damaged or cut short on its way, not
 * against a command that writes one. A part opened again to be laid
 * is asked whether it is the file that was summed, by its place on
 * the disk, its size and when it was last changed; past that, the
 * laying's own rules stand, as they do for an archive
 * (scratch-laid.ts): every name is judged again, the session's list
 * is read only as the first part's first entry, and nothing is
 * written through a link. A part holds entries to a part's bound and
 * a file of any size its header can say, read a piece at a time.
 *
 * A part read to its end is taken away at once, by its own name, so
 * a scratch and its parts never stand on the disk whole together:
 * the room a landing needs is the scratch and one part. The machine
 * it left lets go of the files it packed once this one says it took
 * every part (scratch-parts-taken.ts), so a part here may come to
 * be the only copy of what it holds as a file. The disk the
 * scratch lies on is therefore synced once a part is laid to its
 * end (disk-synced.ts), and how far the laying came is written
 * down, flushed too, before the part goes (scratch-parts-record.ts).
 * Until that sync a file laid from the part may stand under its
 * name with less than its bytes if the power fails, and the part
 * still stands: the arrival asked again lays it over such a file,
 * which bears the time the part gave it and so is no newer; a file
 * dated ahead of this clock is never laid over, so that one is
 * flushed before it takes its name. Where a machine can't sync one
 * disk, or a sync fails, the part it failed after is laid again and
 * each after it laid, a file at a time: each file is then flushed
 * before it takes its name, and one standing that holds what comes
 * is flushed where it stands. An arrival asked
 * again, after one that ended whole or one that was cut short,
 * takes the laying up from there: it lays no part twice and says
 * what the whole of it came to, never that a scratch didn't come
 * whose parts it took away itself.
 *
 * A part of which something stayed, for what stands at its name
 * here or in its way, is not taken away: it holds the only copy of
 * what stayed, and is a tar a hand can lay the rest from. It is
 * named with what stayed, as is one that was laid and couldn't be
 * taken away. The part the laying ended in stays too, with each
 * after it, named. The parts' folder stays where it is, empty or
 * not: the node brings the next carry's parts to it, and what else
 * lies there, a session's own file or a part the node left
 * half-brought, is not this harness's to take.
 *
 * It is read and written on the caller's thread, as an archive is,
 * a part at a time: an arrival stopped in the middle of gigabytes
 * loses the part it was in and no more.
 */

import { createHash } from "node:crypto";
import {
	closeSync,
	constants,
	existsSync,
	fstatSync,
	lstatSync,
	openSync,
	readSync,
	rmSync,
	type Stats,
} from "node:fs";
import { basename, dirname, join } from "node:path";
import { count } from "../../ui/count.ts";
import { errnoOf } from "../files/errno.ts";
import { diskSynced, type Synced } from "./disk-synced.ts";
import { messageOf } from "./message.ts";
import { BOUNDS, BULK, type Stayed, saidOf } from "./scratch-goes.ts";
import { layingInto, type ScratchLaid } from "./scratch-laid.ts";
import type { Stands } from "./scratch-laid-stands.ts";
import { listPart } from "./scratch-part-counted.ts";
import { PART_BOUNDS, type Part, partsFolderOf } from "./scratch-parts.ts";
import {
	type Remembered,
	remember,
	rememberedFor,
	stoodIn,
} from "./scratch-parts-record.ts";

/** What laying a scratch's parts needs. */
export interface PartsLaying {
	/** The parts, as the done file names them, in their order. */
	readonly parts: readonly Part[];
	/** The folder they lie in: `bulk/<the machine left>/` in the scratch. */
	readonly from: string;
	/** The quest's scratch folder here. */
	readonly scratch: string;
	/**
	 * The folder they are laid into, where that is not the scratch
	 * itself: a pass ahead's own (scratch-ahead-laid.ts), whose files
	 * whoever lays it flushes to the disk once, after them all, since
	 * a pass cut short is sent again; where it says `synced` is false,
	 * no sync is there to do that, and each file is flushed as it is
	 * laid. A file that differs from the one standing there is laid
	 * over it whatever their times (scratch-laid.ts's `own`).
	 */
	readonly into?: string;
	/** This machine's clock, in milliseconds. */
	readonly now: number;
	/** A part's entries; {@link PART_BOUNDS}' unless a test names its own. */
	readonly bounds?: { readonly entries: number };
	/**
	 * Where the laying is remembered, so one asked again is taken up
	 * where it stood; left out, nothing is, and one asked again finds
	 * the parts it laid gone.
	 */
	readonly record?: Remembered;
	/**
	 * Syncs the disk the scratch lies on whole, or false where none
	 * does and each file is flushed; the system's own left out.
	 */
	readonly synced?: Synced | false;
	/**
	 * Told each part this laying itself counted against its done
	 * file, laid to its end with nothing of it stayed, and took away,
	 * as it goes: never one an earlier laying's record says was laid.
	 */
	readonly took?: (part: Part) => void;
}

/** The parts' folder held open, and how it is gone by. */
interface Folder {
	readonly fd: number;
	/** The path to go by: the held folder's own where a system gives one. */
	readonly within: string;
	/** Where it stood when it was opened, where that is all there is. */
	readonly named?: string;
	/** The name of a part in it, as a path of the scratch. */
	readonly said: (part: Part) => string;
}

/** How a part is opened: no link followed, no pipe waited on. */
const READ_AS_FILE =
	constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK;

/** How the parts' folder is held open: as a folder, through no link. */
const HOLD_FOLDER =
	constants.O_RDONLY | constants.O_DIRECTORY | constants.O_NOFOLLOW;

/** Where a system gives each file a program holds open a path. */
const HELD_PATHS = "/proc/self/fd";

/** How many bytes of a part are summed at once. */
const SUMMED_AT_ONCE = 1024 * 1024;

/** Why no part is laid where their folder isn't the scratch's own. */
const NO_FOLDER =
	"the folder its parts lie in here is no folder of the scratch's own";

/** What is said of a part that isn't where its folder says. */
const NOT_HERE = "it isn't here";

/** What ends a part that ended the laying, and each after it. */
const STAYS = "and it stays here, as does each part after it";

/** Why a part that was laid to its end stays all the same. */
const HOLDS_WHAT_STAYED =
	"it was laid but for what stayed of it, which it alone holds, so it stays here";

/** What a part's sum was counted over: which file, as it then stood. */
type Summed = Pick<Stats, "ino" | "dev" | "size" | "mtimeMs" | "ctimeMs">;

/**
 * What an arrival says of the parts its done file names, `named` as
 * {@link partsNamedIn} answers them: laid from the folder of
 * `machine`, the one the session left, or not laid where the list
 * is none a carry writes. The laying is remembered under `carry`,
 * its done file's name for the carry, where it says one. Nothing
 * where the done file names no part.
 */
export function partsLaid(
	named: readonly Part[] | string | undefined,
	landing: {
		readonly machine: string;
		readonly scratch: string;
		readonly now: number;
		readonly session: string;
		readonly carry?: string | undefined;
	},
): ScratchLaid | undefined {
	if (named === undefined) return undefined;
	if (typeof named === "string") return notBegun(named);
	const { machine, scratch, now } = landing;
	const record = rememberedFor(landing);
	if (typeof record === "string") return notBegun(record);
	const from = partsFolderOf(scratch, machine);
	return layParts({ parts: named, from, scratch, now, record });
}

/** What is said of parts whose laying wasn't begun, and `why`. */
export function notBegun(why: string): ScratchLaid {
	return { laid: false, files: 0, bytes: 0, ...saidOf([{ path: "./", why }]) };
}

/**
 * What is said of the parts a done file names beside an archive it
 * names too: none is laid, the scratch named whole and needed. No
 * carry writes both, and a fenced command can write a done file.
 */
export function partsBeside(
	named: readonly Part[] | string | undefined,
): readonly Stayed[] {
	if (named === undefined) return [];
	const why =
		typeof named === "string"
			? named
			: `its done file names an archive and ${count(named.length, "part")}, where a carry writes one or the other, so no part was laid`;
	return [{ path: "./", why }];
}

/**
 * Lays the parts into the scratch, from where an earlier laying of
 * them stood. Where one isn't there or doesn't hold up, the answer
 * says the scratch wasn't laid whole and names that part with why;
 * an arrival is never stopped by one.
 */
export function layParts(laying: PartsLaying): ScratchLaid {
	const stood = stoodIn(laying.record, laying.parts);
	// A pass ahead's files are flushed by whoever lays it, after them all.
	const synced =
		laying.into === undefined
			? (laying.synced ?? diskSynced()) || undefined
			: undefined;
	const hand = handOn(laying, stood.stands, synced);
	const kept = [...stood.kept];
	let ended: Stayed | undefined;
	try {
		ended = endedIn(laying, stood.next, hand, kept);
	} catch (error) {
		const why = `its parts couldn't be laid (${messageOf(error)})`;
		ended = { path: "./", why };
	}
	const said = hand.into.said(ended === undefined ? [] : [ended], kept);
	// What wasn't laid is in the parts that stay here, where any came.
	return ended === undefined || ended.why === NO_FOLDER
		? said
		: { ...said, partsHere: true };
}

/** The scratch as parts are laid into it, and how each is made sure of. */
interface Hand {
	/** The scratch laid into: another from the part a sync fails after. */
	into: ReturnType<typeof layingInto>;
	/** Syncs the scratch's disk after a part; none where each file is flushed. */
	synced: Synced | undefined;
}

/**
 * The scratch of `laying` to lay parts into from where `from` says
 * an earlier laying stood, each part made sure of by `synced`, or
 * each file flushed as it is laid where there is none. Where they
 * are laid into a folder of a pass ahead's own, no part is synced,
 * and each file is flushed only where the laying says no sync is.
 */
function handOn(
	laying: PartsLaying,
	from: Stands | undefined,
	synced: Synced | undefined,
): Hand {
	const own = laying.into !== undefined;
	const flushed = own ? laying.synced === false : synced === undefined;
	const into = layingInto(
		{
			scratch: laying.into ?? laying.scratch,
			now: laying.now,
			...(flushed && { durable: true as const }),
			...(own && { own: true as const }),
			bounds: {
				...BOUNDS,
				archiveBytes: Number.POSITIVE_INFINITY,
				fileBytes: Number.POSITIVE_INFINITY,
				entries: laying.bounds?.entries ?? PART_BOUNDS.entries,
			},
		},
		from,
	);
	return { into, synced };
}

/**
 * Lays each part past the first `next`, which an earlier laying
 * laid, and answers what ended it before the last, or nothing. Each
 * part that is laid and stays is added to `kept`.
 */
function endedIn(
	laying: PartsLaying,
	next: number,
	hand: Hand,
	kept: Stayed[],
): Stayed | undefined {
	const folder = heldFolder(laying);
	const rest = laying.parts.slice(next);
	if (folder === undefined) {
		const path = `${BULK}/${basename(laying.from)}/`;
		return rest.length === 0 ? undefined : { path, why: NO_FOLDER };
	}
	try {
		goneAgain(folder, laying.parts.slice(0, next), kept);
		const summed = summedIn(folder, rest);
		if (Array.isArray(summed)) {
			return laidFrom(folder, { laying, next, hand, kept, summed });
		}
		const before =
			next === 0
				? "no part was laid"
				: `no part past the ${count(next, "part")} laid before was`;
		return { path: summed.path, why: `${summed.why}, so ${before}` };
	} finally {
		closeSync(folder.fd);
	}
}

/**
 * Takes away each of `laid`, the parts an earlier laying wrote down
 * as laid, that stands here still and isn't one of `kept`: that
 * laying was stopped between writing it down and taking it away.
 */
function goneAgain(
	folder: Folder,
	laid: readonly Part[],
	kept: readonly Stayed[],
): void {
	for (const part of laid) {
		if (kept.some(({ path }) => path === folder.said(part))) continue;
		try {
			rmSync(join(folder.within, part.file), { force: true });
		} catch {
			// It was laid, and stays in nobody's way: the next arrival tries again.
		}
	}
}

/** The folder at `at` held open, or nothing where none or a link stands. */
function heldAt(at: string): number | undefined {
	try {
		return openSync(at, HOLD_FOLDER);
	} catch (error) {
		const code = errnoOf(error) ?? "";
		if (["ENOENT", "ENOTDIR", "ELOOP"].includes(code)) return undefined;
		throw error;
	}
}

/**
 * The parts' folder held open, or nothing where it, or the folder
 * of the harness's own it lies in, is a link, no folder, not there,
 * or not right in the scratch.
 */
function heldFolder(laying: PartsLaying): Folder | undefined {
	const { from } = laying;
	const above = dirname(from);
	if (above !== join(laying.scratch, BULK)) return undefined;
	const byHeld = existsSync(HELD_PATHS);
	const bulk = heldAt(above);
	if (bulk === undefined) return undefined;
	try {
		const through = byHeld ? `${HELD_PATHS}/${bulk}` : above;
		const fd = heldAt(join(through, basename(from)));
		if (fd === undefined) return undefined;
		const said = (part: Part) => `${BULK}/${basename(from)}/${part.file}`;
		return byHeld
			? { fd, within: `${HELD_PATHS}/${fd}`, said }
			: { fd, within: from, named: from, said };
	} finally {
		closeSync(bulk);
	}
}

/**
 * Whether `folder` is still gone by as it was opened: always where
 * it is gone by as it is held, and otherwise where the folder
 * standing at its name is the one held, through no link.
 */
function standsYet(folder: Folder): boolean {
	if (folder.named === undefined) return true;
	const at = lstatSync(folder.named, { throwIfNoEntry: false });
	const held = fstatSync(folder.fd);
	return (
		at?.isDirectory() === true && at.ino === held.ino && at.dev === held.dev
	);
}

/** The part `part` in `folder` opened, or why it can't be. */
function openedIn(folder: Folder, part: Part): number | string {
	if (!standsYet(folder)) {
		return "its folder here is not the one the laying looked at";
	}
	try {
		return openSync(join(folder.within, part.file), READ_AS_FILE);
	} catch (error) {
		const code = errnoOf(error);
		if (code === "ENOENT") return NOT_HERE;
		if (code === "ELOOP") return "it is a link";
		return `it couldn't be opened (${code ?? messageOf(error)})`;
	}
}

/**
 * Counts each of `parts`, in `folder`, against what its done file
 * says of it; answers what each was counted over, or the first that
 * doesn't hold up, and why.
 */
function summedIn(folder: Folder, parts: readonly Part[]): Summed[] | Stayed {
	const summed: Summed[] = [];
	for (const part of parts) {
		const fd = openedIn(folder, part);
		const counted = typeof fd === "string" ? fd : countedAs(fd, part);
		if (typeof counted === "string") {
			return { path: folder.said(part), why: counted };
		}
		summed.push(counted);
	}
	return summed;
}

/**
 * The part held open as `fd`, closed here, as it stood while its
 * bytes were counted; or why it isn't the one `part` says.
 */
function countedAs(fd: number, part: Part): Summed | string {
	try {
		const stood = fstatSync(fd);
		if (!stood.isFile()) return "it is no plain file";
		if (stood.size !== part.bytes) {
			return `it holds ${stood.size} bytes where its done file says ${part.bytes}`;
		}
		const sum = createHash("sha256");
		const held = Buffer.alloc(Math.min(part.bytes, SUMMED_AT_ONCE));
		for (let at = 0; at < part.bytes; ) {
			const got = readSync(fd, held, 0, held.length, at);
			if (got === 0) return "it ends before the bytes its done file says";
			sum.update(held.subarray(0, got));
			at += got;
		}
		return sum.digest("hex") === part.sha256
			? stood
			: "its sum isn't the one its done file says";
	} finally {
		closeSync(fd);
	}
}

/** Whether what `fd` holds open is the file `summed` was counted over. */
function isSummed(fd: number, summed: Summed | undefined): boolean {
	const stands = fstatSync(fd);
	const same = (field: keyof Summed) => stands[field] === summed?.[field];
	return (["ino", "dev", "size", "mtimeMs", "ctimeMs"] as const).every(same);
}

/** A laying of parts under way. */
interface Under {
	readonly laying: PartsLaying;
	/** How many parts an earlier laying laid. */
	readonly next: number;
	readonly hand: Hand;
	/** Each part that is laid and stays, added to as one does. */
	readonly kept: Stayed[];
	/** What each part still to lay was counted over. */
	readonly summed: readonly Summed[];
}

/**
 * Lays each part still to lay in turn as one scratch, makes sure
 * the disk holds it, writes down that it is laid and takes it away;
 * answers the first that isn't laid to its end, which stays with
 * each after it, or nothing.
 */
function laidFrom(folder: Folder, under: Under): Stayed | undefined {
	const { laying, next, hand, kept, summed } = under;
	for (const [at, part] of laying.parts.slice(next).entries()) {
		const path = folder.said(part);
		const before = hand.into.stands();
		const most = laying.bounds?.entries ?? PART_BOUNDS.entries;
		// What it held is listed while it is still open, for the count a
		// run in no fence makes of it once it is gone
		// (scratch-part-counted.ts).
		const listed = (fd: number) => listPart(laying.record, part, { fd, most });
		let ended = laidAs(folder, part, summed[at], hand.into, listed);
		if (ended === undefined && hand.synced?.(laying.scratch) === false) {
			// What stands of the part is laid over a file at a time: each
			// file holds its bytes already, and is flushed where it stands.
			hand.into.said([]);
			Object.assign(hand, handOn(laying, before, undefined));
			ended = laidAs(folder, part, summed[at], hand.into, listed);
		}
		if (ended !== undefined) return { path, why: ended };
		const stands = hand.into.stands();
		const holds = stands.stayed.length > before.stayed.length;
		const also = { path, needed: false, bytes: part.bytes };
		if (holds) kept.push({ ...also, why: HOLDS_WHAT_STAYED });
		const written = () =>
			remember(laying.record, laying.parts, {
				next: next + at + 1,
				stands,
				kept,
			});
		try {
			written();
		} catch (error) {
			const why = `it was laid, and that couldn't be written down here (${messageOf(error)}), ${STAYS}`;
			return { path, why };
		}
		if (holds) continue;
		try {
			rmSync(join(folder.within, part.file), { force: true });
			laying.took?.(part);
		} catch (error) {
			const why = `it was laid and couldn't be taken away (${errnoOf(error) ?? messageOf(error)}), so it stays here`;
			kept.push({ ...also, why });
			try {
				written();
			} catch {
				// It is said this once; an arrival asked again takes it away.
			}
		}
	}
	return undefined;
}

/**
 * Lays `part` from `folder` where it is the file `summed` was
 * counted over; answers why it wasn't laid to its end, or nothing.
 * One laid to its end is handed to `listed` while it is still open.
 */
function laidAs(
	folder: Folder,
	part: Part,
	summed: Summed | undefined,
	into: ReturnType<typeof layingInto>,
	listed: (fd: number) => void,
): string | undefined {
	const fd = openedIn(folder, part);
	if (fd === NOT_HERE) {
		return "it was here when its sum was counted and is gone since, so no part after it was laid, and each stays here";
	}
	if (typeof fd === "string") return `${fd}, ${STAYS}`;
	try {
		const ended = isSummed(fd, summed)
			? into.lay({ fd, size: part.bytes })
			: "it was written since its sum was counted";
		if (ended === undefined) listed(fd);
		return ended === undefined ? undefined : `${ended}, ${STAYS}`;
	} finally {
		closeSync(fd);
	}
}
