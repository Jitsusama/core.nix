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
 * names gone are taken out of the folder, each through no link. A
 * pass that holds the scratch whole has the folder emptied first.
 * Its files are flushed to the disk once, after them all, which at
 * five gibibytes took 5.5 seconds where a flush a file took 14, and
 * 19.5 against 309 at two hundred thousand files (18 December
 * 2026): a pass cut short is never built on, so nothing is lost
 * with it.
 *
 * Which pass stands is kept in this machine's state: the scratch is
 * a fenced command's to write, and a run in the agent fence can't
 * write that state. It is written down that a pass is being laid before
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

import { spawnSync } from "node:child_process";
import {
	closeSync,
	existsSync,
	lstatSync,
	mkdirSync,
	openSync,
	readdirSync,
	readFileSync,
	rmdirSync,
	unlinkSync,
} from "node:fs";
import { basename, dirname, join } from "node:path";
import { errnoOf } from "../files/errno.ts";
import { removeTree } from "../files/remove-tree.ts";
import { isRecord } from "../record.ts";
import { writeWhole } from "../write-whole.ts";
import { messageOf } from "./message.ts";
import {
	type AheadSaid,
	aheadFolderOf,
	isAheadPartOf,
} from "./scratch-ahead.ts";
import { HELD_BY_ANOTHER, heldAlone } from "./scratch-ahead-held.ts";
import { BULK, type Stayed } from "./scratch-goes.ts";
import { HELD_PATHS, HOLD_FOLDER } from "./scratch-laid.ts";
import { partsFolderOf } from "./scratch-parts.ts";
import { layParts } from "./scratch-parts-laid.ts";
import { recordOf } from "./scratch-parts-record.ts";

/** The name, in this machine's state, the pass that stands is kept under. */
const KEPT = "carry-ahead-laid";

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

/** The file the pass that stands in `folder`'s folder is kept in. */
function keptIn({ scratch, from, session }: Folder): string {
	return recordOf(scratch, from, session, KEPT);
}

/** Which pass stands in `folder`'s folder; none where none is kept. */
export function standsIn(folder: Folder): Stands {
	const none = { pass: 0, whole: false };
	let read: unknown;
	try {
		read = JSON.parse(readFileSync(keptIn(folder), "utf8"));
	} catch {
		// None was written, or one that is no record: none stands.
		return none;
	}
	if (!isRecord(read)) return none;
	const { pass, whole, cut } = read;
	if (typeof pass !== "number" || !Number.isSafeInteger(pass) || pass < 0) {
		return none;
	}
	if (typeof whole !== "boolean") return none;
	return { pass, whole, ...(typeof cut === "number" ? { cut } : {}) };
}

/** Keeps `stands` as what stands in `folder`'s folder, flushed. */
export function keepStands(folder: Folder, stands: Stands): void {
	const file = keptIn(folder);
	mkdirSync(dirname(file), { recursive: true });
	writeWhole(file, `${JSON.stringify(stands)}\n`, { durable: true });
}

/**
 * Holds `folder`'s folder for this process alone, to lay into it
 * or place it: what lets it go, or nothing where another holds it.
 */
export function folderHeld(folder: Folder): (() => void) | undefined {
	return heldAlone(keptIn(folder));
}

/**
 * Why `folder`'s folder can't be laid into, or nothing: `bulk` and
 * the machine's folder in it must be folders, and no link.
 */
function whyNoFolder({ scratch, from }: Folder): string | undefined {
	for (const at of [join(scratch, BULK), partsFolderOf(scratch, from)]) {
		if (lstatSync(at, { throwIfNoEntry: false })?.isDirectory() !== true) {
			return "the folder its parts lie in here is no folder of the scratch's own";
		}
	}
	return undefined;
}

/** Empties `folder`'s folder, whatever stands at its name, and makes it. */
function madeEmpty(folder: Folder): void {
	const at = aheadFolderOf(folder.scratch, folder.from, folder.session);
	removeTree(at);
	mkdirSync(at);
}

