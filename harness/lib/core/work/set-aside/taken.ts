/**
 * What a sweep counts of the trees set aside whole, and takes back.
 *
 * A tree git won't read is set aside whole rather than removed
 * (`../stranded.ts`), every file kept, and until 16 December nothing
 * ever took one back or said how many stood. Every sweep that has its
 * turn now counts them: how many, their files and their megabytes,
 * each counted to a bound. One that paces its removals also takes a
 * tree back once nothing has been written in it for the days the
 * sweep's table gives (`setAsideDays`) and nothing works in it, by a
 * read that runs no git (`checkout-read.ts`):
 *
 * - every file that isn't its checkout's is first moved out, under its
 *   own path, to a folder of the tree's name beside the trees set
 *   aside (`move-out.ts`), and the line names them by path;
 * - then the tree is looked at once more, and goes only where nothing
 *   began to work in it and no file changed since the read;
 * - a tree that can't be read as a checkout at all stays whole, the
 *   line saying why.
 *
 * So nothing a checkout didn't write is ever removed here, and what a
 * checkout wrote is removed only where the repository it came from
 * holds it, or where no repository stands to ask.
 *
 * Each tree is read at its own take, not all of them first, so a take
 * goes by a read seconds old. A tree about to be removed is renamed
 * first to a name that says it is going, as the sweep names a tree it
 * takes: a removal that stops part way then leaves a folder the next
 * run knows for its own and finishes, whatever is left in it. A move
 * out that stopped is taken up again by the next run, whatever the
 * tree's dates say by then, since the moving itself redates its
 * folders. What is moved out is counted in every line after, with the
 * days its oldest folder has stood, and nothing here takes it.
 *
 * One run takes `setAsideTakes` trees and leaves the rest, said by
 * number, for the runs after: the trees that stood before this rule
 * did are all past their days at once.
 *
 * Known wrong: a process that starts work in a tree between the second
 * look and the removal loses what it writes there, as it would in any
 * tree a sweep takes; and the way to the folder of trees set aside is
 * looked up by path, which holds while no fenced command can write
 * there, as none can where the fence binds back only the trees a
 * session holds.
 */

import { randomBytes } from "node:crypto";
import { lstatSync, readdirSync, renameSync } from "node:fs";
import { basename, join } from "node:path";
import { removeTreeOff } from "../../../internal/files/remove-tree.ts";
import { count } from "../../../ui/count.ts";
import { resolvedPath } from "../in-use.ts";
import { oneLine } from "../stranded.ts";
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
import { isOwnFolder, messageOf, moveOut } from "./move-out.ts";

/** A day, in milliseconds. */
const DAY_MS = 24 * 60 * 60 * 1000;

/** {@link SWEEP_NUMBERS.setAsideDays} in milliseconds. */
const SET_ASIDE_HOLDS_MS = SWEEP_NUMBERS.setAsideDays * DAY_MS;

/** {@link SWEEP_NUMBERS.checkoutMinutes} in milliseconds. */
const CHECKOUT_SLACK_MS = SWEEP_NUMBERS.checkoutMinutes * 60 * 1000;

/** What a tree about to be removed is renamed to end with, then four random bytes. */
const GOING = ".going-";

/** Whether `name` ends as a tree this take was removing is named. */
function isGoing(name: string): boolean {
	return /\.going-[0-9a-f]{8}$/.test(name);
}

/** What a sweep is given to count and take the trees set aside. */
export interface SetAsideAsk {
	/** The folder trees are set aside whole in. */
	dir: string;
	/** The folder beside it that what was no checkout's is moved out to. */
	keptOut: string;
	/** Whether this run takes trees back, as one that paces its removals does. */
	takes: boolean;
	/** Now, in milliseconds since the epoch. */
	now?: number;
	/**
	 * Which of `paths`, each a real path, a process works in. Nothing
	 * when the machine can't say, and then every tree stays.
	 */
	busyAmong?(
		paths: readonly string[],
	): Promise<ReadonlySet<string> | undefined>;
	/** Why the run takes nothing more, asked before each tree. */
	standsDownFor?(): string | undefined;
	/** The pause a paced run makes before each tree it reads to take. */
	between?(): Promise<void>;
	/** How a tree is removed; the walk by descriptor where none is given. */
	remove?(path: string): Promise<void>;
	/** How many entries each folder is counted to; the table's where none is given. */
	most?: number;
}

