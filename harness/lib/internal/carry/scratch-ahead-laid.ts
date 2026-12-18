/**
 * Lays a pass ahead of a carry (scratch-ahead.ts) on the machine its
 * session would land on, and keeps which pass stands there.
 *
 * A pass is laid into a folder of the harness's own, beside the
 * parts it came in: `bulk/<the machine left>/<session>.ahead/` in
 * the quest's scratch. Not into the scratch itself: the session
 * still runs elsewhere, another session of its quest may run here,
 * and a landing named ahead may never be taken. The carry, when it
 * comes, puts the folder's files in their places
 * (scratch-ahead-placed.ts).
 *
 * A pass is laid as a scratch's parts are, by the same judge of
 * every name in them (scratch-parts-laid.ts), after the paths it
 * names gone are taken out of the folder, each through no link
 * (scratch-ahead-folders.ts). A file that differs from the copy an
 * earlier pass brought is laid over it whatever their times: no
 * session writes this folder, and a file dated ahead of this
 * machine's clock, as one written seconds ago on a machine whose
 * clock runs ahead is, would otherwise be kept and the pass stand
 * not whole. A pass that holds the scratch whole has the folder
 * emptied first, and is laid whatever stands: under a number at or
 * below the one that stands it is a numbering begun again, as by a
 * machine that lost what it kept of its passes, unless it is that
 * very pass brought twice.
 * Its files are flushed to the disk once, after them all, which at
 * five gibibytes took 5.5 seconds where a flush a file took 14, and
 * 19.5 against 309 at two hundred thousand files (18 December
 * 2026): a pass cut short is never built on, so nothing is lost
 * with it. That flush is the system's sync of one disk
 * (disk-synced.ts), which Linux alone gives; elsewhere each file
 * is flushed as it is laid.
 *
 * Which pass stands is kept in the scratch, beside its records of
 * its arrivals: a node lays a pass as a run in the agent fence,
 * which can't write this machine's state (scratch-ahead-record.ts).
 * It is written down that a pass is being laid before
 * the folder is touched and that it stands only once its files are
 * flushed, so a laying cut short leaves a record that says so, and
 * then only a pass that holds the scratch whole is laid. A pass
 * stands whole where every file it brought was laid: one that left
 * a file out is laid as far as it went and said so, and no carry
 * follows it.
 *
 * One process at a time lays into a folder or places it
 * (scratch-ahead-held.ts): whoever comes second is refused, and
 * asks again.
 *
 * A landing named ahead may never be taken. What its passes left
 * is then taken away ({@link passesDropped}): the folder, each part
 * of a pass that was never laid, and which pass stands, so the
 * second copy of a scratch is off the disk and only a pass that
 * holds the scratch whole is laid there after.
 */

import { createHash } from "node:crypto";
import {
	closeSync,
	fstatSync,
	lstatSync,
	mkdirSync,
	openSync,
	readdirSync,
	rmdirSync,
	unlinkSync,
} from "node:fs";
import { basename, dirname, join } from "node:path";
import { errnoOf } from "../files/errno.ts";
import { removeNamedIn } from "../files/remove-tree.ts";
import { isRecord } from "../record.ts";
import { diskSynced, type Synced } from "./disk-synced.ts";
import { messageOf } from "./message.ts";
import {
	type AheadSaid,
	aheadFolderOf,
	isAheadPartOf,
} from "./scratch-ahead.ts";
import {
	byHeld,
	FOLDER_MOVED,
	type HeldFolder,
	heldUnder,
	letGo,
	nameIn,
	pathOf,
} from "./scratch-ahead-folders.ts";
import { HELD_BY_ANOTHER } from "./scratch-ahead-held.ts";
import {
	type AheadRecord,
	aheadForgotten,
	aheadHeld,
	aheadKeep,
	aheadKnown,
	aheadRead,
	aheadRecordOf,
} from "./scratch-ahead-record.ts";
import { BULK, type Stayed } from "./scratch-goes.ts";
import { HELD_PATHS, HOLD_FOLDER } from "./scratch-laid.ts";
import { type Part, partsFolderOf } from "./scratch-parts.ts";
import { layParts } from "./scratch-parts-laid.ts";

/** How many folders are held open at once while paths are taken out. */
const HELD_MOST = 64;

/** Which pass stands in a folder, as this machine keeps it. */
export interface Stands {
	/** The last pass laid to its end; 0 where none was. */
	readonly pass: number;
	/** Whether every file each pass brought was laid. */
	readonly whole: boolean;
	/** The pass a laying began on and didn't end, where one did. */
	readonly cut?: number;
	/**
	 * What tells the pass that stands from another of its number: the
	 * sum of its parts as its ahead file named them.
	 */
	readonly parts?: string;
	/**
	 * Set, beside `cut`, where what was cut short is a placing that
	 * had counted the folder whole and begun to move it: the sum its
	 * carry's done file says, so that carry's arrival asked again
	 * moves the rest (scratch-ahead-placed.ts).
	 */
	readonly placing?: string;
}

