/**
 * What a sweep counts of the trees set aside whole, and takes back.
 *
 * A tree git won't read is set aside whole rather than removed
 * (`../stranded.ts`), every file kept, and until 16 December nothing
 * ever took one back or said how many stood. Every sweep that has its
 * turn now counts them: how many, and their files and megabytes to a
 * bound taken over them all. One that paces its removals also takes a
 * tree back once nothing has been written in it for the days the
 * sweep's table gives (`setAsideDays`) and nothing works in it, by a
 * read that runs no git (`take-one.ts`, `checkout-read.ts`):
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
 * One run reads `setAsideTakes` trees whole and leaves the rest, said
 * by number, for the runs after: the trees that stood before this
 * rule did are all past their days at once, and a tree that stays
 * after its read would else be read again by every run. Which trees
 * a run begins with turns with the hour, so one that always stays
 * holds no other back. A tree that two looks at its top show can't be
 * read as a checkout is said and costs no read. A run also stops
 * beginning trees after `setAsideTakeMinutes`, and gives up one it is
 * hashing or moving out of when those pass or it is told to stand
 * down.
 *
 * One sweep takes at a time: a folder made in the kept-out folder
 * marks a take, and a run that finds it takes nothing. A mark older
 * than its own minutes was left by a take that died.
 *
 * What is moved out is counted in every line after, by the records
 * the takes wrote, with the days its oldest folder has stood. Nothing
 * here takes it: it is work kept for whoever's tree it was, and goes
 * by the rule for kept work (`../kept-work/moved-out.ts`), under the
 * same mark as a take.
 */

