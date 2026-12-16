/**
 * Lays the parts of a carried scratch into the quest's scratch where
 * its session lands, and takes each away once it is laid.
 *
 * A scratch past one archive's bounds comes in parts (scratch-parts.ts),
 * which the node brought to `bulk/<the machine left>/` right in the
 * scratch before it asked any start here, each held to the sum its
 * done file says. That is the node's word and the done file's, and a
 * fenced command of the quest writes that folder too, so neither is
 * taken: each part is opened as a plain file through no link, in a
 * folder that is the scratch's own through no link, and its bytes
 * and their SHA-256 are counted here against the done file's. The
 * folder is held open and gone by as it is held, so a link put
 * where it stood since is never gone through; where a system gives
 * a held folder no path of its own it is gone by as it is named,
 * which leaves an instant. Every
 * part is so counted before any is laid: what a scratch holds is
 * only known whole, so one of which a part is missing or damaged is
 * laid in none.
 *
 * The sums are against a part damaged or cut short on its way, not
 * against a command that writes one. A part opened again to be laid
 * is asked whether it is the file that was summed, by its place on
 * the disk, its size and when it was last changed; past that, the
 * laying's own rules stand, as they do for an archive
 * (scratch-laid.ts): every name is judged again, the session's list
 * is read only as the first part's first entry, and nothing is
 * written through a link. A part holds entries to a part's bound and
 * a file of any size, which is read a piece at a time.
 *
 * A part read to its end is taken away at once, by its own name, so
 * a scratch and its parts never stand on the disk whole together:
 * the room a landing needs is the scratch and one part. That holds
 * for a part of which a file stayed for what stands at its name
 * here, as it does for an archive: what stands here is the landing's
 * to keep. The part the laying ended in stays, with each after it,
 * named: they are this machine's only copy of what they hold. The
 * parts' folder goes where that leaves it empty, and what else lies
 * there, a session's own file or a part the node left half-brought,
 * is not this harness's to take.
 *
 * It is read and written on the caller's thread, as an archive is.
 */

import { createHash } from "node:crypto";
import {
	closeSync,
	constants,
	existsSync,
	fstatSync,
	openSync,
	readSync,
	rmdirSync,
	rmSync,
	type Stats,
} from "node:fs";
import { basename, dirname, join } from "node:path";
import { count } from "../../ui/count.ts";
import { errnoOf } from "../files/errno.ts";
import { messageOf } from "./message.ts";
import { BOUNDS, BULK, type Stayed, saidOf } from "./scratch-goes.ts";
import { layingInto, type ScratchLaid } from "./scratch-laid.ts";
import { PART_BOUNDS, type Part, partsFolderOf } from "./scratch-parts.ts";

/** What laying a scratch's parts needs. */
export interface PartsLaying {
	/** The parts, as the done file names them, in their order. */
	readonly parts: readonly Part[];
	/** The folder they lie in: `bulk/<the machine left>/` in the scratch. */
	readonly from: string;
	/** The quest's scratch folder here. */
	readonly scratch: string;
	/** This machine's clock, in milliseconds. */
	readonly now: number;
	/** A part's entries; {@link PART_BOUNDS}' unless a test names its own. */
	readonly bounds?: { readonly entries: number };
}

/** How a part is opened: no link followed, no pipe waited on. */
const READ_AS_FILE =
	constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK;

/** How the parts' folder is held open: as a folder, through no link. */
const HOLD_FOLDER =
	constants.O_RDONLY | constants.O_DIRECTORY | constants.O_NOFOLLOW;

/** Where a system gives each file a program holds open a path. */
const HELD_PATHS = "/proc/self/fd";

/** How many bytes of a part are summed at once. */
const SUMMED_AT_ONCE = 1024 * 1024;

/** Why no part is laid where their folder isn't the scratch's own. */
const NO_FOLDER =
	"the folder its parts lie in here is no folder of the scratch's own";

/** What a part's sum was counted over: which file, as it then stood. */
type Summed = Pick<Stats, "ino" | "dev" | "size" | "mtimeMs" | "ctimeMs">;

/**
 * What an arrival says of the parts its done file names, `named` as
 * {@link partsNamedIn} answers them: laid from the folder of
 * `machine`, the one the session left, or not laid where the list
 * is none a carry writes. Nothing where the done file names none.
 */
export function partsLaid(
	named: readonly Part[] | string | undefined,
	landing: {
		readonly machine: string;
		readonly scratch: string;
		readonly now: number;
	},
): ScratchLaid | undefined {
	if (named === undefined) return undefined;
	if (typeof named === "string") return notLaid({ path: "./", why: named });
	const { machine, scratch, now } = landing;
	const from = partsFolderOf(scratch, machine);
	return layParts({ parts: named, from, scratch, now });
}

/**
 * What is said of the parts a done file names beside an archive it
 * names too: none is laid, the scratch named whole and needed. No
 * carry writes both, and a fenced command can write a done file.
 */
export function partsBeside(
	named: readonly Part[] | string | undefined,
): readonly Stayed[] {
	if (named === undefined) return [];
	const why =
		typeof named === "string"
			? named
			: `its done file names an archive and ${count(named.length, "part")}, where a carry writes one or the other, so no part was laid`;
	return [{ path: "./", why }];
}

/**
 * Lays the parts into the scratch. Where one isn't there or doesn't
 * hold up, the answer says the scratch wasn't laid whole and names
 * that part with why; an arrival is never stopped by one.
 */
