/**
 * Keeping a folder of compiled code bounded by one pass: what nothing
 * read or wrote for the rule's time goes, and while what is left
 * holds more than the rule's most on the disk, the least lately read
 * or written go first until it holds no more, but never one read or
 * written within the rule's spare. A file removed is compiled again
 * by whatever loads it next, so a miss costs a compile and a write.
 *
 * Two caches go by it, each with a rule of its own: the one pi's
 * loader keeps in the temporary folder (fence/temp-code-aging.ts) and
 * the one node keeps in the login's runtime folder
 * (fence/compile-cache-sweep.ts).
 *
 * Only a plain file the rule names is taken. A link is never followed
 * and never removed, and a folder that is itself a link, or another
 * account's, is left whole. Where the rule says the cache keeps its
 * files in folders one level down, each such folder of this account's
 * on the same file system is walked too, none deeper, and one whose
 * every file went as unused goes with them, as does one that stood
 * empty and unchanged that long. Each removal looks first that the
 * folders walked still stand at their names. What stays open is the
 * instant between that look and the removal, and the one between a
 * loader finding a file and reading it, which costs what the cache's
 * own module says.
 *
 * One pass runs on a machine at a time: a pass holds the folder by a
 * file in it, made only where none stands, and a hold an hour old was
 * left by a pass that died and is taken over. Where the file system
 * has no room for that one file the pass walks unheld, since a full
 * folder is the one most owed a pass, and two passes at once take
 * nothing either would have left. A pass is due the
 * rule's time after the last began, as its stamp in the folder says,
 * and takes a bounded amount (pass.ts): a cache far past its bound
 * drains over several. The stamp keeps what the last pass took and
 * what it left.
 *
 * The walk asks the disk of every file and holds its thread while it
 * does, about two seconds for a million files, so it is run in a
 * process of its own (scripts/age-compiled-code.ts), never on a
 * host's.
 */

import { randomUUID } from "node:crypto";
import {
	lstatSync,
	opendirSync,
	renameSync,
	rmdirSync,
	type Stats,
	unlinkSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { errnoOf } from "./errno.ts";
import {
	lastPass,
	type PassBudget,
	passFull,
	passHeldOff,
	stampPass,
	TAKEN_UP_AFTER_MS,
} from "./pass.ts";

/** The file that says when the folder was last walked, and what went. */
const STAMP = ".aged.json";

/** The file a pass holds the folder by while it runs. */
const HOLD = ".aging";

/** How many entries the listing asks the disk for at a time. */
const LISTED_AT_ONCE = 1024;

const MINUTE_MS = 60 * 1000;
const MIB = 1024 ** 2;

/** What a pass over one cache goes by. */
export interface LeastUsedRule {
	/** How long a file may lie unread and unwritten. */
	readonly idleMs: number;
	/** The most the files may hold on the disk. */
	readonly mostBytes: number;
	/** How lately a file was read or written for no pass to take it. */
	readonly usedLatelyMs: number;
	/** How long after one pass began the next is due. */
	readonly everyMs: number;
	/** The most one pass takes before it stops. */
	readonly most: PassBudget;
	/** Whether a plain file of this name is one the cache's writer made. */
	readonly named: (name: string) => boolean;
	/**
	 * Said where the writer keeps its files in folders one level down
	 * as well: each is walked, and goes once every file in it has.
	 */
	readonly within?: true;
}

/** Why a pass walked nothing. */
type NotWalked = "no-folder" | "held-off" | "held";

/** What a pass did: whether it walked, what it removed and what it left. */
export interface LeastUsedAged {
	readonly walked: boolean;
	/** Said where it walked nothing. */
	readonly why?: NotWalked;
	/** Files removed, and the bytes the disk held for them. */
	readonly removed: number;
	readonly bytes: number;
	/** Files left, and the bytes the disk holds for them. */
	readonly left: number;
	readonly leftBytes: number;
	/** Folders one level down removed, each with nothing left in it. */
	readonly folders?: number;
	/** Said where it stopped at the most a pass takes, more left or not. */
	readonly full?: true;
}

/** A folder a pass walks, as it stood when the pass came to it. */
interface Walked {
	readonly path: string;
	readonly dev: number;
	readonly ino: number;
	/** When something was last put in it or taken from it. */
	readonly changed: number;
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
		return { path, dev: seen.dev, ino: seen.ino, changed: seen.mtimeMs };
	} catch {
		// Past a folder that can't be searched: no cache to walk.
		return undefined;
	}
}

/** What making a file fails with where the file system has no room. */
const NO_ROOM: ReadonlySet<string> = new Set(["ENOSPC", "EDQUOT"]);

/** The stamp of the pass over the compiled code kept in `folder`. */
export function leastUsedStamp(folder: string): string {
	return join(folder, STAMP);
}