import { randomBytes } from "node:crypto";
import {
	lstatSync,
	mkdirSync,
	readdirSync,
	renameSync,
	rmdirSync,
	utimesSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { oneLine } from "../stranded.ts";
import { SWEEP_NUMBERS } from "../sweep-numbers.ts";
import { wholeByItsTop } from "./checkout-read.ts";
import { measured, megabytes } from "./folders.ts";
import { codeOf, isOwnFolder, messageOf, ownFolderAt } from "./move-out.ts";
import {
	begun,
	DAY_MS,
	finish,
	GOING,
	movedTo,
	SET_ASIDE_HOLDS,
	type TakeAsk,
	type Taken,
	type TookAside,
	takeOne,
} from "./take-one.ts";

/** An hour, in milliseconds. */
const HOUR_MS = 60 * 60 * 1000;

/**
 * {@link SWEEP_NUMBERS.setAsideTakeMinutes} in milliseconds. The row
 * there says the number; this is no clock of its own.
 */
const TAKE_LASTS = SWEEP_NUMBERS.setAsideTakeMinutes * 60 * 1000;

/** {@link SWEEP_NUMBERS.setAsideMarkMinutes} in milliseconds, likewise. */
const MARK_HOLDS = SWEEP_NUMBERS.setAsideMarkMinutes * 60 * 1000;

/** The folder, in the kept-out folder, whose standing says a sweep is taking. */
const TAKING = ".taking";

/** What a sweep is given to count and take the trees set aside. */
export interface SetAsideAsk extends TakeAsk {
	/** Whether this run takes trees back, as one that paces its removals does. */
	takes: boolean;
	/** Now, in milliseconds since the epoch. */
	now?: number;
	/** Why the run takes nothing more, asked before each tree and while one is read. */
	standsDownFor?(): string | undefined;
	/** The pause a paced run makes before each tree it reads to take. */
	between?(): Promise<void>;
	/** Which run this is, turning which tree it begins with; the hour where none is given. */
	turn?: number;
	/** How long it takes trees, in milliseconds; the table's minutes where none is given. */
	withinMs?: number;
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
	/** How many this run left unread for a later one, having read its share. */
	left?: number;
	took?: TookAside[];
	/** Those past their days that stay all the same, and why: the first of them. */
	kept?: { path: string; why: string }[];
	/** How many more stay than `kept` names. */
	keptMore?: number;
	keptOut?: KeptOutStands;
	/** Why the run stopped taking, where it was told to or another was taking. */
	stoodDownFor?: string;
}

/**
 * The folders of their own in `dir`, in order, the take's own left
 * out; none where `dir` is no folder of its own. Listed on the thread,
 * as one short folder is, so a run with no tree set aside waits on no
 * read at all.
 */
function foldersIn(dir: string): string[] {
	if (!isOwnFolder(dir)) return [];
	try {
		return readdirSync(dir, { withFileTypes: true })
			.filter(
				(entry) =>
					entry.isDirectory() && entry.name !== GOING && entry.name !== TAKING,
			)
			.map((entry) => join(dir, entry.name))
			.sort();
	} catch {
		// Unlisted, so nothing in it is counted or taken.
		return [];
	}
}

/**
 * Whether the tree at `path` was set aside, or had its top written,
 * within its days, by its own folder's dates alone: setting a tree
 * aside redates its folder, so one set aside this week is told so
 * with no walk of it. One dated ahead of now is not: its read says so.
 */
function youngByItsTop(path: string, now: number): boolean {
	try {
		const top = lstatSync(path);
		const age = now - Math.max(top.mtimeMs, top.ctimeMs);
		return age >= -DAY_MS && age <= SET_ASIDE_HOLDS;
	} catch {
		// Unread: the take's own read says why.
		return false;
	}
}

/**
 * Mark that a sweep is taking trees, and answer how the mark is
 * dated again and how it is lifted; or why this run takes nothing,
 * where another's mark stands or none can be made. What takes a
 * folder of the kept-out folder itself marks so too, so nothing is
 * moved into one as it goes.
 */
export function marked(
	keptOut: string,
): { again(): void; lift(): void } | string {
	const mark = join(keptOut, TAKING);
	const theirs = "another sweep taking them";
	try {
		if (!isOwnFolder(dirname(keptOut))) {
			return `no mark of its take (${dirname(keptOut)} is no folder of its own)`;
		}
		ownFolderAt(keptOut);
		try {
			mkdirSync(mark);
		} catch (error) {
			if (codeOf(error) !== "EEXIST") throw error;
			const age = Date.now() - lstatSync(mark).mtimeMs;
			if (age <= MARK_HOLDS) return theirs;
			// Left by a take that died. Of two runs that find it so, one
			// alone renames it away, and the other's rename finds nothing.
			const spent = `${mark}.${randomBytes(4).toString("hex")}`;
			try {
				renameSync(mark, spent);
			} catch {
				// The other run's, by a moment.
				return theirs;
			}
			rmdirSync(spent);
			mkdirSync(mark);
		}
	} catch (error) {
		return `no mark of its take (${messageOf(error)})`;
	}
	return {
		again() {
			try {
				const at = new Date();
				utimesSync(mark, at, at);
			} catch {
				// Gone, as a hand may take it; the take goes on unmarked.
			}
		},
		lift() {
			try {
				rmdirSync(mark);
			} catch {
				// Gone already.
			}
		},
	};
}

/** What stands moved out in `keptOut`, or nothing where nothing does. */
async function keptOutStands(
	keptOut: string,
	now: number,
	most: number,
): Promise<KeptOutStands | undefined> {
	const folders = foldersIn(keptOut);
	if (folders.length === 0) return undefined;
	let files = 0;
	let bytes = 0;
	let more = false;
	let left = most;
	let oldest = now;
	for (const folder of folders) {
		const seen = lstatSync(folder, { throwIfNoEntry: false });
		if (seen === undefined) continue;
		// A folder's own date moves as files come to its top; its birth
		// doesn't, where the disk keeps one.
		const born = seen.birthtimeMs > 0 ? seen.birthtimeMs : seen.mtimeMs;
		oldest = Math.min(oldest, born, seen.mtimeMs);
		// What each take moved there it wrote down, so nothing is walked:
		// this folder only grows, and a walk to a bound would soon say
		// no more than that it holds more.
		const moved = movedTo(folder);
		if (moved !== undefined) {
			files += moved.files;
			bytes += moved.bytes;
			continue;
		}
		const held = await measured(folder, left);
		left = Math.max(0, left - held.files);
		files += held.files;
		bytes += held.bytes;
		more ||= held.more;
	}
	return {
		folders: folders.length,
		files,
		mb: megabytes(bytes),
		...(more ? { more: true as const } : {}),
		oldestDays: Math.max(0, Math.floor((now - oldest) / DAY_MS)),
	};
}

/** What a run's taking came to. */
type TookSaid = Pick<
	SetAsideSaid,
	"waiting" | "left" | "took" | "kept" | "keptMore" | "stoodDownFor"
>;

/**
 * Take back those of `trees` past their days, and finish removing
 * those in `going`, as far as the run's share and minutes go.
 */
async function takeDue(
	trees: readonly string[],
	going: readonly string[],
	now: number,
	ask: SetAsideAsk,
): Promise<TookSaid> {
	const said: TookSaid = {};
	const due = trees.filter(
		(path) => !youngByItsTop(path, now) || begun(path, ask.keptOut),
	);
	if (trees.length > due.length) said.waiting = trees.length - due.length;
	if (due.length + going.length === 0) return said;
	const mark = marked(ask.keptOut);
	if (typeof mark === "string") return { ...said, stoodDownFor: oneLine(mark) };
	const began = performance.now();
	const within = ask.withinMs ?? TAKE_LASTS;
	const late = () => performance.now() - began > within;
	const stops = () =>
		ask.standsDownFor?.() ?? (late() ? "its minutes" : undefined);
	// Whichever tree a run begins with turns with the hour, so one that
	// stays after its read holds no other back from its turn.
	const first =
		(ask.turn ?? Math.floor(now / HOUR_MS)) % Math.max(1, due.length);
	const order = [...going, ...due.slice(first), ...due.slice(0, first)];
	const took: TookAside[] = [];
	const kept: { path: string; why: string }[] = [];
	let stays = 0;
	let tries = 0;
	let waiting = 0;
	let left = 0;
	const keep = (path: string, why: string) => {
		stays += 1;
		if (kept.length < SWEEP_NUMBERS.keptOutPathsSaid) {
			// Whatever ran in a tree named it and all it holds.
			kept.push({ path, why: oneLine(why) });
		}
	};
	try {
		for (const [index, path] of order.entries()) {
			const half = index < going.length;
			if (!half) {
				const whole = await wholeByItsTop(path);
				if (whole !== undefined) {
					keep(path, `${whole}, so it stays whole`);
					continue;
				}
			}
			if (tries === SWEEP_NUMBERS.setAsideTakes || late()) {
				left += 1;
				continue;
			}
			const armed = ask.standsDownFor?.();
			if (armed !== undefined) {
				said.stoodDownFor = armed;
				break;
			}
			await ask.between?.();
			mark.again();
			tries += 1;
			let taken: Taken;
			try {
				taken = await (half
					? finish(path, ask)
					: takeOne(path, now, ask, stops));
			} catch (error) {
				taken = {
					kept: `it couldn't be judged (${messageOf(error)}), so it stays`,
				};
			}
			if (taken === "waiting") waiting += 1;
			else if ("took" in taken) {
				took.push({ ...taken.took, why: oneLine(taken.took.why) });
			} else keep(path, taken.kept);
		}
	} finally {
		mark.lift();
	}
	if ((said.waiting ?? 0) + waiting > 0) {
		said.waiting = (said.waiting ?? 0) + waiting;
	}
	if (left > 0) said.left = left;
	if (took.length > 0) said.took = took;
	if (kept.length > 0) said.kept = kept;
	if (stays > kept.length) said.keptMore = stays - kept.length;
	return said;
}

/**
 * Count the trees set aside whole in `ask.dir` and, where the run
 * takes, take back those past their days as a read of each allows,
 * up to the run's share. Never throws for a tree: one that can't be
 * read or removed stays and is said.
 */
export async function sweepSetAside(ask: SetAsideAsk): Promise<SetAsideSaid> {
	const now = ask.now ?? Date.now();
	const most = ask.most ?? SWEEP_NUMBERS.countedEntries;
	const trees = foldersIn(ask.dir);
	const going = foldersIn(join(ask.keptOut, GOING));
	const said: SetAsideSaid = {
		folders: trees.length + going.length,
		files: 0,
		mb: 0,
		days: SWEEP_NUMBERS.setAsideDays,
	};
	let bytes = 0;
	let left = most;
	for (const path of [...trees, ...going]) {
		const held = await measured(path, left);
		left = Math.max(0, left - held.files);
		said.files += held.files;
		bytes += held.bytes;
		if (held.more) said.more = true;
	}
	said.mb = megabytes(bytes);
	if (ask.takes) Object.assign(said, await takeDue(trees, going, now, ask));
	const out = await keptOutStands(ask.keptOut, now, most);
	if (out !== undefined) said.keptOut = out;
	return said;
}
