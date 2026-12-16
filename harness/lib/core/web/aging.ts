/**
 * Captures nothing has written in for a long while, taken off the
 * disk.
 *
 * A session's page bundles go when its session does: a plain pi's
 * quit removes them, and a dead owner's are reaped once no host
 * holds its conversation. That leaves the sessions of a process
 * that never quits. A host keeps the folder of
 * every conversation it holds, and a conversation held for weeks
 * keeps every page it ever read, screenshots and all, with no bound
 * on how many: stored results were given their week on 10 December
 * (`../result/aging.ts`), and these, the larger of the two, were not.
 *
 * So age bounds what ownership can't, here as there. A capture is
 * one folder a sink made (`envelope/sink.ts`, named `r-` and six
 * characters), dated by the newest thing written in it, and one past
 * the bound goes whoever owns the folder it lies in. What that costs
 * is a manifest's path, cited over a week ago in a session still
 * open, naming a file that is gone: the page can be read again, and
 * a read of it then makes a new capture. A browser session idle for
 * the week loses its capture's folder so too, and its sink makes the
 * folder again at its next write.
 *
 * It takes captures only, whole, never a session's folder or a file
 * of another shape, since a folder's ownership record is what the
 * reaping of dead sessions reads. A link standing where a session's
 * folder or a capture should is passed over, and a capture swapped
 * for a link after it was looked at loses the link alone. A session's
 * folder swapped for a link between the look and the removal is not
 * guarded against: the walk goes by path, so it would take a capture
 * of that name and age from wherever the link leads. Only what may
 * write the harness's own state folder can lay one, which no fenced
 * command may. And it
 * walks at most once in a while for the whole machine, by a stamp in
 * the root, as the pass over stored results does, and takes a
 * bounded amount a pass (`../../internal/files/pass.ts`).
 *
 * A machine takes nothing until a pass of it has counted a capture
 * past the bound: that pass counts them and the bytes they hold into
 * its stamp, which the work sweep's journal says, leaves a mark that
 * it did, and the pass after it takes them. So what a machine is
 * about to lose is said a pass before it goes, and the removing path
 * has met real captures once before it takes any: a pass that finds
 * none past the bound leaves no mark, since a new machine's first
 * pass finds none and a mark made over nothing would let the first
 * real taking follow no count. A pass that finds no stamp saying an
 * earlier one ended, or no mark, only counts, which fails toward
 * keeping: a stamp or a mark that can't be read or written keeps
 * every capture.
 */

import type { Dirent } from "node:fs";
import * as fs from "node:fs/promises";
import * as path from "node:path";
import {
	lastPass,
	onePass,
	PASS_MOST,
	type PassBudget,
	passFull,
	passHeldOff,
	stampPass,
	treeWeight,
} from "../../internal/files/pass.ts";
import { removeTreeOff } from "../../internal/files/remove-tree.ts";

/**
 * How long a capture is kept after anything was last written in it,
 * whoever owns its folder.
 *
 * A week, as a stored result is kept: a manifest is cited in a
 * conversation's context as a handle is, few turns still show one a
 * week on, and what a path that went costs is one page read again.
 */
export const BUNDLE_MAX_AGE_MS = 7 * 24 * 60 * 60 * 1000;

/** The least time between two passes over every session's captures. */
export const BUNDLE_AGING_EVERY_MS = 24 * 60 * 60 * 1000;

/** What a pass over the captures needs. */
export interface BundleAging {
	/** The folder every session's bundle folder stands in. */
	root: string;
	/** How long since its last write a capture is kept. */
	olderThanMs: number;
	/** The least time between two passes, whoever starts them. */
	everyMs: number;
	/** The most one pass takes before it stops; the product's unless said. */
	most?: PassBudget;
	/** The clock, for a test to move. */
	now?: () => number;
}

/** What a pass took. */
export interface AgedBundles {
	/** Session folders it read. */
	folders: number;
	/** Captures it removed. */
	captures: number;
	/** The bytes the files of those removed held, or of those listed where it lists. */
	bytes: number;
	/** Captures past the bound that wouldn't go, which the next pass meets again. */
	stuck: number;
	/** Captures past the bound that a machine's first pass counted and left. */
	listed: number;
	/** Said where it stopped at the most a pass takes, more left or not. */
	full?: true;
}

/** Where the last pass is written down, in the root. */
const STAMP = ".aged.json";

/** The stamp of the pass over the captures kept under `root`. */
export function agedBundlesStamp(root: string): string {
	return path.join(root, STAMP);
}

/** Where a pass that counted a capture past the bound says it did, in the root. */
const COUNTED = ".aged-counted.json";

/** The mark, under `root`, that a pass counted a capture past the bound. */
export function countedBundlesMark(root: string): string {
	return path.join(root, COUNTED);
}

/** Whether a pass over `root` has counted a capture past the bound and ended. */
async function countedOnce(root: string): Promise<boolean> {
	try {
		return (await fs.lstat(countedBundlesMark(root))).isFile();
	} catch {
		// No mark, or one that can't be looked at: no count is known.
		return false;
	}
}

