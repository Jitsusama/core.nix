/**
 * What a quest's scratch folder holds on this machine, outside its
 * handover, which a carry takes nothing of.
 *
 * A carry writes its own files into the quest's handover, in a folder
 * named for this machine. Of the scratch outside the handover nothing
 * goes: not a lab, a run or a clone made there, and not what a
 * command wrote where its `TMPDIR` led, the scratch's `tmp`. A cloud
 * machine is turned down once its sessions are carried, so what
 * stayed is then out of reach, and nothing had said it was there.
 *
 * So the entries right in the scratch are listed, for the session to
 * be told of before it goes (stays-unsaid.ts), folders first, and
 * what `tmp` holds is counted: named, its entries would bury the
 * rest. Left out:
 *
 * - the handover, which the quest's share may bring where the quest
 *   is shared with that folder named; what of it comes, and when,
 *   isn't known here, so nothing is said of it;
 * - what the harness itself keeps there, which no session made: its
 *   records of arrivals and of workers' runs, Go's caches
 *   (extensions/quest-workflow/scratch.ts), its note of writes
 *   outside the quest's trees (outside-writes.ts beside that) and,
 *   in `tmp`, the cache jiti compiles into;
 * - a tree the carry takes that lies in the scratch, and a folder
 *   holding one, whatever else that folder holds.
 *
 * A name of the harness's is left out only where the entry is what
 * the harness keeps, a folder or a file. A strict session's `work`
 * folder is named, since it may hold that session's files. The
 * scratch is listed and its `tmp`, each whole and on the caller's
 * thread; no folder is walked, since a scratch holds clones and
 * builds, and a scratch that is a link isn't listed.
 */

import { type Dirent, lstatSync, readdirSync } from "node:fs";
import { join, sep } from "node:path";
import { errnoOf } from "../files/errno.ts";
import { ARRIVALS } from "./arrival-record.ts";
import { HANDOVER } from "./handover.ts";
import { messageOf } from "./message.ts";
import { TAKEN_FROM } from "./runs-outbox.ts";

/** How many of a scratch's entries are named; the rest are counted. */
const NAMED = 8;

/** The quest's temporary folder, in its scratch. */
const TMP = "tmp";

/** The folder in a quest's `tmp` that jiti compiles into, or a link to it. */
const JITI = "jiti";

/** The folder Go's caches are kept in, for a quest's commands. */
const CACHE = "cache";

/** The file the harness notes a quest's writes outside its trees in. */
const OUTSIDE_WRITES = "outside-writes.jsonl";

/** Why a scratch that is a link has no listing. */
const A_LINK = "it is a link, which isn't followed";

/** What the scratch folder of one quest holds here, outside its handover. */
export interface ScratchThere {
	readonly quest: string;
	readonly folder: string;
	/** The first of its entries, folders first, a folder ending `/`. */
	readonly names: readonly string[];
	/** How many there are past those named. */
	readonly more: number;
	/** How many entries its `tmp` holds, past what the harness keeps there. */
	readonly tmp: number;
}

/** A scratch folder that couldn't be listed, and why. */
export interface ScratchUnlisted {
	readonly quest: string;
	readonly folder: string;
	readonly unread: string;
}

/** The quest `quest` and where its scratch folder is under `workspaces`. */
export function scratchOf(
	workspaces: string,
	quest: string,
): { readonly quest: string; readonly folder: string } {
	return { quest, folder: join(workspaces, quest) };
}

/**
 * What the scratch folder at `folder`, of `quest`, holds that a carry
 * of the trees at `taken` takes nothing of; nothing where it holds
 * none, or isn't there.
 */
export function scratchIn(
	folder: string,
	quest: string,
	taken: readonly string[],
): ScratchThere | ScratchUnlisted | undefined {
	try {
		if (lstatSync(folder, { throwIfNoEntry: false })?.isSymbolicLink()) {
			return { quest, folder, unread: A_LINK };
		}
		const entries = entriesOf(folder);
		const tmp = entries.some(isTmp) ? heldIn(join(folder, TMP)) : 0;
		const names = namesOf(
			entries.filter((entry) =>
				isTmp(entry)
					? tmp === undefined
					: !isLeftOut(entry) && !holdsOneOf(taken, join(folder, entry.name)),
			),
		);
		if (names.length === 0 && (tmp ?? 0) === 0) return undefined;
		return {
			quest,
			folder,
			names: names.slice(0, NAMED),
			more: Math.max(0, names.length - NAMED),
			tmp: tmp ?? 0,
		};
	} catch (error) {
		// It may hold a session's files, so that it wasn't listed is said.
		return { quest, folder, unread: messageOf(error) };
	}
}

/** The entries right in `folder`; none where no folder is there. */
function entriesOf(folder: string): Dirent[] {
	try {
		return readdirSync(folder, { withFileTypes: true });
	} catch (error) {
		if (errnoOf(error) === "ENOENT") return [];
		throw error;
	}
}

/** Whether `entry` of a scratch is its temporary folder. */
function isTmp(entry: Dirent): boolean {
	return entry.name === TMP && entry.isDirectory();
}

/**
 * How many entries the temporary folder at `tmp` holds, less the
 * cache jiti compiles into; undefined where it can't be listed.
 */
function heldIn(tmp: string): number | undefined {
	try {
		return readdirSync(tmp).filter((name) => name !== JITI).length;
	} catch {
		// Unlisted, it may hold a session's files, so it is named as staying.
		return undefined;
	}
}

/**
 * Whether `entry` of a scratch is its handover or what the harness
 * keeps there: a folder for each but its note of outside writes,
 * which is a file.
 */
function isLeftOut(entry: Dirent): boolean {
	if (entry.isFile()) return entry.name === OUTSIDE_WRITES;
	if (!entry.isDirectory()) return false;
	return (
		entry.name === HANDOVER ||
		entry.name === ARRIVALS ||
		entry.name === CACHE ||
		entry.name.startsWith(TAKEN_FROM)
	);
}

/** Whether one of the trees at `taken` is at `path` or under it. */
function holdsOneOf(taken: readonly string[], path: string): boolean {
	return taken.some(
		(tree) => tree === path || tree.startsWith(`${path}${sep}`),
	);
}

/** The names of `entries`, the folders first and each ending `/`. */
function namesOf(entries: readonly Dirent[]): string[] {
	const folders = entries.filter((entry) => entry.isDirectory());
	const others = entries.filter((entry) => !entry.isDirectory());
	return [
		...folders.map((entry) => `${entry.name}/`).sort(),
		...others.map((entry) => entry.name).sort(),
	];
}