export function layParts(laying: PartsLaying): ScratchLaid {
	let folder: number | undefined;
	try {
		folder = heldFolder(laying);
		if (folder === undefined) {
			const path = `${BULK}/${basename(laying.from)}/`;
			return notLaid({ path, why: NO_FOLDER });
		}
		const within = pathOf(folder, laying.from);
		const summed = summedIn(within, laying.parts);
		if (!Array.isArray(summed)) return notLaid(summed);
		const laid = laidFrom(within, laying, summed);
		if (laid.laid) emptied(laying.from);
		return laid;
	} catch (error) {
		const why = `its parts couldn't be read (${messageOf(error)})`;
		return notLaid({ path: "./", why });
	} finally {
		if (folder !== undefined) closeSync(folder);
	}
}

/** A scratch of which no part was laid, for `why`. */
function notLaid(why: Stayed): ScratchLaid {
	return { laid: false, files: 0, bytes: 0, ...saidOf([why]) };
}

/**
 * The path to go by to the folder held open as `fd`, which stood at
 * `at`: the held folder's own where a system gives it one.
 */
function pathOf(fd: number, at: string): string {
	return existsSync(HELD_PATHS) ? `${HELD_PATHS}/${fd}` : at;
}

/** The folder at `at` held open, or nothing where none or a link stands. */
function heldAt(at: string): number | undefined {
	try {
		return openSync(at, HOLD_FOLDER);
	} catch (error) {
		const code = errnoOf(error) ?? "";
		if (["ENOENT", "ENOTDIR", "ELOOP"].includes(code)) return undefined;
		throw error;
	}
}

/**
 * The parts' folder held open, or nothing where it, or the folder
 * of the harness's own it lies in, is a link, no folder, not there,
 * or not right in the scratch.
 */
function heldFolder(laying: PartsLaying): number | undefined {
	const above = dirname(laying.from);
	if (above !== join(laying.scratch, BULK)) return undefined;
	const bulk = heldAt(above);
	if (bulk === undefined) return undefined;
	try {
		return heldAt(join(pathOf(bulk, above), basename(laying.from)));
	} finally {
		closeSync(bulk);
	}
}

/** The part at `at` opened, or why it can't be. */
function openedAt(at: string): number | string {
	try {
		return openSync(at, READ_AS_FILE);
	} catch (error) {
		const code = errnoOf(error);
		if (code === "ENOENT") return "it isn't here";
		if (code === "ELOOP") return "it is a link";
		return `it couldn't be opened (${code ?? messageOf(error)})`;
	}
}

/**
 * Counts each of `parts`, in the folder `within`, against what its
 * done file says of it; answers what each was counted over, or the
 * first that doesn't hold up, and why.
 */
function summedIn(within: string, parts: readonly Part[]): Summed[] | Stayed {
	const summed: Summed[] = [];
	for (const part of parts) {
		const fd = openedAt(join(within, part.file));
		const counted = typeof fd === "string" ? fd : countedAs(fd, part);
		if (typeof counted === "string") {
			return { path: part.file, why: `${counted}, so no part was laid` };
		}
		summed.push(counted);
	}
	return summed;
}

/**
 * The part held open as `fd`, closed here, as it stood while its
 * bytes were counted; or why it isn't the one `part` says.
 */
function countedAs(fd: number, part: Part): Summed | string {
	try {
		const stood = fstatSync(fd);
		if (!stood.isFile()) return "it is no plain file";
		if (stood.size !== part.bytes) {
			return `it holds ${stood.size} bytes where its done file says ${part.bytes}`;
		}
		const sum = createHash("sha256");
		const held = Buffer.alloc(Math.min(part.bytes, SUMMED_AT_ONCE));
		for (let at = 0; at < part.bytes; ) {
			const got = readSync(fd, held, 0, held.length, at);
			if (got === 0) return "it ends before the bytes its done file says";
			sum.update(held.subarray(0, got));
			at += got;
		}
		return sum.digest("hex") === part.sha256
			? stood
			: "its sum isn't the one its done file says";
	} finally {
		closeSync(fd);
	}
}

/** Whether what `fd` holds open is the file `summed` was counted over. */
function isSummed(fd: number, summed: Summed | undefined): boolean {
	const stands = fstatSync(fd);
	const same = (field: keyof Summed) => stands[field] === summed?.[field];
	return (["ino", "dev", "size", "mtimeMs", "ctimeMs"] as const).every(same);
}

/**
 * Lays each part in turn as one scratch and takes it away once it
 * is read to its end; the laying ends at the first that isn't, which
 * stays with each after it.
 */
function laidFrom(
	within: string,
	laying: PartsLaying,
	summed: readonly Summed[],
): ScratchLaid {
	const into = layingInto({
		scratch: laying.scratch,
		now: laying.now,
		bounds: {
			...BOUNDS,
			archiveBytes: Number.POSITIVE_INFINITY,
			fileBytes: Number.POSITIVE_INFINITY,
			entries: laying.bounds?.entries ?? PART_BOUNDS.entries,
		},
	});
	for (const [at, part] of laying.parts.entries()) {
		const file = join(within, part.file);
		const fd = openedAt(file);
		let ended: string | undefined;
		if (typeof fd === "string") ended = fd;
		else {
			try {
				ended = isSummed(fd, summed[at])
					? into.lay({ fd, size: part.bytes })
					: "it was written since its sum was counted";
			} finally {
				closeSync(fd);
			}
		}
		if (ended !== undefined) {
			const why = `${ended}, and it stays here, as does each part after it`;
			return into.said([{ path: part.file, why }]);
		}
		rmSync(file, { force: true });
	}
	return into.said([]);
}

/**
 * Takes the parts' folder at `from` away, and then the one above
 * it, where each is left empty. One that holds something else stays
 * with it: the parts are laid, and an arrival is stopped by none.
 */
function emptied(from: string): void {
	for (const folder of [from, dirname(from)]) {
		try {
			rmdirSync(folder);
		} catch {
			// It holds something else, which is not this harness's to take.
			return;
		}
	}
}
