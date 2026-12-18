/**
 * This machine's own parts of a scratch a session left, held against
 * that scratch, for the letting-go of what the scratch still holds
 * here (settle-scratch.ts): what ties a landing's word that it took
 * every part (scratch-parts-taken.ts) to bytes on this machine.
 *
 * A scratch past one archive leaves in parts, packed under
 * `bulk/<this machine>/` right in it (scratch-parts.ts), which the
 * node sends and never takes away. So the machine left held the
 * scratch twice, the files and the parts, and a letting-go that
 * knew one archive alone let neither go. The landing's word names
 * the parts as one sum; that sum is no more than the done file's
 * own list, which a fenced command of the hypha can write on either
 * machine. So each part is read here: opened as a plain file through
 * no link, in a folder held open that is the scratch's own through
 * no link, summed, and held against the scratch entry by entry from
 * that one open file (scratch-held.ts), and it rests nothing unless
 * its bytes and its sum are the ones the done file names. A part
 * swapped between its sum and its holding is therefore never the
 * file that was summed, and one that changed while it was read is
 * refused: one written in place with its time set back too, since
 * it is looked at once more by when it was last changed
 * ({@link standsAsRead}). Where a system names no open file, as a Mac does, the
 * folder is held by its name alone, and is looked at again once
 * every part is read: a link put there for the length of that
 * reading and taken away before its end isn't seen.
 *
 * What it answers is what an archive's holding answers: each file
 * the parts hold that stands here as it went, as it stood then, and
 * the files that stand newer. A file the carry took goes only for
 * standing byte for byte in a part; what else goes is what this
 * machine's own rules call made again, and folders that hold
 * nothing else. THE PARTS STAY: nothing under `bulk` is this
 * letting-go's to take, so every such file that goes is still in
 * this machine's own parts, as it is in its own archive where the
 * scratch went in one. What lets the parts go is a count of the
 * laid scratch made outside the fence where it landed
 * (settle-parts-spent.ts), which is held against the count each
 * part's own headers come to, made here as the part is read.
 *
 * Every part is summed and read through, and the files it holds
 * read beside it: three readings of the scratch's bytes in all, at
 * each asking that finds an entry to judge, and the first asking on
 * a machine only lists. A scratch of 7 GiB is some 21 GiB read, on
 * the machine the session left, where no session waits on it. An
 * asking made again while an entry stays sums every part anew, and
 * a node asks up to sixteen times of one word: nothing is kept
 * between askings of a part that summed right.
 *
 * What it doesn't do: tell two names in different parts that stand
 * here as one file, as names that differ only in case do on a disk
 * that folds it; both then go as one file, and both stay in their
 * parts.
 */

import { lstatSync, type Stats } from "node:fs";
import { join } from "node:path";
import { count } from "../../ui/count.ts";
import { heldFolder } from "./held-folder.ts";
import { BOUNDS, type Bounds, BULK } from "./scratch-goes.ts";
import { held, quoted, sameFile } from "./scratch-held.ts";
import {
	countedOf,
	type Entry,
	type PartCounted,
} from "./scratch-part-counted.ts";
import { PART_BOUNDS, type Part, partsFolderOf } from "./scratch-parts.ts";

/** A file as it stood when it was held against what it went in. */
export interface Stood {
	readonly place: string;
	readonly size: number;
	readonly written: number;
	readonly changed: number;
}

/** `stats` as {@link Stood} keeps a file. */
export const stoodAs = (stats: Stats): Stood => ({
	place: `${stats.dev}:${stats.ino}`,
	size: stats.size,
	written: stats.mtimeMs,
	changed: stats.ctimeMs,
});

/** What this machine's own copy of what went holds of the scratch. */
export interface OwnCopy {
	/** Each file it holds that stands here as it went, as it stood then. */
	readonly holds: ReadonlyMap<string, Stood>;
	/** The files it holds that stand newer here than they went. */
	readonly newer: readonly string[];
	/** Each part it is, where it is parts, as it was summed and counted. */
	readonly parts?: readonly OwnPart[];
}

/** One of this machine's own parts, as an asking summed and counted it. */
export interface OwnPart {
	readonly part: Part;
	/** What its own headers count to (scratch-part-counted.ts). */
	readonly counted: PartCounted;
	/** The part as it stood while it was summed. */
	readonly stood: Stats;
}