/** A capture's folder, as a sink names one. */
const CAPTURE = /^r-[A-Za-z0-9]{6}$/;

/** What a pass has taken, with the entries it removed to take it. */
interface Taken {
	said: AgedBundles;
	entries: number;
	/** Set on a pass that counts what is past the bound and takes none. */
	lists: boolean;
}

/**
 * Remove every session's captures past the bound, unless a pass
 * began within `everyMs`.
 *
 * Answers what it took, or nothing where it did not walk: a recent
 * pass, or no root to walk. It never rejects, since its caller
 * awaits nothing and has nobody to tell.
 */
export function ageStoredBundles(
	opts: BundleAging,
): Promise<AgedBundles | undefined> {
	// A host starts every conversation it holds at once, each before
	// any has stamped the root: they are answered by the one pass.
	return onePass(opts.root, async () => {
		try {
			return await aged(opts);
		} catch {
			// A root that can't be listed is left for the next start.
			return undefined;
		}
	});
}

async function aged(opts: BundleAging): Promise<AgedBundles | undefined> {
	const now = opts.now ?? Date.now;
	const stamp = agedBundlesStamp(opts.root);
	const began = now();
	const last = await lastPass(stamp);
	if (passHeldOff(last, began, opts.everyMs)) return undefined;
	// Stamped before the walk, so a session starting after this one
	// finds the pass begun. No root means nothing was ever captured,
	// and the listing below says so by failing: this makes no folder.
	await stampPass(stamp, { began }).catch(() => undefined);
	const took: Taken = {
		said: { folders: 0, captures: 0, bytes: 0, stuck: 0, listed: 0 },
		entries: 0,
		// No pass here is known to have ended, or none that counted a
		// capture: this one says what would go, and the next takes it.
		lists: last?.ended === undefined || !(await countedOnce(opts.root)),
	};
	const most = opts.most ?? PASS_MOST;
	const before = began - opts.olderThanMs;
	for (const entry of await fs.readdir(opts.root, { withFileTypes: true })) {
		if (reached(took, most)) break;
		// A link is not a folder here, and a name with a dot is the root's
		// own (a stamp, a mark), no session's.
		if (!entry.isDirectory() || entry.name.startsWith(".")) continue;
		took.said.folders += 1;
		await ageFolder(path.join(opts.root, entry.name), before, took, most);
	}
	if (reached(took, most)) took.said.full = true;
	try {
		await stampPass(stamp, { began, ended: now(), ...took.said });
		// After the stamp of its end, so a pass that didn't end leaves no
		// mark a taking could follow.
		if (took.lists && took.said.listed > 0) {
			await stampPass(countedBundlesMark(opts.root), { counted: began });
		}
	} catch {
		// The stamp of its start stands, which is what holds the next
		// pass off; only what this one took goes unsaid.
	}
	return took.said;
}

/** Whether a pass has taken the most it may. */
function reached(took: Taken, most: PassBudget): boolean {
	return passFull({ entries: took.entries, bytes: took.said.bytes }, most);
}

/** Remove one session's captures last written in before a moment. */
async function ageFolder(
	dir: string,
	before: number,
	took: Taken,
	most: PassBudget,
): Promise<void> {
	let entries: Dirent[];
	try {
		// Still a folder of its own: one swapped for a link since the
		// root was listed would have this read another folder.
		if (!(await fs.lstat(dir)).isDirectory()) return;
		entries = await fs.readdir(dir, { withFileTypes: true });
	} catch {
		// Removed since the root was listed, as its session's end does.
		return;
	}
	for (const entry of entries) {
		if (reached(took, most)) return;
		if (!entry.isDirectory() || !CAPTURE.test(entry.name)) continue;
		const capture = path.join(dir, entry.name);
		let due = false;
		try {
			if (!(await writtenBefore(capture, before))) continue;
			due = true;
			const weight = await treeWeight(capture);
			if (took.lists) {
				took.said.listed += 1;
			} else {
				// By descriptor, off the thread a host's conversations share:
				// a capture swapped for a link since the look loses the link,
				// never what it names.
				await removeTreeOff(capture);
				took.said.captures += 1;
			}
			took.said.bytes += weight.bytes;
			took.entries += weight.entries;
		} catch {
			// Gone before it was looked at, which is nothing to say; or past
			// the bound and it will not go, which the stamp counts, so a
			// machine where nothing ages doesn't read as one with nothing old.
			if (due) took.said.stuck += 1;
		}
	}
}

/**
 * Whether the capture at `capture` is a folder of its own that
 * nothing was written in since `before`: by its own date, which a
 * file come or gone moves, and the date of each thing right in it,
 * which a file written again moves. A sink writes its files flat, so
 * nothing deeper is read.
 */
async function writtenBefore(
	capture: string,
	before: number,
): Promise<boolean> {
	const top = await fs.lstat(capture);
	if (!top.isDirectory() || top.mtimeMs >= before) return false;
	for (const name of await fs.readdir(capture)) {
		const held = await fs.lstat(path.join(capture, name));
		if (held.mtimeMs >= before) return false;
	}
	return true;
}
