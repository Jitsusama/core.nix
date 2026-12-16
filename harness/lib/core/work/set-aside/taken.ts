/**
 * What a sweep counts of the trees set aside whole, and takes back.
 *
 * A tree git won't read is set aside whole rather than removed
 * (`../stranded.ts`), every file kept, and until 16 December nothing
 * ever took one back or said how many stood. Every sweep that has its
 * turn now counts them in its line: how many, their files and their
 * megabytes. One that paces its removals also takes a tree back once
 * nothing has been written in it for the days the sweep's table gives
 * (`setAsideDays`), nothing works in it, and a read that runs no git
 * (`checkout-read.ts`) shows what it holds:
 *
 * - a checkout's files alone, and the tree goes;
 * - some file that is no checkout's, and each such file is first moved
 *   out, under its own path, to a folder of the tree's name beside the
 *   trees set aside, with a copy of the `.git-was` that names the
 *   repository it was cut from; the line names them by path; then the
 *   rest goes. A file is moved rather than copied, so a tree that is
 *   mostly a build's output costs the disk nothing more as it goes; a
 *   move across volumes copies and then removes (`move-file.ts`);
 * - or that it can't be read as a checkout at all, and it stays whole,
 *   the line saying why.
 *
 * A file that won't move out leaves the rest where it was, said with
 * where the others went, and the next run takes it up from there: what
 * was moved is no longer in the tree, and the copy of `.git-was` is
 * made once. What is moved out is counted in every line after and
 * never taken: it is work nothing else holds.
 *
 * Known wrong: a build's output written after the checkout is no
 * checkout's by this read, so a tree that was built in leaves its
 * output moved out rather than gone; and a process that starts work in
 * a tree between the look for one and the removal loses what it writes
 * there, as it would in any tree a sweep takes.
 */

import {
	constants,
	copyFileSync,
	lstatSync,
	mkdirSync,
	readdirSync,
} from "node:fs";
import { basename, dirname, join } from "node:path";
import { moveFile } from "../../../internal/files/move-file.ts";
import { removeTreeOff } from "../../../internal/files/remove-tree.ts";
import { count } from "../../../ui/count.ts";
import { resolvedPath } from "../in-use.ts";
import { plainWords } from "../stranded.ts";
import { SWEEP_NUMBERS } from "../sweep-numbers.ts";
import {
	GIT_WAS,
	notCheckouts,
	readSetAside,
	type SetAsideRead,
} from "./checkout-read.ts";
import { measured, megabytes } from "./folders.ts";
import { heldBlobsOf } from "./held-blobs.ts";

/** A day, in milliseconds. */
const DAY_MS = 24 * 60 * 60 * 1000;

/** {@link SWEEP_NUMBERS.setAsideDays} in milliseconds. */
const SET_ASIDE_HOLDS_MS = SWEEP_NUMBERS.setAsideDays * DAY_MS;

/** {@link SWEEP_NUMBERS.checkoutMinutes} in milliseconds. */
const CHECKOUT_SLACK_MS = SWEEP_NUMBERS.checkoutMinutes * 60 * 1000;

/** What a sweep is given to count and take the trees set aside. */
export interface SetAsideAsk {
	/** The folder trees are set aside whole in. */
	dir: string;
	/** The folder what one held that was no checkout's is moved out to. */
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
	/** How a tree is removed; the walk by descriptor where none is given. */
	remove?(path: string): Promise<void>;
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
}

/** What a sweep says of the trees set aside whole. */
export interface SetAsideSaid {
	/** How many stood as the run found them. */
	folders: number;
	files: number;
	mb: number;
	/** The days one stands before it may go. */
	days: number;
	/** How many stand under those days. */
	waiting?: number;
	took?: TookAside[];
	/** Those past their days that stay all the same, and why. */
	kept?: { path: string; why: string }[];
	/** What stands moved out of trees that went, this run's and earlier ones'. */
	keptOut?: { folders: number; files: number; mb: number };
	/** Why the run stopped taking, where it was told to. */
	stoodDownFor?: string;
}

/** A tree set aside, as one run read it. */
interface Stood {
	path: string;
	/** What it holds, or why that couldn't be read. */
	read: SetAsideRead | { unread: string };
}

/** Whether a folder of its own, no link to one, stands at `path`. */
function isOwnFolder(path: string): boolean {
	try {
		return lstatSync(path).isDirectory();
	} catch {
		// Nothing there.
		return false;
	}
}