/** What a tree that went left moved out, and where. */
export interface KeptOut {
	/** The folder that holds every file moved out of it. */
	at: string;
	files: number;
	/** The first of them, by their paths in the tree. */
	paths: string[];
	/** How many more there are than `paths` names. */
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

/** What stands moved out of trees that went, this run's and earlier ones'. */
export interface KeptOutStands {
	folders: number;
	files: number;
	mb: number;
	/** Set where it holds more than was counted. */
	more?: true;
	/** How many days its oldest folder has stood. */
	oldestDays: number;
}

/** What a sweep says of the trees set aside whole. */
export interface SetAsideSaid {
	/** How many stood as the run found them. */
	folders: number;
	files: number;
	mb: number;
	/** Set where they hold more than was counted. */
	more?: true;
	/** The days one stands before it may go. */
	days: number;
	/** How many stand under those days. */
	waiting?: number;
	/** How many this run left unread for a later one, having taken its share. */
	left?: number;
	took?: TookAside[];
	/** Those past their days that stay all the same, and why. */
	kept?: { path: string; why: string }[];
	keptOut?: KeptOutStands;
	/** Why the run stopped taking, where it was told to. */
	stoodDownFor?: string;
}

/**
 * The folders of their own in `dir`, in order; none where `dir` is no
 * folder of its own. Listed on the thread, as one short folder is, so
 * a run with no tree set aside waits on no read at all.
 */
function foldersIn(dir: string): string[] {
	if (!isOwnFolder(dir)) return [];
	try {
		return readdirSync(dir, { withFileTypes: true })
			.filter((entry) => entry.isDirectory())
			.map((entry) => join(dir, entry.name))
			.sort();
	} catch {
		// Unlisted, so nothing in it is counted or taken.
		return [];
	}
}

/** Why a tree a process may work in stays, or nothing where none does. */
async function busyWhy(
	path: string,
	ask: SetAsideAsk,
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

/**
 * Whether the tree at `path` was set aside, or had its top written,
 * within its days, by its own folder's dates alone: setting a tree
 * aside redates its folder, so one set aside this week is told so
 * with no walk of it.
 */
function youngByItsTop(path: string, now: number): boolean {
	try {
		const top = lstatSync(path);
		return now - Math.max(top.mtimeMs, top.ctimeMs) <= SET_ASIDE_HOLDS_MS;
	} catch {
		// Unread: the take's own read says why.
		return false;
	}
}

/** Whether an earlier run began moving files out of the tree at `path`. */
function begun(path: string, ask: SetAsideAsk): boolean {
	try {
		return lstatSync(join(ask.keptOut, basename(path), GIT_WAS)).isFile();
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
	ask: SetAsideAsk,
): Promise<string | undefined> {
	const busy = await busyWhy(path, ask);
	if (busy !== undefined) return busy;
	const again = await readSetAside(path, CHECKOUT_SLACK_MS);
	const same =
		again.whole === undefined &&
		again.outside.length === 0 &&
		again.within.length === mine.length &&
		mine.every((file) => again.seen.get(file) === read.seen.get(file));
	return same
		? undefined
		: "something was written in it while it was read, so it stays for the next run";
}

/** What became of one tree a run came to. */
type Taken = { took: TookAside } | { kept: string } | "waiting";

/** Take back the tree at `path`, as far as a read of it now allows. */
async function takeOne(
	path: string,
	now: number,
	ask: SetAsideAsk,
): Promise<Taken> {
	let read: SetAsideRead;
	try {
		read = await readSetAside(path, CHECKOUT_SLACK_MS);
	} catch (error) {
		return { kept: `it couldn't be read (${messageOf(error)}), so it stays` };
	}
	const age = now - read.newestMs;
	const resumed = age <= SET_ASIDE_HOLDS_MS;
	if (resumed && !begun(path, ask)) return "waiting";
	if (read.whole !== undefined) {
		return { kept: `${read.whole}, so it stays whole` };
	}
	const busy = await busyWhy(path, ask);
	if (busy !== undefined) return { kept: busy };
	const blobs = heldBlobsOf(join(path, GIT_WAS));
	let sorted: Checkouts;
	try {
		sorted = await checkoutsOf(path, read, blobs);
	} finally {
		blobs?.close();
	}
	const out = join(ask.keptOut, basename(path));
	const these = count(sorted.out.length, "file");
	const one = sorted.out.length === 1;
	const wentOut =
		sorted.out.length === 0
			? ""
			: `; the ${these} that ${one ? "wasn't" : "weren't"} its checkout's ${one ? "is" : "are"} at ${out}`;
	if (sorted.out.length > 0) {
		const went = await moveOut(path, sorted.out, out);
		if ("stuck" in went) {
			return {
				kept: `${went.moved.length} of ${these} that aren't its checkout's went to ${out}, but ${went.stuck} couldn't (${went.why}), so the rest stays`,
			};
		}
	}
	const changed = await changedWhy(path, read, sorted.mine, ask);
	if (changed !== undefined) return { kept: `${changed}${wentOut}` };
	const going = `${path}${GOING}${randomBytes(4).toString("hex")}`;
	let left = "";
	try {
		if (!isOwnFolder(ask.dir)) {
			throw new Error(`${ask.dir} is no folder of its own by now`);
		}
		renameSync(path, going);
		left = `; what is left of it is at ${going}`;
		await (ask.remove ?? removeTreeOff)(going);
	} catch (error) {
		return {
			kept: `it couldn't be removed (${messageOf(error)})${left}${wentOut}`,
		};
	}
	const still = resumed
		? "an earlier run began to take it"
		: `nothing written in it for ${count(Math.round(age / DAY_MS), "day")}`;
	const unproven = blobs === undefined;
	const byDates = unproven
		? ", by its dates alone: no repository stood to read"
		: "";
	const said = SWEEP_NUMBERS.keptOutPathsSaid;
	return {
		took: {
			path,
			files: read.files,
			mb: megabytes(read.bytes),
			why:
				sorted.out.length === 0
					? `${still}, and it held only what its checkout wrote${byDates}`
					: `${still}; ${these} that ${one ? "wasn't" : "weren't"} its checkout's went to ${out} first${byDates}`,
			...(sorted.out.length === 0
				? {}
				: {
						keptOut: {
							at: out,
							files: sorted.out.length,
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
 * Finish removing the folder at `path`, one an earlier take renamed
 * as going and didn't see gone: everything in it was its checkout's
 * when that take looked, so it is read no more.
 */
async function finish(path: string, ask: SetAsideAsk): Promise<Taken> {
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
	return {
		took: {
			path,
			files: held.files,
			mb: megabytes(held.bytes),
			why: "its removal had stopped part way",
		},
	};
}

/** What stands moved out in `keptOut`, or nothing where nothing does. */
async function keptOutStands(
	keptOut: string,
	now: number,
	most: number | undefined,
): Promise<KeptOutStands | undefined> {
	const folders = foldersIn(keptOut);
	if (folders.length === 0) return undefined;
	const held = await measured(keptOut, most);
	let oldest = now;
	for (const folder of folders) {
		const seen = lstatSync(folder, { throwIfNoEntry: false });
		if (seen === undefined) continue;
		// A folder's own date moves as files come to its top; its birth
		// doesn't, where the disk keeps one.
		const born = seen.birthtimeMs > 0 ? seen.birthtimeMs : seen.mtimeMs;
		oldest = Math.min(oldest, born, seen.mtimeMs);
	}
	return {
		folders: folders.length,
		files: held.files,
		mb: megabytes(held.bytes),
		...(held.more ? { more: true as const } : {}),
		oldestDays: Math.max(0, Math.floor((now - oldest) / DAY_MS)),
	};
}

/**
 * Count the trees set aside whole in `ask.dir` and, where the run
 * takes, take back those past their days as a read of each allows,
 * up to the run's share. Never throws for a tree: one that can't be
 * read or removed stays and is said.
 */
export async function sweepSetAside(ask: SetAsideAsk): Promise<SetAsideSaid> {
	const now = ask.now ?? Date.now();
	const stood = foldersIn(ask.dir);
	const said: SetAsideSaid = {
		folders: stood.length,
		files: 0,
		mb: 0,
		days: SWEEP_NUMBERS.setAsideDays,
	};
	let bytes = 0;
	for (const path of stood) {
		const held = await measured(path, ask.most);
		said.files += held.files;
		bytes += held.bytes;
		if (held.more) said.more = true;
	}
	said.mb = megabytes(bytes);
	if (ask.takes) {
		const took: TookAside[] = [];
		const kept: { path: string; why: string }[] = [];
		let waiting = 0;
		let left = 0;
		for (const path of stood) {
			const going = isGoing(basename(path));
			if (!going && youngByItsTop(path, now) && !begun(path, ask)) {
				waiting += 1;
				continue;
			}
			if (took.length === SWEEP_NUMBERS.setAsideTakes) {
				left += 1;
				continue;
			}
			const armed = ask.standsDownFor?.();
			if (armed !== undefined) {
				said.stoodDownFor = armed;
				break;
			}
			await ask.between?.();
			let taken: Taken;
			try {
				taken = await (going ? finish(path, ask) : takeOne(path, now, ask));
			} catch (error) {
				taken = {
					kept: `it couldn't be judged (${messageOf(error)}), so it stays`,
				};
			}
			if (taken === "waiting") waiting += 1;
			else if ("took" in taken) {
				// Whatever ran in a tree named it and all it holds.
				took.push({ ...taken.took, why: oneLine(taken.took.why) });
			} else kept.push({ path, why: oneLine(taken.kept) });
		}
		if (waiting > 0) said.waiting = waiting;
		if (left > 0) said.left = left;
		if (took.length > 0) said.took = took;
		if (kept.length > 0) said.kept = kept;
	}
	const out = await keptOutStands(ask.keptOut, now, ask.most);
	if (out !== undefined) said.keptOut = out;
	return said;
}