/** A pass to lay: whose it is, where, and what its file says. */
export interface PassLaying {
	/** The quest's scratch folder here. */
	readonly scratch: string;
	/** The machine the session runs on, which sent it. */
	readonly from: string;
	readonly session: string;
	/** The pass, as its ahead file names it. */
	readonly said: AheadSaid;
	/** This machine's clock, in milliseconds. */
	readonly now: number;
	/**
	 * Syncs the disk the folder lies on whole, or false where none
	 * does and each file is flushed; the system's own left out.
	 */
	readonly synced?: Synced | false;
}

/** What came of laying a pass. */
export type PassLaid =
	| {
			/** The pass that now stands here. */
			readonly pass: number;
			/** Whether it stands whole, so a carry may follow it. */
			readonly whole: boolean;
			readonly files: number;
			readonly bytes: number;
			/** Each path that wasn't laid or taken out, with why. */
			readonly stayed: readonly Stayed[];
	  }
	| {
			/** Why it wasn't laid. */
			readonly not: string;
			/** Set where only a pass that holds the scratch whole is laid. */
			readonly wholeNext?: true;
	  };

/** A scratch, the machine a session left or runs on, and the session. */
type Folder = Pick<PassLaying, "scratch" | "from" | "session">;

/**
 * The most bytes of which pass stands that are read: a number, two
 * words and two sums.
 */
const STANDS_MOST = 4096;

/** The record the pass that stands in `folder`'s folder is kept in. */
function keptIn({ scratch, from, session }: Folder): AheadRecord | undefined {
	return aheadRecordOf(scratch, from, session, "ahead-stands");
}

/**
 * Whether this machine keeps which pass of `folder`'s session
 * stands here: it does from a pass's first laying until what the
 * passes left is taken away, placed or not.
 */
export function passesKnown(folder: Folder): boolean {
	return aheadKnown(keptIn(folder));
}

/** Which pass stands in `folder`'s folder; none where none is kept. */
export function standsIn(folder: Folder): Stands {
	const none = { pass: 0, whole: false };
	let read: unknown;
	try {
		read = JSON.parse(aheadRead(keptIn(folder), STANDS_MOST) ?? "");
	} catch {
		// None was written, or one that is no record: none stands.
		return none;
	}
	if (!isRecord(read)) return none;
	const { pass, whole, cut, parts, placing } = read;
	if (typeof pass !== "number" || !Number.isSafeInteger(pass) || pass < 0) {
		return none;
	}
	if (typeof whole !== "boolean") return none;
	return {
		pass,
		whole,
		...(typeof cut === "number" ? { cut } : {}),
		...(typeof parts === "string" ? { parts } : {}),
		...(typeof placing === "string" ? { placing } : {}),
	};
}

/** Keeps `stands` as what stands in `folder`'s folder, flushed. */
export function keepStands(folder: Folder, stands: Stands): void {
	aheadKeep(keptIn(folder), `${JSON.stringify(stands)}\n`, "this pass");
}

/**
 * Holds `folder`'s folder for this process alone, to lay into it
 * or place it: what lets it go, or nothing where another holds it.
 */
export function folderHeld(folder: Folder): (() => void) | undefined {
	return aheadHeld(keptIn(folder));
}

/** Why a folder's parts can't be reached where they lie. */
export const NO_PARTS_FOLDER =
	"the folder its parts lie in here is no folder of the scratch's own";

/**
 * The folder `folder`'s parts lie in, `bulk/<the machine left>/` in
 * its scratch, held open from the scratch down through no link;
 * nothing where one of them is a link or no folder.
 */
export function partsHeld({ scratch, from }: Folder): HeldFolder | undefined {
	try {
		return heldUnder(scratch, [BULK, from]);
	} catch {
		// A link, or no folder, on the way: nothing is laid through it.
		return undefined;
	}
}

/** The name of the folder `session`'s passes are laid in, among its parts. */
export const laidNameOf = (session: string): string => `${session}.ahead`;

/**
 * Empties the folder `session`'s passes are laid in, in the parts'
 * folder `parts`, whatever stands at its name, and makes it.
 */
function madeEmpty(parts: HeldFolder, session: string): void {
	removeNamedIn(pathOf(parts), laidNameOf(session));
	mkdirSync(nameIn(parts, laidNameOf(session)));
}

