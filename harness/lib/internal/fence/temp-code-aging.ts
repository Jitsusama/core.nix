/**
 * Keeping the compiled code pis share in the temporary folder bounded.
 * jiti keeps each file it compiles in the temporary folder's `jiti`,
 * named for the file's whole path, and never removes one. Every tree
 * and every install of the harness lies at a path of its own, so each
 * adds a set of a few thousand, and every hypha's temporary folder
 * links to the one cache (quest-workflow's scratch.ts). On 18 December
 * 2026 one cloud machine's held 410,550 files and 4.0 GB, none older
 * than three days, and another's 1.6 million.
 *
 * The rule: a file there neither read nor written for a week goes, and
 * while the files there hold more than 2 GiB on the disk, the least
 * lately read or written go first until they hold no more, but never
 * one read or written within the hour. So a file a pi is writing
 * stays, and a miss costs the next pi to load that file a compile and
 * a write. The week is the plain rule, and is all that bites on a
 * machine a person works at. The 2 GiB is what holds a machine that
 * lays many trees a day, where a week of them is several times that.
 * A read moves a file's time on the disks measured (ext4 mounted
 * relatime moves it once a day, a tmpfs at every read); on one that
 * moves none, a file in use goes a week after it was written, or
 * sooner past the 2 GiB, and is compiled again.
 *
 * Only a plain file named as jiti names a compiled one is taken. A
 * link is never followed and never removed, no folder in the cache is
 * entered, and a cache that is itself a link, or another account's,
 * is left whole. Each removal looks first that the folder walked still
 * stands at its name. What stays open is the instant between that
 * look and the removal, and the one between jiti finding a file and
 * reading it: a pi that loads a file unused for a week in that instant
 * fails that import.
 *
 * One pass runs on a machine at a time: a pass holds the folder by a
 * file in it, made only where none stands, and a hold an hour old was
 * left by a pass that died and is taken over. A pass is due an hour
 * after the last began, as its stamp in the folder says, and takes a
 * bounded amount (files/pass.ts): a cache far past its bound drains
 * over hours, 20,000 files or 256 MiB at each. The stamp keeps what
 * the last pass took and what it left.
 *
 * The walk asks the disk of every file and holds its thread while it
 * does, about two seconds for a million files, so it is run in a
 * process of its own (scripts/age-temp-code.ts), never on a host's.
 */