/** What a thrown thing says, as one plain line. */
function messageOf(error: unknown): string {
	return plainWords(error instanceof Error ? error.message : String(error));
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

/** How one file's move out of a tree ended. */
type MovedOut =
	| { moved: string[] }
	| { moved: string[]; stuck: string; why: string };

/**
 * Move each of `paths` out of `tree` to the same path under `out`,
 * a copy of the tree's `.git-was` made there first, stopping at the
 * first that won't go.
 */
function moveOut(
	tree: string,
	paths: readonly string[],
	out: string,
): MovedOut {
	const moved: string[] = [];
	let at = GIT_WAS;
	try {
		mkdirSync(out, { recursive: true });
		if (!isOwnFolder(dirname(out)) || !isOwnFolder(out)) {
			throw new Error(`${out} is no folder of its own`);
		}
		try {
			copyFileSync(
				join(tree, GIT_WAS),
				join(out, GIT_WAS),
				constants.COPYFILE_EXCL,
			);
		} catch (error) {
			// Made by the run that began this move: once is enough.
			if (
				!(error instanceof Error && "code" in error && error.code === "EEXIST")
			) {
				throw error;
			}
		}
		for (const path of paths) {
			at = path;
			const to = join(out, path);
			mkdirSync(dirname(to), { recursive: true });
			if (lstatSync(to, { throwIfNoEntry: false }) !== undefined) {
				throw new Error(`something already stands at ${to}`);
			}
			moveFile(join(tree, path), to);
			moved.push(path);
		}
	} catch (error) {
		return { moved, stuck: at, why: messageOf(error) };
	}
	return { moved };
}

/** What became of one tree past its days. */
type Taken = { took: TookAside } | { kept: string };

/** Take back the tree `stood`, as far as its read allows. */
async function take(
	stood: Stood & { read: SetAsideRead },
	days: number,
	ask: SetAsideAsk,
): Promise<Taken> {
	const { path, read } = stood;
	if (read.whole !== undefined)
		return { kept: `${read.whole}, so it stays whole` };
	const busy = await busyWhy(path, ask);
	if (busy !== undefined) return { kept: busy };
	const blobs = heldBlobsOf(join(path, GIT_WAS));
	let unheld: string[];
	try {
		unheld = await notCheckouts(path, read.later, blobs);
	} finally {
		blobs?.close();
	}
	const out = join(ask.keptOut, basename(path));
	const these = count(unheld.length, "file");
	if (unheld.length > 0) {
		const went = moveOut(path, unheld, out);
		if ("stuck" in went) {
			return {
				kept: `${went.moved.length} of ${these} that aren't its checkout's went to ${out}, but ${went.stuck} couldn't (${went.why}), so the rest stays`,
			};
		}
	}
	try {
		await (ask.remove ?? removeTreeOff)(path);
	} catch (error) {
		const left =
			unheld.length === 0
				? ""
				: `; the ${these} that ${unheld.length === 1 ? "wasn't" : "weren't"} its checkout's ${unheld.length === 1 ? "is" : "are"} at ${out}`;
		return { kept: `it couldn't be removed (${messageOf(error)})${left}` };
	}
	const still = `nothing written in it for ${count(days, "day")}`;
	const said = SWEEP_NUMBERS.keptOutPathsSaid;
	return {
		took: {
			path,
			files: read.files,
			mb: megabytes(read.bytes),
			why:
				unheld.length === 0
					? `${still}, and it held only what its checkout wrote`
					: `${still}; ${these} that ${unheld.length === 1 ? "wasn't" : "weren't"} its checkout's went to ${out} first`,
			...(unheld.length === 0
				? {}
				: {
						keptOut: {
							at: out,
							files: unheld.length,
							paths: unheld.slice(0, said),
							...(unheld.length > said ? { more: unheld.length - said } : {}),
						},
					}),
		},
	};
}

/** What stands moved out in `keptOut`, or nothing where nothing does. */
async function keptOutNow(
	keptOut: string,
): Promise<SetAsideSaid["keptOut"] | undefined> {
	const folders = foldersIn(keptOut);
	if (folders.length === 0) return undefined;
	const held = await measured(keptOut);
	return {
		folders: folders.length,
		files: held.files,
		mb: megabytes(held.bytes),
	};
}

/**
 * Count the trees set aside whole in `ask.dir` and, where the run
 * takes, take back each past its days as its read allows. Never
 * throws for a tree: one that can't be read or removed stays and is
 * said.
 */
export async function sweepSetAside(ask: SetAsideAsk): Promise<SetAsideSaid> {
	const now = ask.now ?? Date.now();
	const stood: Stood[] = [];
	for (const path of foldersIn(ask.dir)) {
		try {
			stood.push({ path, read: await readSetAside(path, CHECKOUT_SLACK_MS) });
		} catch (error) {
			stood.push({ path, read: { unread: messageOf(error) } });
		}
	}
	const said: SetAsideSaid = {
		folders: stood.length,
		files: 0,
		mb: 0,
		days: SWEEP_NUMBERS.setAsideDays,
	};
	let bytes = 0;
	for (const { read } of stood) {
		if ("unread" in read) continue;
		said.files += read.files;
		bytes += read.bytes;
	}
	said.mb = megabytes(bytes);
	if (ask.takes) {
		const took: TookAside[] = [];
		const kept: { path: string; why: string }[] = [];
		let waiting = 0;
		for (const { path, read } of stood) {
			if ("unread" in read) {
				kept.push({
					path,
					why: `it couldn't be read (${read.unread}), so it stays`,
				});
				continue;
			}
			const age = now - read.newestMs;
			if (age <= SET_ASIDE_HOLDS_MS) {
				waiting += 1;
				continue;
			}
			const armed = ask.standsDownFor?.();
			if (armed !== undefined) {
				said.stoodDownFor = armed;
				break;
			}
			let taken: Taken;
			try {
				taken = await take({ path, read }, Math.round(age / DAY_MS), ask);
			} catch (error) {
				taken = {
					kept: `it couldn't be judged (${messageOf(error)}), so it stays`,
				};
			}
			if ("took" in taken) took.push(taken.took);
			else kept.push({ path, why: taken.kept });
		}
		if (waiting > 0) said.waiting = waiting;
		if (took.length > 0) said.took = took;
		if (kept.length > 0) said.kept = kept;
	}
	const out = await keptOutNow(ask.keptOut);
	if (out !== undefined) said.keptOut = out;
	return said;
}