/**
 * Takes each of `gone`, paths of the folder at `folder`, out of it:
 * a file, or a folder that holds nothing, deepest first, each
 * through folders held open so no link leads elsewhere. Where a
 * held folder has no path of its own (`held` false, as off Linux),
 * one is gone by where it stood, and only while it and each folder
 * above it still stand there. Answers each that stands and
 * couldn't be taken out, with why.
 */
export function takenOut(
	folder: string,
	gone: readonly string[],
	byPath: boolean = byHeld(),
): Stayed[] {
	const held = new Map<string, number>();
	const kept: Stayed[] = [];
	// The folder `within` the one laid into, held open; none where a
	// link or no folder stands on the way to it.
	const heldAt = (within: string): number | undefined => {
		const has = held.get(within);
		if (has !== undefined) return has;
		const above = within === "" ? undefined : heldAt(aboveOf(within));
		if (within !== "" && above === undefined) return undefined;
		const at =
			above === undefined || !byPath
				? join(folder, within)
				: join(HELD_PATHS, String(above), basename(within));
		try {
			const fd = openSync(at, HOLD_FOLDER);
			held.set(within, fd);
			return fd;
		} catch {
			// Not there, no folder, or a link: nothing under it is taken out.
			return undefined;
		}
	};
	// Whether the folder `within`, held open, and each above it stand
	// where they were opened.
	const stillAt = (within: string): boolean => {
		const fd = held.get(within);
		if (fd === undefined) return false;
		const at = lstatSync(join(folder, within), { throwIfNoEntry: false });
		const open = fstatSync(fd);
		const same =
			at?.isDirectory() === true && at.ino === open.ino && at.dev === open.dev;
		return same && (within === "" || stillAt(aboveOf(within)));
	};
	const close = () => {
		for (const fd of held.values()) closeSync(fd);
		held.clear();
	};
	try {
		for (const path of [...gone].sort().reverse()) {
			if (held.size >= HELD_MOST) close();
			const above = heldAt(aboveOf(path));
			if (above === undefined) continue;
			if (!(byPath || stillAt(aboveOf(path)))) {
				kept.push({ path, why: `${GONE_AND_STANDS} (${FOLDER_MOVED})` });
				continue;
			}
			const at = byPath
				? join(HELD_PATHS, String(above), basename(path))
				: join(folder, path);
			const why = whyStands(at);
			if (why !== undefined) kept.push({ path, why });
		}
	} finally {
		close();
	}
	return kept;
}

/** How the why of a path that is gone and stands here opens. */
const GONE_AND_STANDS =
	"it is gone from the scratch and couldn't be taken out here";

/** The folder a path of a scratch lies in; none said for one at its top. */
function aboveOf(path: string): string {
	return path.includes("/") ? dirname(path) : "";
}

/** Takes out what stands at `at`; why it stands still, or nothing. */
function whyStands(at: string): string | undefined {
	try {
		const stood = lstatSync(at, { throwIfNoEntry: false });
		if (stood === undefined) return undefined;
		if (stood.isDirectory()) rmdirSync(at);
		else unlinkSync(at);
		return undefined;
	} catch (error) {
		const code = errnoOf(error);
		if (code === "ENOENT") return undefined;
		const why =
			code === "ENOTEMPTY" ? "it holds what no pass brought" : messageOf(error);
		return `${GONE_AND_STANDS} (${why})`;
	}
}

/** Why a pass, or a placing, stops where its one flush fails. */
export const NOT_FLUSHED = "what was laid couldn't be flushed to the disk";

/**
 * How what a pass laid is flushed to the disk once, after it all:
 * the way `named`, or the system's own where none is; nothing where
 * there is none, as off Linux or where `named` is false, and each
 * file is then flushed as it is laid (disk-synced.ts).
 */
export function syncedBy(
	named: Synced | false | undefined,
): Synced | undefined {
	return (named ?? diskSynced()) || undefined;
}

/**
 * What tells a pass that named `parts` from another of its number:
 * the SHA-256 of their names, bytes and sums.
 */
function sumOf(parts: readonly Part[]): string {
	return createHash("sha256").update(JSON.stringify(parts)).digest("hex");
}

/**
 * Why the pass `said` isn't laid over what `stands`, or nothing: it
 * must follow no pass later than the one that stands, and after a
 * laying cut short only a pass that holds the scratch whole is laid.
 */
function whyNotOver(
	said: AheadSaid,
	stands: Stands,
): { readonly not: string; readonly wholeNext: true } | undefined {
	if (said.after === 0) return undefined;
	if (stands.cut !== undefined) {
		const not = `a laying of pass ${stands.cut} here was cut short, so only a pass that holds the scratch whole is laid`;
		return { not, wholeNext: true };
	}
	if (said.after > stands.pass) {
		const stood = stands.pass === 0 ? "none" : `pass ${stands.pass}`;
		const not = `it follows pass ${said.after}, and ${stood} stands here`;
		return { not, wholeNext: true };
	}
	return undefined;
}