/**
 * What a part is read within: its entries, and bytes without bound.
 * A part is read in pieces and never whole, and `archiveBytes` bounds
 * only what an archive that crossed zipped is unzipped to, which no
 * part meets: a done file's part is named plainly, as
 * `<session>.scratch.<n>.tar` (scratch-parts.ts). A part that one
 * day crosses zipped must bring a bound of its own, not this one.
 */
const WITHIN: Bounds = {
	...BOUNDS,
	archiveBytes: Number.POSITIVE_INFINITY,
	fileBytes: Number.POSITIVE_INFINITY,
	entries: PART_BOUNDS.entries,
};

/**
 * Whether the part that stands as `now` is the one read as `stood`,
 * unchanged since: the same file, its bytes and the time it was
 * written, and the time anything of it was last changed, which a
 * writing in place moves whatever time it then sets.
 */
export function standsAsRead(stood: Stats, now: Stats): boolean {
	return sameFile(stood, now) && stood.ctimeMs === now.ctimeMs;
}

/** What stands at `path` by now, itself and no link's end, or nothing. */
function standsAt(path: string): Stats | undefined {
	try {
		return lstatSync(path);
	} catch {
		// Gone since it was read, which is no part to rest on.
		return undefined;
	}
}

/** This machine's parts of a scratch, and which they must be. */
export interface OwnParts {
	/** The scratch, as the disk names it. */
	readonly top: string;
	/** The name this machine's carries lie under. */
	readonly here: string;
	/** The parts, as this carry's done file names them, in their order. */
	readonly parts: readonly Part[];
	/** The machine the session landed on, for a line that names it. */
	readonly on: string;
}

/**
 * What this machine's own parts of the scratch `own.top` say, each
 * held against that scratch: every file they hold that stands as it
 * went, and those that stand newer, or why nothing rests on them. A
 * part that is gone, isn't the done file's by its bytes or its sum,
 * or doesn't hold against the scratch, rests nothing.
 */
export function ownParts(own: OwnParts): OwnCopy | { readonly why: string } {
	const { top, here, parts, on } = own;
	const lies = `${BULK}/${here}/`;
	const folder = heldFolder(partsFolderOf(top, here));
	if (folder === undefined) {
		return {
			why: `This machine's own parts of the scratch are gone, or the folder they lie in, ${quoted(lies)}, is no folder of the scratch's own, so nothing here says which carry ${on} laid.`,
		};
	}
	const holds = new Map<string, Stood>();
	const newer: string[] = [];
	const summed: OwnPart[] = [];
	try {
		for (const [at, part] of parts.entries()) {
			const entries: Entry[] = [];
			const nth = `Part ${at + 1} of ${count(parts.length, "part")}, ${quoted(lies + part.file)},`;
			const proof = held({
				archive: join(folder.at, part.file),
				scratch: top,
				bounds: WITHIN,
				bytes: part.bytes,
				// Nothing is flushed: the parts stay, and what stands goes.
				flush: { file() {}, folder() {} },
				// Only a file that stands as it went has its copy in the part:
				// a folder it names may stand here as a file made since.
				leftHere: (entry, how, stood) => {
					const { path, folder: is, size } = entry;
					entries.push({ path, folder: is, size });
					if (how === "same" && !entry.folder && stood !== undefined) {
						holds.set(entry.path, stoodAs(stood));
					}
				},
			});
			if (proof === undefined) {
				return {
					why: `${nth} is gone from this machine, so nothing here says which carry ${on} laid.`,
				};
			}
			if ("why" in proof) {
				return {
					why: `${nth} doesn't hold against the scratch: ${proof.why}.`,
				};
			}
			if (proof.archive.sha256 !== part.sha256) {
				return {
					why: `${nth} isn't the part this carry's done file names, by its SHA-256, so the scratch stays whole here.`,
				};
			}
			const now = standsAt(join(folder.at, part.file));
			if (now === undefined || !standsAsRead(proof.stood, now)) {
				return { why: `${nth} is no longer the file that was read.` };
			}
			newer.push(...proof.newer);
			const counted = countedOf(part.file, entries);
			summed.push({ part, counted, stood: proof.stood });
		}
		// Held by its name alone, it may have come to lead elsewhere.
		if (folder.byName && folder.lies() !== partsFolderOf(top, here)) {
			return {
				why: `The folder this machine's own parts lie in, ${quoted(lies)}, came to be a link while they were read, so what was read may be another's.`,
			};
		}
	} finally {
		folder.close();
	}
	return { holds, newer, parts: summed };
}
