/**
 * Taking back one tree set aside whole, as far as a read of it allows.
 *
 * The tree is read where it stands (`checkout-read.ts`), and stays
 * unless nothing was written in it for its days and nothing works in
 * it. Every file that isn't its checkout's is then moved out
 * (`move-out.ts`), and how many went, and the room they took, is
 * written beside the folder they went to, so a sweep's count of what
 * stands moved out walks none of it. The tree is looked at once more,
 * and goes only where nothing began to work in it and no file
 * changed, came or went since the read.
 *
 * A tree about to be removed is first moved into a folder of the
 * take's own, `.going` in the kept-out folder, under its name and
 * four random bytes. A removal that stops part way then leaves what
 * the next run knows for its own and finishes. That folder is no name
 * a tree can be set aside under, which always ends in a hyphen and
 * eight hex digits, so no tree is ever taken for one half removed:
 * told by an ending of its own name, a tree cut as `x.going` would
 * have been.
 *
 * A move out that stopped is taken up again whatever the tree's
 * folders say by then, since the moving redates them. Its files still
 * count: one written since the move began starts the tree's days
 * again.
 *
 * Known wrong: a process that starts work in a tree between the second
 * look and the removal loses what it writes there, as it would in any
 * tree a sweep takes; and the way to the folder of trees set aside is
 * looked up by path, which holds while no fenced command can write
 * there, as none can where the fence binds back only the trees a
 * session holds.
 */

import { randomBytes } from "node:crypto";
import {
	lstatSync,
	renameSync,
	rmdirSync,
	unlinkSync,
	writeFileSync,
} from "node:fs";
import { basename, dirname, join } from "node:path";
import { removeTreeOff } from "../../../internal/files/remove-tree.ts";
import { count } from "../../../ui/count.ts";
import { resolvedPath } from "../in-use.ts";
import { readPlain } from "../plain-file.ts";
import { SWEEP_NUMBERS } from "../sweep-numbers.ts";
import {
	type Checkouts,
	checkoutsOf,
	GIT_WAS,
	readSetAside,
	type SetAsideRead,
} from "./checkout-read.ts";
import { measured, megabytes } from "./folders.ts";
import { heldBlobsOf } from "./held-blobs.ts";
import { isOwnFolder, messageOf, moveOut, ownFolderAt } from "./move-out.ts";

/** A day, in milliseconds. */
export const DAY_MS = 24 * 60 * 60 * 1000;

/**
 * {@link SWEEP_NUMBERS.setAsideDays} in milliseconds. The row there
 * says the number; this is no clock of its own.
 */
export const SET_ASIDE_HOLDS = SWEEP_NUMBERS.setAsideDays * DAY_MS;

/** {@link SWEEP_NUMBERS.checkoutMinutes} in milliseconds, likewise. */
const CHECKOUT_SLACK = SWEEP_NUMBERS.checkoutMinutes * 60 * 1000;

/** The folder, in the kept-out folder, a tree is moved into as it goes. */
export const GOING = ".going";

/** What the record of what was moved out of a tree is named, after its folder. */
const MOVED = ".moved";

/** What a take of one tree is given. */
export interface TakeAsk {
	/** The folder trees are set aside whole in. */
	dir: string;
	/** The folder beside it that what was no checkout's is moved out to. */
	keptOut: string;
	/**
	 * Which of `paths`, each a real path, a process works in. Nothing
	 * when the machine can't say, and then every tree stays.
	 */
	busyAmong?(
		paths: readonly string[],
	): Promise<ReadonlySet<string> | undefined>;
	/** How a tree is removed; the walk by descriptor where none is given. */
	remove?(path: string): Promise<void>;
	/** How many entries a count walks; the table's where none is given. */
	most?: number;
}

/** What a tree that went left moved out, and where. */
export interface KeptOut {
	/** The folder that holds every file moved out of it. */
	at: string;
	files: number;
	/** The first of them this run moved, by their paths in the tree. */
	paths: string[];
	/** How many more this run moved than `paths` names. */
	more?: number;
}

/** A tree set aside that a sweep took back. */
export interface TookAside {
	path: string;
	files: number;
	mb: number;
	why: string;
	keptOut?: KeptOut;
	/** Set where no repository stood to read, so its dates alone said which files were its checkout's. */
	unproven?: true;
}

/** What became of one tree a run came to. */
export type Taken = { took: TookAside } | { kept: string } | "waiting";

/** How many files were moved out to one folder, and the room they took. */
interface Moved {
	files: number;
	bytes: number;
}