/**
 * Takes each of `gone`, paths of the folder at `folder`, out of it:
 * a file, or a folder that holds nothing, deepest first, each
 * through folders held open so no link leads elsewhere. Answers
 * each that stands and couldn't be taken out, with why.
 */
export function takenOut(folder: string, gone: readonly string[]): Stayed[] {
	const byHeld = existsSync(HELD_PATHS);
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
			above === undefined || !byHeld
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
	const letGo = () => {
		for (const fd of held.values()) closeSync(fd);
		held.clear();
	};
	try {
		for (const path of [...gone].sort().reverse()) {
			if (held.size >= HELD_MOST) letGo();
			const above = heldAt(aboveOf(path));
			if (above === undefined) continue;
			const at = byHeld
				? join(HELD_PATHS, String(above), basename(path))
				: join(folder, path);
			const why = whyStands(at);
			if (why !== undefined) kept.push({ path, why });
		}
	} finally {
		letGo();
	}
	return kept;
}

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
		return `it is gone from the scratch and couldn't be taken out here (${why})`;
	}
}

/**
 * Flushes to the disk what was written under `folder`: its
 * filesystem alone where this system's `sync` can, and every one
 * where it can't.
 */
export function flushed(folder: string): void {
	const one = spawnSync("sync", ["-f", folder], { stdio: "ignore" });
	if (one.status === 0) return;
	const all = spawnSync("sync", [], { stdio: "ignore" });
	if (all.status !== 0) {
		throw new Error("what was laid couldn't be flushed to the disk");
	}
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
 * ({@link folderHeld}).
 */
export function passesDropped(folder: Folder): boolean {
	const { scratch, from, session } = folder;
	const spent = [keptIn(folder)];
	if (whyNoFolder(folder) === undefined) {
		const parts = partsFolderOf(scratch, from);
		const ours = (name: string) => isAheadPartOf(session, name);
		const left = readdirSync(parts).filter(ours);
		spent.push(...left.map((name) => join(parts, name)));
		spent.push(aheadFolderOf(scratch, from, session));
	}
	const stood = spent.filter(
		(at) => lstatSync(at, { throwIfNoEntry: false }) !== undefined,
	);
	for (const at of stood) removeTree(at);
	return stood.length > 0;
}

/**
 * Lays as {@link layPass} does, for whoever holds the folder for
 * itself alone ({@link folderHeld}) and does more inside that hold.
 */
export function laidAlone(laying: PassLaying): PassLaid {
	const { scratch, from, session, said, now } = laying;
	const stands = standsIn(laying);
	if (said.pass <= stands.pass && stands.cut === undefined) {
		const { pass, whole } = stands;
		return { pass, whole, files: 0, bytes: 0, stayed: [] };
	}
	const not = whyNotOver(said, stands) ?? whyNoFolder(laying);
	if (typeof not === "string") return { not };
	if (not !== undefined) return not;
	const parts = partsFolderOf(scratch, from);
	for (const { file } of said.parts) {
		if (lstatSync(join(parts, file), { throwIfNoEntry: false }) === undefined) {
			return { not: `its part ${file} isn't here` };
		}
	}
	const into = aheadFolderOf(scratch, from, session);
	const whole = said.after === 0;
	keepStands(laying, {
		pass: whole ? 0 : stands.pass,
		whole: false,
		cut: said.pass,
	});
	if (whole) madeEmpty(laying);
	const kept = takenOut(into, said.gone);
	const laid = layParts({ parts: said.parts, from: parts, scratch, into, now });
	if (!laid.laid) {
		const why = laid.stayed.map((one) => `${one.path}: ${one.why}`).join("; ");
		return { not: `it wasn't laid to its end (${why})`, wholeNext: true };
	}
	flushed(into);
	const stayed = [...kept, ...laid.stayed];
	const all =
		stayed.length === 0 && laid.more === undefined && (whole || stands.whole);
	keepStands(laying, { pass: said.pass, whole: all });
	const { files, bytes } = laid;
	return { pass: said.pass, whole: all, files, bytes, stayed };
}
