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
 * left still holds every file. An archive that hasn't come yet is
 * said as a laying says one, with the folder untouched, so
 * `pi-carry lays` places the scratch once it lands
 * (scratch-late.ts).
 *
 * What was placed is kept in this machine's state, by the carry
 * that brought it, so an arrival of the same carry asked again
 * says what the first did and not that no pass stands.
 */

import {
	closeSync,
	lstatSync,
	mkdirSync,
	openSync,
	readdirSync,
	readFileSync,
	readSync,
	renameSync,
	type Stats,
} from "node:fs";
import { basename, dirname, join } from "node:path";
import { removeTree } from "../files/remove-tree.ts";
import { isRecord } from "../record.ts";
import { writeWhole } from "../write-whole.ts";
import { carryOf } from "./arrival-holds.ts";
import { scratchSaid } from "./arrival-record.ts";
import type { Handover } from "./handover.ts";
import { messageOf } from "./message.ts";
import { aheadFolderOf, GONE_MOST, isGonePath } from "./scratch-ahead.ts";
import { HELD_BY_ANOTHER } from "./scratch-ahead-held.ts";
import {
	flushed,
	folderHeld,
	keepStands,
	standsIn,
	takenOut,
} from "./scratch-ahead-laid.ts";
import {
	type Counted,
	type Whole,
	wholeIn,
	wholeOf,
} from "./scratch-counted.ts";
import { type Stayed, saidOf, WHY } from "./scratch-goes.ts";
import { isGzippedName } from "./scratch-gzipped.ts";
import {
	ARCHIVE_ABSENT,
	type Laying,
	layScratch,
	READ_AS_FILE,
	type ScratchLaid,
} from "./scratch-laid.ts";
import { recordOf } from "./scratch-parts-record.ts";
import { layCrossed } from "./scratch-unzipped.ts";

/** The name, in this machine's state, a scratch placed is kept under. */
const PLACED = "carry-ahead-placed";

/** How many bytes of two files are held against each other at once. */
const HELD_AT_ONCE = 1024 * 1024;

/** What a done file says of the last pass its carry packed. */
export interface LastSaid extends Whole {
	/** The number of the pass it follows. */
	readonly after: number;
	/** The paths gone from the scratch since that pass. */
	readonly gone: readonly string[];
}

/**
 * A scratch laid from the passes sent ahead of its carry, with what
 * its folder was counted to hold before it was placed, where that
 * was what the done file says the scratch held in all.
 */
export type PlacedAhead = ScratchLaid & Counted;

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
	/** The carry that brought it, as its done file names it. */
	readonly carry?: string | undefined;
	/** Why it wasn't placed where its archive isn't there, in its arrival's words. */
	readonly absent?: string | undefined;
}

/** A carry's scratch to lay, which may have been sent ahead. */
export interface Carried {
	readonly handover: Handover;
	/** The quest's scratch folder here. */
	readonly scratch: string;
	/** The machine the session left. */
	readonly from: string;
	/** Where the carry's archive lies, where its done file names one. */
	readonly archive?: string | undefined;
	/** This machine's clock, in milliseconds. */
	readonly now: number;
	/** Why it wasn't laid where its archive isn't there. */
	readonly absent?: string | undefined;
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
	const whole = wholeIn({ files, bytes, sha256 });
	if (whole === undefined) {
		return `${file} says no count or no sum of what its scratch holds`;
	}
	return { after, gone, ...whole };
}

/** The file what `placing` placed is kept in. */
function placedIn({ scratch, from, session }: Placing): string {
	return recordOf(scratch, from, session, PLACED);
}

/**
 * What an earlier arrival of `placing`'s carry placed, as it said
 * it; nothing where none did, or the one kept is another carry's.
 */
function placedBefore(placing: Placing): PlacedAhead | undefined {
	let read: unknown;
	try {
		read = JSON.parse(readFileSync(placedIn(placing), "utf8"));
	} catch {
		// None was written, or one that is no record: none was placed.
		return undefined;
	}
	if (!isRecord(read) || placing.carry === undefined) return undefined;
	if (read.carry !== placing.carry) return undefined;
	const laid = scratchSaid(read.laid);
	const same = laid?.counted?.sha256 === placing.said.sha256;
	return laid?.laid === true && same ? laid : undefined;
}