/**
 * What was moved out to the folder at `out`, by the record beside it,
 * or nothing where none reads.
 */
export function movedTo(out: string): Moved | undefined {
	try {
		const said: unknown = JSON.parse(readPlain(`${out}${MOVED}`) ?? "");
		if (typeof said !== "object" || said === null) return undefined;
		const { files, bytes } = said as Record<string, unknown>;
		return typeof files === "number" && typeof bytes === "number"
			? { files, bytes }
			: undefined;
	} catch {
		// No record, or none that reads: the folder is walked instead.
		return undefined;
	}
}

/**
 * Add `files` and `bytes` to the record of what was moved out to
 * `out`. Where it can't be written whole the record goes, and the
 * count walks the folder again.
 */
function noteMoved(out: string, files: number, bytes: number): void {
	const record = `${out}${MOVED}`;
	const stood = lstatSync(record, { throwIfNoEntry: false }) !== undefined;
	const before = movedTo(out);
	const next = `${record}.${randomBytes(4).toString("hex")}`;
	try {
		// A record that stood and didn't read counted nothing, so adding
		// to nothing would say less than went.
		if (stood && before === undefined) throw new Error("it didn't read");
		const said: Moved = {
			files: (before?.files ?? 0) + files,
			bytes: (before?.bytes ?? 0) + bytes,
		};
		writeFileSync(next, `${JSON.stringify(said)}\n`, { flag: "wx" });
		renameSync(next, record);
	} catch {
		for (const path of [next, record]) {
			try {
				unlinkSync(path);
			} catch {
				// Never made, or gone already.
			}
		}
	}
}

/** Why a tree a process may work in stays, or nothing where none does. */
async function busyWhy(
	path: string,
	ask: TakeAsk,
): Promise<string | undefined> {
	const real = resolvedPath(path);
	const busy = await ask.busyAmong?.([real]);
	if (busy === undefined) {
		return "this machine can't say whether something works in it, so it stays";
	}
	return busy.has(real)
		? "something works in it, so it stays for now"
		: undefined;
}

/** Whether an earlier run began moving files out of the tree at `path`. */
export function begun(path: string, keptOut: string): boolean {
	try {
		return lstatSync(join(keptOut, basename(path), GIT_WAS)).isFile();
	} catch {
		// Nothing was ever moved out of it.
		return false;
	}
}

/**
 * Why the tree at `path` isn't as `read` found it, less the files
 * moved out since, or nothing where it is: something works in it by
 * now, or a file in it changed, came or went.
 */
async function changedWhy(
	path: string,
	read: SetAsideRead,
	mine: readonly string[],
	ask: TakeAsk,
): Promise<string | undefined> {
	const busy = await busyWhy(path, ask);
	if (busy !== undefined) return busy;
	const again = await readSetAside(path, CHECKOUT_SLACK);
	const same =
		again.whole === undefined &&
		again.outside.length === 0 &&
		again.within.length === mine.length &&
		mine.every((file) => again.seen.get(file) === read.seen.get(file));
	return same
		? undefined
		: "something was written in it while it was read, so it stays for the next run";
}

/**
 * Move the tree at `path` into the take's own folder and remove it
 * there. Throws where it couldn't be moved; says what is left, and
 * where, of one that moved and couldn't be removed whole.
 */
async function removed(
	path: string,
	ask: TakeAsk,
): Promise<string | undefined> {
	if (!isOwnFolder(ask.dir)) {
		throw new Error(`${ask.dir} is no folder of its own by now`);
	}
	if (!isOwnFolder(dirname(ask.keptOut))) {
		throw new Error(`${dirname(ask.keptOut)} is no folder of its own`);
	}
	ownFolderAt(ask.keptOut);
	const folder = join(ask.keptOut, GOING);
	ownFolderAt(folder);
	const going = join(
		folder,
		`${basename(path)}-${randomBytes(4).toString("hex")}`,
	);
	renameSync(path, going);
	try {
		await (ask.remove ?? removeTreeOff)(going);
	} catch (error) {
		return `it couldn't be removed (${messageOf(error)}); what is left of it is at ${going}`;
	}
	try {
		rmdirSync(folder);
	} catch {
		// Another tree's remains still lie in it.
	}
	return undefined;
}

/**
 * Take back the tree at `path`, as far as a read of it now allows.
 * `until` is asked while its files are hashed and moved out, and what
 * it answers ends the take there, for a later run to take up.
 */
