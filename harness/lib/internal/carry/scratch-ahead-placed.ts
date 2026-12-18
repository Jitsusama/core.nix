/**
 * Places a scratch that was sent ahead of its carry
 * (scratch-ahead.ts), as the carry arrives.
 *
 * The passes sent while the session ran stand in a folder of the
 * harness's own (scratch-ahead-laid.ts). The carry brings the last
 * of them: its done file says, under `scratch.ahead`, which pass it
 * follows, the paths gone since, and what the scratch held in all
 * when its session's jobs were stopped: how many files, their
 * bytes, and the SHA-256 of each path with its size. What changed
 * since that pass came in the carry's one archive, beside the done
 * file.
 *
 * So the arrival takes the gone paths out of the folder, lays the
 * archive into it, and counts the folder against what the done file
 * says. Only a folder that holds those very files at those very
 * sizes is placed: each of its entries is moved into the scratch by
 * a rename, a folder at a time where none stands at its name, so
 * placing costs by the entries it meets and not by the bytes. A
 * file standing newer in the scratch is kept, as a laying keeps
 * one, and said. What the count said is in the arrival's word
 * (`counted`): whoever turns the machine it left down reads there
 * that everything its done file named stands here, with no compare
 * by hand.
 *
 * A folder that doesn't hold up is left where it is, the scratch
 * untouched and named whole and needed: the pass its carry follows
 * doesn't stand here whole, or the count differs. The machine it
 * left still holds every file.
 */

import {
	closeSync,
	lstatSync,
	openSync,
	readdirSync,
	readSync,
	renameSync,
	type Stats,
} from "node:fs";
import { join } from "node:path";
import { removeTree } from "../files/remove-tree.ts";
import { isRecord } from "../record.ts";
import type { Handover } from "./handover.ts";
import { messageOf } from "./message.ts";
import {
	aheadFolderOf,
	GONE_MOST,
	isGonePath,
	type Whole,
	wholeOf,
} from "./scratch-ahead.ts";
import {
	flushed,
	keepStands,
	standsIn,
	takenOut,
} from "./scratch-ahead-laid.ts";
import { type Stayed, saidOf, WHY } from "./scratch-goes.ts";
import { layScratch, READ_AS_FILE, type ScratchLaid } from "./scratch-laid.ts";

/** A sum, in lower-case hex. */
const SUM = /^[0-9a-f]{64}$/;

/** How many bytes of two files are held against each other at once. */
const HELD_AT_ONCE = 1024 * 1024;

/** What a done file says of the last pass its carry packed. */
export interface LastSaid extends Whole {
	/** The number of the pass it follows. */
	readonly after: number;
	/** The paths gone from the scratch since that pass. */
	readonly gone: readonly string[];
}

/** A scratch laid from the passes sent ahead of its carry. */
export interface PlacedAhead extends ScratchLaid {
	/**
	 * What the folder was counted to hold before it was placed, where
	 * it held what the done file says the scratch held in all.
	 */
	readonly counted?: Whole;
}

/** What placing a scratch sent ahead needs. */
export interface Placing {
	/** The quest's scratch folder here. */
	readonly scratch: string;
	/** The machine the session left. */
	readonly from: string;
	readonly session: string;
	/** The carry's archive, beside its done file, where it names one. */
	readonly archive?: string | undefined;
	readonly said: LastSaid;
	/** This machine's clock, in milliseconds. */
	readonly now: number;
}

/** Whether `count` is a whole number from none up. */
const isCount = (count: unknown): count is number =>
	typeof count === "number" && Number.isSafeInteger(count) && count >= 0;

/**
 * What `handover` says of a last pass, under its `scratch.ahead`;
 * why it is none a carry writes, so nothing is placed by it; or
 * nothing where its scratch went as a carry's always has.
 */
export function lastNamedIn(handover: Handover): LastSaid | string | undefined {
	const { scratch } = handover;
	if (!isRecord(scratch) || scratch.ahead === undefined) return undefined;
	const file = "its done file";
	if (!isRecord(scratch.ahead)) return `${file} names a pass in no shape`;
	const { after, gone, files, bytes, sha256 } = scratch.ahead;
	if (!isCount(after) || after < 1) {
		return `${file} names no pass its scratch follows`;
	}
	if (!Array.isArray(gone) || gone.length > GONE_MOST) {
		return `${file} names what is gone in no list a pass writes`;
	}
	if (!gone.every(isGonePath)) {
		return `${file} names as gone a path that is none of a scratch`;
	}
	if (!isCount(files) || !isCount(bytes)) {
		return `${file} says no count of what its scratch holds`;
	}
	if (typeof sha256 !== "string" || !SUM.test(sha256)) {
		return `${file} says no sum of what its scratch holds`;
	}
	return { after, gone, files, bytes, sha256 };
}

/** The scratch named whole and needed, not laid, for `why`. */
function notLaid(why: string): PlacedAhead {
	return { laid: false, files: 0, bytes: 0, ...saidOf([{ path: "./", why }]) };
}

/** What the folder at `folder` holds in all: each plain file and its bytes. */
function countedIn(folder: string): Whole & { readonly others: number } {
	const files: [string, number][] = [];
	let others = 0;
	const walk = (at: string, path: string) => {
		for (const entry of readdirSync(at, { withFileTypes: true })) {
			const said = path === "" ? entry.name : `${path}/${entry.name}`;
			const lies = join(at, entry.name);
			if (entry.isDirectory()) walk(lies, said);
			else if (entry.isFile()) files.push([said, lstatSync(lies).size]);
			else others += 1;
		}
	};
	walk(folder, "");
	return { ...wholeOf(files), others };
}