/**
 * Whether a pass over `folder` is due at `now`: a folder of this
 * account's stands there, and no pass began within `everyMs`. One read
 * of a small file, for whatever starts the pass.
 */
export async function leastUsedDue(
	folder: string,
	now: number,
	everyMs: number,
): Promise<boolean> {
	if (ownFolder(folder) === undefined) return false;
	return !passHeldOff(await lastPass(leastUsedStamp(folder)), now, everyMs);
}

/**
 * Hold `folder` for one pass: what lets the hold go, or nothing where
 * another pass holds it. A hold older than an hour was left by a pass
 * that died, and is taken over by one caller alone, since a second
 * finds nothing to rename. Where the file system has no room for the
 * hold, the pass goes on with none to let go.
 */
function heldFor(folder: string, now: number): (() => void) | undefined {
	const hold = join(folder, HOLD);
	for (const first of [true, false]) {
		try {
			// Made only where nothing stands, a link included.
			writeFileSync(hold, "", { flag: "wx", mode: 0o600 });
			const mine = lstatSync(hold).ino;
			return () => {
				try {
					if (lstatSync(hold).ino === mine) unlinkSync(hold);
				} catch {
					// Taken over meanwhile, or gone: nothing of this pass's to let go.
				}
			};
		} catch (error) {
			const errno = errnoOf(error);
			if (errno !== undefined && NO_ROOM.has(errno)) return () => undefined;
			if (errno !== "EEXIST" || !first) return undefined;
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
 * Remove from the cache at `path` each file its `rule` names that was
 * neither read nor written within the rule's time of `now`, and then
 * the least lately used past the rule's most, unless a pass began
 * within the rule's interval or another holds the folder. It stops
 * once it has taken the most a pass may. Never rejects: what can't be
 * read or removed is left for the next pass. The walk holds the
 * thread it runs on.
 */
export async function ageLeastUsed(
	path: string,
	rule: LeastUsedRule,
	now: number = Date.now(),
): Promise<LeastUsedAged> {
	const none = (why: NotWalked): LeastUsedAged => ({
		walked: false,
		why,
		removed: 0,
		bytes: 0,
		left: 0,
		leftBytes: 0,
	});
	const folder = ownFolder(path);
	if (folder === undefined) return none("no-folder");
	const stamp = leastUsedStamp(path);
	const heldOff = async () =>
		passHeldOff(await lastPass(stamp), now, rule.everyMs);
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
			rule,
			now,
			idleBefore: now - rule.idleMs,
			took: { entries: 0, bytes: 0 },
			left: { entries: 0, bytes: 0 },
			folders: 0,
		};
		try {
			const usedIn = takeIdle(pass);
			if (pass.left.bytes > rule.mostBytes) takeLeastUsed(pass, usedIn);
		} catch {
			// The listing failed part-way: what it had not given waits for
			// the next pass, and what was taken stays counted.
		}
		const counts = {
			removed: pass.took.entries,
			bytes: pass.took.bytes,
			left: pass.left.entries,
			leftBytes: pass.left.bytes,
			...(pass.folders > 0 ? { folders: pass.folders } : {}),
			...(passFull(pass.took, rule.most) ? { full: true as const } : {}),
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
	readonly rule: LeastUsedRule;
	readonly now: number;
	/** Files last used before this moment go, however little is held. */
	readonly idleBefore: number;
	readonly took: { entries: number; bytes: number };
	readonly left: { entries: number; bytes: number };
	folders: number;
}

/** When a file was last read or written. */
function usedAt(seen: Stats): number {
	return Math.max(seen.atimeMs, seen.mtimeMs);
}

/** What the disk holds for a file, or its length where the disk says none. */
function onDisk(seen: Stats): number {
	return seen.blocks > 0 ? seen.blocks * 512 : seen.size;
}

/** A file a pass may take: where it lies, and what the disk says of it. */
interface Listed {
	readonly at: string;
	readonly seen: Stats;
	/** The folder it lies in, the pass's own or one a level down. */
	readonly within: Walked;
}

/**
 * Give `each` every plain file in `within` that the rule names, with
 * what the disk says of it, read as the listing goes: a folder has
 * held over two million names. A link and any other name are passed
 * by, and so is a folder, but one a level down where the rule says the
 * cache keeps files there, which is given to `entered` in its turn.
 */
function eachIn(
	pass: Pass,
	within: Walked,
	each: (file: Listed) => void,
	entered?: (folder: Walked) => void,
): void {
	const top = within === pass.folder;
	const listing = opendirSync(within.path, { bufferSize: LISTED_AT_ONCE });
	try {
		for (
			let entry = listing.readSync();
			entry !== null;
			entry = listing.readSync()
		) {
			// The pass's own two files, which no writer of a cache makes.
			if (top && (entry.name === STAMP || entry.name === HOLD)) continue;
			const at = join(within.path, entry.name);
			if (entry.isDirectory()) {
				const down = top && pass.rule.within ? ownFolder(at) : undefined;
				// One on another file system is no part of this cache.
				if (down !== undefined && down.dev === within.dev) entered?.(down);
				continue;
			}
			if (!pass.rule.named(entry.name)) continue;
			const seen = lstatSync(at, { throwIfNoEntry: false });
			if (seen?.isFile()) each({ at, seen, within });
		}
	} finally {
		listing.closeSync();
	}
}

/** Whether `folder` still stands at its name as the pass came to it. */
function stands(folder: Walked): boolean {
	const now = lstatSync(folder.path);
	return now.dev === folder.dev && now.ino === folder.ino;
}

/**
 * Remove `file`, if the pass may still take and the folders walked
 * still stand at their names; whether it went.
 */
function taken(pass: Pass, file: Listed): boolean {
	if (passFull(pass.took, pass.rule.most)) return false;
	try {
		// A removal goes by the file's path, so a folder swapped for a
		// link since the walk began would lead it elsewhere.
		if (!stands(pass.folder)) return false;
		if (file.within !== pass.folder && !stands(file.within)) return false;
		unlinkSync(file.at);
	} catch {
		// Gone meanwhile, or not to be removed: left for the next pass.
		return false;
	}
	pass.took.entries += 1;
	pass.took.bytes += onDisk(file.seen);
	return true;
}

/**
 * Remove each file unused since before the pass's time, and each
 * folder a level down that held nothing else, and count what is left:
 * the bytes held by the files last used in each minute, by that
 * minute.
 */
function takeIdle(pass: Pass): Map<number, number> {
	const usedIn = new Map<number, number>();
	/** Take `file` where it is idle; whether it stays. */
	const stays = (file: Listed): boolean => {
		const used = usedAt(file.seen);
		if (used < pass.idleBefore && taken(pass, file)) return false;
		const bytes = onDisk(file.seen);
		pass.left.entries += 1;
		pass.left.bytes += bytes;
		const minute = Math.floor(used / MINUTE_MS);
		usedIn.set(minute, (usedIn.get(minute) ?? 0) + bytes);
		return true;
	};
	eachIn(pass, pass.folder, stays, (down) => {
		let kept = 0;
		let went = 0;
		try {
			eachIn(pass, down, (file) => {
				if (stays(file)) kept += 1;
				else went += 1;
			});
		} catch {
			// Unreadable part-way: what it had not given waits, and the
			// folder with it.
			return;
		}
		// Unused whole: every file in it went as unused just now, or it
		// stood empty and unchanged for as long.
		if (kept === 0 && (went > 0 || down.changed < pass.idleBefore))
			removeEmptied(pass, down);
	});
	return usedIn;
}

/** Remove `down`, a folder of the cache's, where nothing is left in it. */
function removeEmptied(pass: Pass, down: Walked): void {
	try {
		if (!stands(pass.folder) || !stands(down)) return;
		// Only an empty folder goes: a name the rule passed by keeps it.
		rmdirSync(down.path);
		pass.folders += 1;
	} catch {
		// Something is in it, or it went already: left as it is.
	}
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
 * what the cache may hold, sparing each used within the rule's spare.
 */
function takeLeastUsed(pass: Pass, usedIn: ReadonlyMap<number, number>): void {
	const before = Math.min(
		keptFrom(usedIn, pass.rule.mostBytes),
		pass.now - pass.rule.usedLatelyMs,
	);
	const least = (file: Listed) => {
		if (usedAt(file.seen) >= before || !taken(pass, file)) return;
		pass.left.entries -= 1;
		pass.left.bytes -= onDisk(file.seen);
	};
	eachIn(pass, pass.folder, least, (down) => {
		try {
			eachIn(pass, down, least);
		} catch {
			// Unreadable part-way: what it had not given waits.
		}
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
export function leastUsedLine(folder: string, aged: LeastUsedAged): string {
	if (!aged.walked) {
		return `${folder}: nothing removed, since ${NOT_WALKED[aged.why ?? "no-folder"]}`;
	}
	const held = (files: number, bytes: number) =>
		`${files} ${files === 1 ? "file" : "files"} and ${Math.round(bytes / MIB)} MiB`;
	const emptied = aged.folders
		? `, ${aged.folders} ${aged.folders === 1 ? "folder" : "folders"} with nothing left in ${aged.folders === 1 ? "it" : "them"} removed`
		: "";
	const said = `${folder}: ${held(aged.removed, aged.bytes)} of compiled code removed${emptied}, ${held(aged.left, aged.leftBytes)} left`;
	return aged.full
		? `${said}; it stopped at the most a pass takes, and the next takes more within the hour`
		: said;
}