/**
 * Lays the pass `laying` names into its session's folder here, from
 * the parts a node brought: the paths it names gone taken out, then
 * each part laid, then all of it flushed. Answers the pass that
 * stands, the one asked or a later one already laid, and whether
 * it stands whole; or why it wasn't laid, with the folder as it was.
 */
export function layPass(laying: PassLaying): PassLaid {
	const letGo = folderHeld(laying);
	if (letGo === undefined) return { not: HELD_BY_ANOTHER };
	try {
		return laidAlone(laying);
	} finally {
		letGo();
	}
}

/**
 * Takes away what the passes of `folder`'s session left here: the
 * folder they were laid in, each part of one that was never laid,
 * and which pass stands. Whether any of it stood. Which pass
 * stands goes first: a dropping cut short then leaves a folder no
 * record speaks for, which only a pass that holds the scratch
 * whole is laid over, and never a record of a folder that is gone.
 * Whoever asks holds the folder for itself alone
 * ({@link folderHeld}). What lies in the parts' folder is taken
 * away by its one name in that folder as it is held, so no link
 * put on the way to it leads the removal elsewhere.
 */
export function passesDropped(folder: Folder): boolean {
	const { session } = folder;
	let stood = aheadForgotten(keptIn(folder));
	const parts = partsHeld(folder);
	if (parts === undefined) return stood;
	try {
		const ours = (name: string) =>
			name === laidNameOf(session) || isAheadPartOf(session, name);
		for (const name of readdirSync(pathOf(parts)).filter(ours)) {
			removeNamedIn(pathOf(parts), name);
			stood = true;
		}
	} finally {
		letGo(parts);
	}
	return stood;
}

/**
 * Lays as {@link layPass} does, for whoever holds the folder for
 * itself alone ({@link folderHeld}) and does more inside that hold.
 */
export function laidAlone(laying: PassLaying): PassLaid {
	const { said } = laying;
	const stands = standsIn(laying);
	const whole = said.after === 0;
	const sum = sumOf(said.parts);
	const again = said.pass <= stands.pass && stands.cut === undefined;
	// Brought twice. One that holds the scratch whole and isn't the
	// one that stands is a numbering begun again, and is laid.
	if (again && !(whole && stands.parts !== sum)) {
		return { pass: stands.pass, whole: stands.whole, ...NOTHING_LAID };
	}
	const not = whyNotOver(said, stands);
	if (not !== undefined) return not;
	const parts = partsHeld(laying);
	if (parts === undefined) return { not: NO_PARTS_FOLDER };
	try {
		return laidFrom(parts, laying, stands, sum);
	} finally {
		letGo(parts);
	}
}

/** What a laying that laid nothing says it laid. */
const NOTHING_LAID = { files: 0, bytes: 0, stayed: [] };

/**
 * Lays `laying`'s pass over what `stands`, from the parts' folder
 * `parts` held open and into the passes' folder in it, and keeps
 * that it stands under the sum `sum` of its parts.
 */
function laidFrom(
	parts: HeldFolder,
	laying: PassLaying,
	stands: Stands,
	sum: string,
): PassLaid {
	const { scratch, session, said, now } = laying;
	for (const { file } of said.parts) {
		const part = lstatSync(nameIn(parts, file), { throwIfNoEntry: false });
		if (part === undefined) return { not: `its part ${file} isn't here` };
	}
	// The parts' own laying holds their folder itself, from its path.
	const from = partsFolderOf(scratch, laying.from);
	const into = nameIn(parts, laidNameOf(session));
	const whole = said.after === 0;
	keepStands(laying, {
		pass: whole ? 0 : stands.pass,
		whole: false,
		cut: said.pass,
	});
	if (whole) madeEmpty(parts, session);
	const kept = takenOut(into, said.gone);
	const synced = syncedBy(laying.synced);
	const laid = layParts({
		...{ parts: said.parts, from, scratch, into, now },
		synced: synced ?? false,
	});
	if (!laid.laid) {
		const why = laid.stayed.map((one) => `${one.path}: ${one.why}`).join("; ");
		return { not: `it wasn't laid to its end (${why})`, wholeNext: true };
	}
	// By its path, which a program started for it can go by.
	const lies = aheadFolderOf(scratch, laying.from, session);
	if (synced?.(lies) === false) return { not: NOT_FLUSHED, wholeNext: true };
	const stayed = [...kept, ...laid.stayed];
	const all =
		stayed.length === 0 && laid.more === undefined && (whole || stands.whole);
	keepStands(laying, { pass: said.pass, whole: all, parts: sum });
	const { files, bytes } = laid;
	return { pass: said.pass, whole: all, files, bytes, stayed };
}