export async function takeOne(
	path: string,
	now: number,
	ask: TakeAsk,
	until?: () => string | undefined,
): Promise<Taken> {
	let read: SetAsideRead;
	try {
		read = await readSetAside(path, CHECKOUT_SLACK);
	} catch (error) {
		return { kept: `it couldn't be read (${messageOf(error)}), so it stays` };
	}
	const out = join(ask.keptOut, basename(path));
	const resumed = begun(path, ask.keptOut);
	// A move out redates the folders it takes from and no file left in them.
	const age = now - (resumed ? read.newestFileMs : read.newestMs);
	if (age < -DAY_MS) {
		return {
			kept: "something in it is dated ahead of now, so its days can't be counted and it stays",
		};
	}
	if (age <= SET_ASIDE_HOLDS) return "waiting";
	if (read.whole !== undefined) {
		return { kept: `${read.whole}, so it stays whole` };
	}
	const busy = await busyWhy(path, ask);
	if (busy !== undefined) return { kept: busy };
	const blobs = heldBlobsOf(join(path, GIT_WAS));
	if (blobs !== undefined && "unread" in blobs) {
		return {
			kept: `the repository it was cut from couldn't be read (${blobs.unread}), so it stays`,
		};
	}
	let sorted: Checkouts;
	try {
		sorted = await checkoutsOf(path, read, blobs, until);
	} finally {
		blobs?.close();
	}
	if (sorted.stopped !== undefined) {
		return {
			kept: `the run stopped for ${sorted.stopped} while it was read, so it stays for a later run`,
		};
	}
	const these = count(sorted.out.length, "file");
	const one = sorted.out.length === 1;
	const wentOut =
		sorted.out.length === 0
			? ""
			: `; the ${these} that ${one ? "wasn't" : "weren't"} its checkout's ${one ? "is" : "are"} at ${out}`;
	if (sorted.out.length > 0) {
		const went = await moveOut(path, sorted.out, out, until);
		if (went.moved.length > 0) noteMoved(out, went.moved.length, went.bytes);
		if ("stuck" in went) {
			return {
				kept: `${went.moved.length} of ${these} that aren't its checkout's went to ${out}, but ${went.stuck} couldn't (${went.why}), so the rest stays`,
			};
		}
	}
	const changed = await changedWhy(path, read, sorted.mine, ask);
	if (changed !== undefined) return { kept: `${changed}${wentOut}` };
	let left: string | undefined;
	try {
		left = await removed(path, ask);
	} catch (error) {
		left = `it couldn't be removed (${messageOf(error)})`;
	}
	if (left !== undefined) return { kept: `${left}${wentOut}` };
	const still = `nothing written in it for ${count(Math.round(age / DAY_MS), "day")}`;
	const unproven = blobs === undefined;
	const byDates = unproven
		? ", by its dates alone: no repository stood to read"
		: "";
	const said = SWEEP_NUMBERS.keptOutPathsSaid;
	const earlier = resumed ? (movedTo(out)?.files ?? 0) : 0;
	const went =
		sorted.out.length > 0
			? `; ${these} that ${one ? "wasn't" : "weren't"} its checkout's went to ${out} first`
			: resumed
				? `; an earlier run moved what wasn't its checkout's to ${out}`
				: ", and it held only what its checkout wrote";
	return {
		took: {
			path,
			files: read.files,
			mb: megabytes(read.bytes),
			why: `${still}${went}${byDates}`,
			...(sorted.out.length === 0 && !resumed
				? {}
				: {
						keptOut: {
							at: out,
							files: Math.max(earlier, sorted.out.length),
							paths: sorted.out.slice(0, said),
							...(sorted.out.length > said
								? { more: sorted.out.length - said }
								: {}),
						},
					}),
			...(unproven ? { unproven: true as const } : {}),
		},
	};
}

/**
 * Finish removing the folder at `path`, one an earlier take moved
 * into its own folder and didn't see gone: everything in it was its
 * checkout's when that take looked, so it is read no more.
 */
export async function finish(path: string, ask: TakeAsk): Promise<Taken> {
	const busy = await busyWhy(path, ask);
	if (busy !== undefined) return { kept: busy };
	const held = await measured(path, ask.most);
	try {
		await (ask.remove ?? removeTreeOff)(path);
	} catch (error) {
		return {
			kept: `what an earlier removal left of it couldn't be removed either (${messageOf(error)})`,
		};
	}
	try {
		rmdirSync(dirname(path));
	} catch {
		// Another tree's remains still lie in it.
	}
	return {
		took: {
			path,
			files: held.files,
			mb: megabytes(held.bytes),
			why: "its removal had stopped part way",
		},
	};
}