/** What was placed, and what stayed. */
interface Placed {
	/** The files that stayed, and their bytes. */
	files: number;
	bytes: number;
	readonly stayed: Stayed[];
}

/** Whether the plain files at `one` and `other` hold the same bytes. */
function sameBytes(one: string, other: string): boolean {
	const a = openSync(one, READ_AS_FILE);
	try {
		const b = openSync(other, READ_AS_FILE);
		try {
			const here = Buffer.alloc(HELD_AT_ONCE);
			const there = Buffer.alloc(HELD_AT_ONCE);
			for (let at = 0; ; ) {
				const got = readSync(a, here, 0, here.length, at);
				const also = readSync(b, there, 0, there.length, at);
				if (got !== also) return false;
				if (got === 0) return true;
				if (!here.subarray(0, got).equals(there.subarray(0, got))) {
					return false;
				}
				at += got;
			}
		} finally {
			closeSync(b);
		}
	} finally {
		closeSync(a);
	}
}

/**
 * Why the file that came at `came` isn't put over what `stood` is
 * at `over`; nothing where it is; and none said where what stands
 * already holds its bytes.
 */
function whyKept(came: string, over: string, stood: Stats): string | undefined {
	if (stood.isSymbolicLink()) return "a link stands at its name here";
	if (stood.isDirectory()) return "a folder stands at its name here";
	if (!stood.isFile()) return `what stands at its name here is ${WHY.other}`;
	const comes = lstatSync(came);
	if (stood.mtimeMs <= comes.mtimeMs) return undefined;
	return stood.size === comes.size && sameBytes(came, over) ? "" : WHY.newer;
}

/**
 * Moves each entry of the folder `from` into the folder `to`, whose
 * path in the scratch is `path`: by a rename where nothing stands
 * at its name, into the folder that stands there where both are
 * one, and over a plain file that isn't newer.
 */
function put(from: string, to: string, path: string, placed: Placed): void {
	for (const entry of readdirSync(from, { withFileTypes: true })) {
		const came = join(from, entry.name);
		const over = join(to, entry.name);
		const said = path === "" ? entry.name : `${path}/${entry.name}`;
		const stood = lstatSync(over, { throwIfNoEntry: false });
		if (stood === undefined) {
			renameSync(came, over);
		} else if (entry.isDirectory() && stood.isDirectory()) {
			put(came, over, said, placed);
		} else if (entry.isDirectory()) {
			const held = countedIn(came);
			placed.files += held.files;
			placed.bytes += held.bytes;
			const why = "what stands at its name here is no folder";
			placed.stayed.push({ path: `${said}/`, why });
		} else {
			const why = whyKept(came, over, stood);
			if (why === undefined) {
				renameSync(came, over);
			} else if (why !== "") {
				placed.files += 1;
				placed.bytes += lstatSync(came).size;
				placed.stayed.push({ path: said, why });
			}
		}
	}
}

/**
 * Places the scratch `placing` names: the paths its last pass says
 * gone taken out of its folder, the carry's archive laid into it,
 * the folder counted against what the done file says, and then each
 * entry moved into the scratch. What was laid and what stayed, as a
 * laying says it, with the count; or the scratch named whole, not
 * laid, where the folder doesn't hold up, which then stays.
 */
export function placeAhead(placing: Placing): PlacedAhead {
	const { scratch, from, session, said, archive, now } = placing;
	const stands = standsIn(placing);
	const folder = aheadFolderOf(scratch, from, session);
	const lies = `bulk/${from}/${session}.ahead/`;
	if (!stands.whole || stands.cut !== undefined || stands.pass !== said.after) {
		const stood = stands.pass === 0 ? "none" : `pass ${stands.pass}`;
		const how = stands.whole ? "" : ", and not whole";
		return notLaid(
			`its carry follows pass ${said.after} of those sent ahead, and ${stood} stands here${how}; what came lies in ${lies}`,
		);
	}
	try {
		keepStands(placing, { ...stands, whole: false, cut: said.after + 1 });
		const kept = takenOut(folder, said.gone);
		const last =
			archive === undefined
				? undefined
				: layScratch({ archive, scratch: folder, now });
		const unlaid = [...kept, ...(last?.stayed ?? [])];
		if (last?.laid === false || last?.more !== undefined || unlaid.length > 0) {
			const named = unlaid.map(({ path, why }) => `${path} (${why})`);
			return notLaid(
				`what changed since pass ${said.after} wasn't laid whole over it: ${named.join(", ")}; what came lies in ${lies}`,
			);
		}
		const counted = countedIn(folder);
		const { files, bytes, sha256 } = counted;
		if (
			counted.others > 0 ||
			files !== said.files ||
			bytes !== said.bytes ||
			sha256 !== said.sha256
		) {
			return notLaid(
				`what was sent ahead holds ${files} files and ${bytes} bytes here, where its done file says ${said.files} and ${said.bytes} or names them otherwise; it lies in ${lies}`,
			);
		}
		flushed(folder);
		const placed: Placed = { files: 0, bytes: 0, stayed: [] };
		put(folder, scratch, "", placed);
		removeTree(folder);
		flushed(scratch);
		keepStands(placing, { pass: 0, whole: false });
		return {
			laid: true,
			files: files - placed.files,
			bytes: bytes - placed.bytes,
			...saidOf(placed.stayed),
			counted: { files, bytes, sha256 },
		};
	} catch (error) {
		return notLaid(
			`what was sent ahead couldn't be placed (${messageOf(error)}); what came lies in ${lies}`,
		);
	}
}