/** Keeps `laid` as what `placing`'s carry placed, where it names its carry. */
function keepPlaced(placing: Placing, laid: PlacedAhead): void {
	if (placing.carry === undefined) return;
	const file = placedIn(placing);
	mkdirSync(dirname(file), { recursive: true });
	const kept = { carry: placing.carry, laid };
	writeWhole(file, `${JSON.stringify(kept)}\n`, { durable: true });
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
 * laid, where the folder doesn't hold up, which then stays. Where
 * the pass doesn't stand and an earlier arrival of the same carry
 * placed it, what that one said; and where the archive isn't there
 * yet, that, with nothing touched.
 */
export function placeAhead(placing: Placing): PlacedAhead {
	const letGo = folderHeld(placing);
	if (letGo === undefined) {
		const { from, session } = placing;
		return notLaid(
			`${HELD_BY_ANOTHER}; what came lies in bulk/${from}/${session}.ahead/`,
		);
	}
	try {
		return placedAlone(placing);
	} finally {
		letGo();
	}
}

/** Places as {@link placeAhead} does, the folder held for this process alone. */
function placedAlone(placing: Placing): PlacedAhead {
	const { scratch, from, session, said, archive, now } = placing;
	const stands = standsIn(placing);
	const folder = aheadFolderOf(scratch, from, session);
	const lies = `bulk/${from}/${session}.ahead/`;
	if (!stands.whole || stands.cut !== undefined || stands.pass !== said.after) {
		const before = placedBefore(placing);
		if (before !== undefined) return before;
		const stood = stands.pass === 0 ? "none" : `pass ${stands.pass}`;
		const how = stands.whole ? "" : ", and not whole";
		return notLaid(
			`its carry follows pass ${said.after} of those sent ahead, and ${stood} stands here${how}; what came lies in ${lies}`,
		);
	}
	if (
		archive !== undefined &&
		lstatSync(archive, { throwIfNoEntry: false }) === undefined
	) {
		const why = placing.absent ?? ARCHIVE_ABSENT;
		const lacked = [{ path: basename(archive), why }];
		return { laid: false, files: 0, bytes: 0, ...saidOf(lacked) };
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
		const laid = {
			laid: true,
			files: files - placed.files,
			bytes: bytes - placed.bytes,
			...saidOf(placed.stayed),
			counted: { files, bytes, sha256 },
		};
		// Before the pass is kept as gone, so one is always there to read.
		keepPlaced(placing, laid);
		keepStands(placing, { pass: 0, whole: false });
		return laid;
	} catch (error) {
		return notLaid(
			`what was sent ahead couldn't be placed (${messageOf(error)}); what came lies in ${lies}`,
		);
	}
}

/**
 * Places the scratch of the carry `carried` names where its done
 * file says it follows a pass sent ahead ({@link placeAhead}), and
 * says what came of it; nothing where its scratch went as a carry's
 * always has, which is then laid as one. A done file that names a
 * pass in no shape a carry writes, or an archive that crossed
 * gzipped, which no last pass does, has the scratch named whole and
 * not laid.
 */
export function aheadPlaced(carried: Carried): PlacedAhead | undefined {
	const { handover, archive } = carried;
	const said = lastNamedIn(handover);
	if (said === undefined) return undefined;
	if (typeof said === "string") {
		return notLaid(`${said}, so what was sent ahead wasn't placed`);
	}
	if (archive !== undefined && isGzippedName(basename(archive))) {
		return notLaid(
			"its done file names a gzipped archive after a pass sent ahead, as no carry writes one, so what was sent ahead wasn't placed",
		);
	}
	const { session } = handover;
	return placeAhead({ ...carried, session, said, carry: carryOf(handover.at) });
}

/**
 * Lays the archive `laying` names for the carry whose done file is
 * `handover`, from the machine `from`: placed after the passes sent
 * ahead where the done file says it follows one
 * ({@link aheadPlaced}), and laid as scratch-unzipped.ts's
 * `layCrossed` lays one otherwise.
 */
export function layCarried(
	laying: Laying & Pick<Carried, "from" | "handover">,
): ScratchLaid {
	return aheadPlaced(laying) ?? layCrossed(laying);
}