import { randomUUID } from "node:crypto";
import {
	lstatSync,
	opendirSync,
	renameSync,
	type Stats,
	unlinkSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { errnoOf } from "../files/errno.ts";
import {
	lastPass,
	PASS_MOST,
	type PassBudget,
	passFull,
	passHeldOff,
	stampPass,
	TAKEN_UP_AFTER_MS,
} from "../files/pass.ts";

/** How long a compiled file may lie unread and unwritten. */
export const IDLE_IN_TEMP_MS = 7 * 24 * 60 * 60 * 1000;

/** The most the compiled files may hold on the disk. */
export const TEMP_CODE_MOST_BYTES = 2 * 1024 ** 3;

/** How long after one pass began the next is due. */
export const AGE_TEMP_EVERY_MS = 60 * 60 * 1000;

/** How lately a file was read or written for no pass to take it. */
export const USED_LATELY_MS = 60 * 60 * 1000;

/** The file that says when the folder was last walked, and what went. */
const STAMP = ".aged.json";

/** The file a pass holds the folder by while it runs. */
const HOLD = ".aging";

/**
 * A compiled file as jiti names one: the source's folder and name, a
 * mark for each way it was compiled, eight hex digits of a hash of its
 * path, and the kind of module.
 */
const COMPILED = /\.[0-9a-f]{8}\.(?:mjs|cjs)x?$/u;

/** How many entries the listing asks the disk for at a time. */
const LISTED_AT_ONCE = 1024;

const MINUTE_MS = 60 * 1000;
const MIB = 1024 ** 2;

/** The stamp of the pass over the compiled code kept in `folder`. */
export function agedTempCodeStamp(folder: string): string {
	return join(folder, STAMP);
}

/** Why a pass walked nothing. */
type NotWalked = "no-folder" | "held-off" | "held";

/** What a pass did: whether it walked, what it removed and what it left. */
export interface TempCodeAged {
	readonly walked: boolean;
	/** Said where it walked nothing. */
	readonly why?: NotWalked;
	/** Files removed, and the bytes the disk held for them. */
	readonly removed: number;
	readonly bytes: number;
	/** Compiled files left, and the bytes the disk holds for them. */
	readonly left: number;
	readonly leftBytes: number;
	/** Said where it stopped at the most a pass takes, more left or not. */
	readonly full?: true;
}

/** When a pass runs and what it takes; the defaults are the product's. */
export interface TempCodeAging {
	readonly now?: number;
	readonly idleMs?: number;
	readonly everyMs?: number;
	/** The most the compiled files may hold on the disk. */
	readonly mostBytes?: number;
	/** The most one pass takes before it stops. */
	readonly most?: PassBudget;
}

/** The folder a pass walks, as it stood when the pass began. */
interface Walked {
	readonly path: string;
	readonly dev: number;
	readonly ino: number;
}

/**
 * The folder at `path` where it is a folder itself, never a link to
 * one, and this account's; nothing otherwise.
 */
function ownFolder(path: string): Walked | undefined {
	try {
		const seen = lstatSync(path, { throwIfNoEntry: false });
		if (!seen?.isDirectory()) return undefined;
		if (process.getuid && seen.uid !== process.getuid()) return undefined;
		return { path, dev: seen.dev, ino: seen.ino };
	} catch {
		// Past a folder that can't be searched: no cache to walk.
		return undefined;
	}
}

/**
 * Whether a pass over `folder` is due at `now`: a folder of this
 * account's stands there, and no pass began within the hour. One read
 * of a small file, for whatever starts the pass.
 */
export async function tempCodePassDue(
	folder: string,
	now: number,
	everyMs: number = AGE_TEMP_EVERY_MS,
): Promise<boolean> {
	if (ownFolder(folder) === undefined) return false;
	return !passHeldOff(await lastPass(agedTempCodeStamp(folder)), now, everyMs);
}

/**
 * Hold `folder` for one pass: what lets the hold go, or nothing where
 * another pass holds it. A hold older than an hour was left by a pass
 * that died, and is taken over by one caller alone, since a second
 * finds nothing to rename.
 */
function heldFor(folder: string, now: number): (() => void) | undefined {
	const hold = join(folder, HOLD);
	for (const first of [true, false]) {
		try {
			// Made only where nothing stands, a link included.
			writeFileSync(hold, `${process.pid}\n`, { flag: "wx", mode: 0o600 });
			const mine = lstatSync(hold).ino;
			return () => {
				try {
					if (lstatSync(hold).ino === mine) unlinkSync(hold);
				} catch {
					// Taken over meanwhile, or gone: nothing of this pass's to let go.
				}
			};
		} catch (error) {
			if (errnoOf(error) !== "EEXIST" || !first) return undefined;
		}
		try {
			if (now - lstatSync(hold).mtimeMs < TAKEN_UP_AFTER_MS) return undefined;
			const aside = `${hold}.${randomUUID()}`;
			renameSync(hold, aside);
			unlinkSync(aside);
		} catch {
			// Let go or taken over meanwhile: that pass has the folder.
			return undefined;
		}
	}
	return undefined;
}

/**
 * Remove from `path`, the compiled code pis share in a temporary
 * folder, each file neither read nor written within `idleMs` of `now`,
 * and then the least lately used past `mostBytes`, unless a pass began
 * within `everyMs` or another holds the folder. It stops once it has
 * taken `most`. Never rejects: what can't be read or removed is left
 * for the next pass. The walk holds the thread it runs on.
 */
export async function ageTempCode(
	path: string,
	how: TempCodeAging = {},
): Promise<TempCodeAged> {
	const now = how.now ?? Date.now();
	const none = (why: NotWalked): TempCodeAged => ({
		walked: false,
		why,
		removed: 0,
		bytes: 0,
		left: 0,
		leftBytes: 0,
	});
	const folder = ownFolder(path);
	if (folder === undefined) return none("no-folder");
	const stamp = agedTempCodeStamp(path);
	const heldOff = async () =>
		passHeldOff(await lastPass(stamp), now, how.everyMs ?? AGE_TEMP_EVERY_MS);
	if (await heldOff()) return none("held-off");
	const letGo = heldFor(path, now);
	if (letGo === undefined) return none("held");
	try {
		// Asked again under the hold: a pass may have run between the
		// first ask and the hold.
		if (await heldOff()) return none("held-off");
		// Stamped before the walk, so whatever asks next finds a pass
		// begun. A stamp that can't be put holds nothing off and the pass
		// walks all the same: a disk with no room is when it is most owed.
		await stampPass(stamp, { began: now }).catch(() => undefined);
		const pass: Pass = {
			folder,
			now,
			idleBefore: now - (how.idleMs ?? IDLE_IN_TEMP_MS),
			mostBytes: how.mostBytes ?? TEMP_CODE_MOST_BYTES,
			most: how.most ?? PASS_MOST,
			took: { entries: 0, bytes: 0 },
			left: { entries: 0, bytes: 0 },
		};
		try {
			const usedIn = takeIdle(pass);
			if (pass.left.bytes > pass.mostBytes) takeLeastUsed(pass, usedIn);
		} catch {
			// The listing failed part-way: what it had not given waits for
			// the next pass, and what was taken stays counted.
		}
		const full = passFull(pass.took, pass.most) ? { full: true as const } : {};
		const counts = {
			removed: pass.took.entries,
			bytes: pass.took.bytes,
			left: pass.left.entries,
			leftBytes: pass.left.bytes,
			...full,
		};
		// Without it the stamp of its start stands, as a pass cut short.
		await stampPass(stamp, { began: now, ended: Date.now(), ...counts }).catch(
			() => undefined,
		);
		return { walked: true, ...counts };
	} finally {
		letGo();
	}
}

/** What a pass goes by, and what it has taken and left so far. */
interface Pass {
	readonly folder: Walked;
	readonly now: number;
	/** Files last used before this moment go, however little is held. */
	readonly idleBefore: number;
	readonly mostBytes: number;
	readonly most: PassBudget;
	readonly took: { entries: number; bytes: number };
	readonly left: { entries: number; bytes: number };
}

/** When a file was last read or written. */
function usedAt(seen: Stats): number {
	return Math.max(seen.atimeMs, seen.mtimeMs);
}

/** What the disk holds for a file, or its length where the disk says none. */
function onDisk(seen: Stats): number {
	return seen.blocks > 0 ? seen.blocks * 512 : seen.size;
}

/**
 * Give `each` every plain file in the pass's folder that jiti named,
 * with what the disk says of it, read as the listing goes: a folder
 * has held over a million names. A link, a folder and any other name
 * are passed by.
 */
function eachCompiled(
	pass: Pass,
	each: (at: string, seen: Stats) => void,
): void {
	const listing = opendirSync(pass.folder.path, { bufferSize: LISTED_AT_ONCE });
	try {
		for (
			let entry = listing.readSync();
			entry !== null;
			entry = listing.readSync()
		) {
			if (!COMPILED.test(entry.name)) continue;
			const at = join(pass.folder.path, entry.name);
			const seen = lstatSync(at, { throwIfNoEntry: false });
			if (seen?.isFile()) each(at, seen);
		}
	} finally {
		listing.closeSync();
	}
}

/**
 * Remove the file at `at`, holding `bytes`, if the pass may still
 * take and the folder walked still stands at its name; whether it
 * went.
 */
function taken(pass: Pass, at: string, bytes: number): boolean {
	if (passFull(pass.took, pass.most)) return false;
	try {
		// A removal goes by the file's path, so a folder swapped for a
		// link since the walk began would lead it elsewhere.
		const stands = lstatSync(pass.folder.path);
		if (stands.dev !== pass.folder.dev || stands.ino !== pass.folder.ino)
			return false;
		unlinkSync(at);
	} catch {
		// Gone meanwhile, or not to be removed: left for the next pass.
		return false;
	}
	pass.took.entries += 1;
	pass.took.bytes += bytes;
	return true;
}

/**
 * Remove each compiled file unused since before the pass's week, and
 * count what is left: the bytes held by the files last used in each
 * minute, by that minute.
 */
function takeIdle(pass: Pass): Map<number, number> {
	const usedIn = new Map<number, number>();
	eachCompiled(pass, (at, seen) => {
		const used = usedAt(seen);
		const bytes = onDisk(seen);
		if (used < pass.idleBefore && taken(pass, at, bytes)) return;
		pass.left.entries += 1;
		pass.left.bytes += bytes;
		const minute = Math.floor(used / MINUTE_MS);
		usedIn.set(minute, (usedIn.get(minute) ?? 0) + bytes);
	});
	return usedIn;
}

/**
 * The moment from which every file used since stays, for those kept to
 * hold no more than `mostBytes`: the end of the latest minute whose
 * files, with all used after them, would pass it.
 */
function keptFrom(usedIn: ReadonlyMap<number, number>, mostBytes: number) {
	let kept = 0;
	for (const minute of [...usedIn.keys()].sort((a, b) => b - a)) {
		kept += usedIn.get(minute) ?? 0;
		if (kept > mostBytes) return (minute + 1) * MINUTE_MS;
	}
	return 0;
}

/**
 * Remove the least lately used of what the first walk left, down to
 * what the folder may hold, sparing each used within the hour.
 */
function takeLeastUsed(pass: Pass, usedIn: ReadonlyMap<number, number>): void {
	const before = Math.min(
		keptFrom(usedIn, pass.mostBytes),
		pass.now - USED_LATELY_MS,
	);
	eachCompiled(pass, (at, seen) => {
		const bytes = onDisk(seen);
		if (usedAt(seen) >= before || !taken(pass, at, bytes)) return;
		pass.left.entries -= 1;
		pass.left.bytes -= bytes;
	});
}

/** Why a pass walked nothing, as its line says it, ending on what comes next. */
const NOT_WALKED: Record<NotWalked, string> = {
	"no-folder":
		"no folder of this account's stands there; a pi that compiles makes one",
	"held-off":
		"a pass began there within the hour; the next start of this program after that takes its turn",
	held: `another pass is at work there; its stamp, ${STAMP} in that folder, says what it took`,
};

/** One line saying what a pass over `folder` did. */
export function tempCodeLine(folder: string, aged: TempCodeAged): string {
	if (!aged.walked) {
		return `${folder}: nothing removed, since ${NOT_WALKED[aged.why ?? "no-folder"]}`;
	}
	const held = (files: number, bytes: number) =>
		`${files} ${files === 1 ? "file" : "files"} and ${Math.round(bytes / MIB)} MiB`;
	const said = `${folder}: ${held(aged.removed, aged.bytes)} of compiled code removed, ${held(aged.left, aged.leftBytes)} left`;
	return aged.full
		? `${said}; it stopped at the most a pass takes, and the next takes more within the hour`
		: said;
}
