/**
 * A park's marker: what it says, where it is kept, and which boot it
 * was made in.
 *
 * A park lasts only as long as the boot it was made in (park.ts), so
 * every reader of a marker asks which boot that was. A marker names
 * it, as `boot`, by the token the machine mints as it boots
 * (`../boot-token.ts`), which no clock moves, and a marker that names
 * one is judged by it alone. Whether a Mac's sleep leaves its token as
 * it was nobody has read (`../machine/README.md`). Until 16 December 2026
 * the only sign was the marker's file's time set against the boot's,
 * and the boot's time is the wall clock less the time since boot: a
 * clock stepped forward by more than a park's age past the boot read a
 * live park as an earlier boot's, no message woke it from then on, and
 * the next session to start removed its marker though its holder ran
 * (`../machine/README.md`).
 *
 * A marker that names no token, as one made before that day or by a pi
 * still on an older harness, is judged by its file's time as it was.
 * The time rule stays past the last of those, for what never names a
 * boot: a marker made while the token can't be read, which on a
 * machine that offers none is every marker, and an awake note
 * ({@link writtenThisBoot}).
 *
 * Every process that shares the markers' folder must read one token,
 * as they must to share the queue (`../boot-token.ts`): a reader with
 * another would take every park for an earlier boot's.
 */

import {
	closeSync,
	constants,
	fstatSync,
	openSync,
	readFileSync,
	type Stats,
	statSync,
} from "node:fs";
import { join } from "node:path";
import { currentBootToken } from "../boot-token.ts";
import { isGone, isPassingFault } from "../files/errno.ts";
import { type Booted, machineBooted } from "../machine/booted.ts";
import { stateDir } from "../paths.ts";
import { isRecord } from "../record.ts";
import { writeWhole } from "../write-whole.ts";

/** The folder parking keeps its switch, markers and wake files in. */
export function parkFolder(): string {
	return stateDir("park-workflow");
}

/**
 * What became of a parking session's windows: those it closed, and why
 * any stayed open, so a sleeper's window still there says why.
 */
export interface WindowsLeft {
	/** The windows closed, by their terminal's id and their class. */
	readonly closed: readonly { readonly id: string; readonly appId: string }[];
	/** Why a window stayed open, when one did. */
	readonly open?: string;
}

/** What a session's marker says while it is parked. */
export interface Parked {
	readonly session: string;
	/** Its log, which `pi --session` starts it again from. */
	readonly sessionFile: string;
	/** Where it ran, which it starts in again. */
	readonly cwd: string;
	/** The mesh addresses it answers to, its signature first. */
	readonly addresses: readonly string[];
	/** A pause a sender must respect even if the presence goes missing. */
	readonly paused?: true;
	/** The quest it had loaded, when one. */
	readonly quest?: string;
	/** When it parked, as an ISO time. */
	readonly parkedAt: string;
	/** The idle limit it parked under, in milliseconds: 0 in a drain. */
	readonly afterMs?: number;
	/** The process that parked, gone once it has. */
	readonly pid: number;
	/** The file its holder wakes it on, written to by a sender. */
	readonly wake: string;
	/** What became of its windows, once it tried to close them. */
	readonly windows?: WindowsLeft;
	/** It parked between turns of a run, woken as it parked, to go on in the next start. */
	readonly goesOn?: boolean;
	/**
	 * The boot it was made in, by the machine's token for it
	 * ({@link markParked}). None in a marker made before markers named
	 * one, or while the token couldn't be read: its file's time judges it.
	 */
	readonly boot?: string;
}

/** Whether a value reads as a marker. */
function isParkedMarker(value: unknown): value is Parked {
	if (typeof value !== "object" || value === null) return false;
	const { session, wake } = value as Record<string, unknown>;
	return typeof session === "string" && typeof wake === "string";
}

/** Where a session's marker is kept while it is parked. */
export function parkedPath(
	session: string,
	folder: string = parkFolder(),
): string {
	return join(folder, "parked", `${session}.json`);
}

/**
 * Write a marker as it is given. Whoever parks a session says so with
 * {@link markParked}, which names the boot; this names none of its own.
 */
export function writeParked(
	parked: Parked,
	folder: string = parkFolder(),
): void {
	writeWhole(parkedPath(parked.session, folder), `${JSON.stringify(parked)}\n`);
}

/** This boot's token, or nothing while none reads. */
export type BootToken = () => string | undefined;

/**
 * Say this session is parked, in a marker naming the boot it parks in
 * by `token`, the machine's own unless given. A marker that names a
 * boot already keeps it. While the token can't be read the marker
 * names none, and is judged by its file's time.
 */
export function markParked(
	parked: Parked,
	folder: string = parkFolder(),
	token: BootToken = currentBootToken,
): void {
	const boot = parked.boot ?? token();
	writeParked(boot === undefined ? parked : { ...parked, boot }, folder);
}

/** What tells this boot from another: its token, and when it began. */
export interface ThisBoot {
	/** The token this boot goes by, which judges a marker that names one. */
	readonly token: BootToken;
	/** When this boot began, which judges only a marker that names none. */
	readonly booted: Booted;
}

/**
 * What a marker's boot is judged by: this boot's token and when it
 * began, or when it began alone, with the machine's own token beside it.
 */
export type JudgedBy = Booted | ThisBoot;

/**
 * The boot a marker was made in: this one, another, or untold where
 * what would judge it can't be read now, this boot's token for a marker
 * that names one and its time for one that names none. The park's own
 * readers let an untold marker stand, since nothing can be judged by
 * it; whoever would act on a park that is none takes only `this`.
 */
export type MadeIn = "this" | "another" | "untold";

/** The boot `named` in a marker written at `writtenMs` was, judged `by`. */
function judged(
	named: string | undefined,
	writtenMs: number,
	by: JudgedBy,
): MadeIn {
	const { token, booted } =
		typeof by === "function" ? { token: currentBootToken, booted: by } : by;
	if (named !== undefined) {
		const now = token();
		if (now === undefined) return "untold";
		return named === now ? "this" : "another";
	}
	const began = booted();
	if (began === undefined) return "untold";
	return writtenMs >= began ? "this" : "another";
}

/** The boot a marker's own words name, or none where they name no token. */
function bootNamedBy(said: unknown): string | undefined {
	const boot = isRecord(said) ? said.boot : undefined;
	return typeof boot === "string" && boot.length > 0 ? boot : undefined;
}

/**
 * The most of a marker's file that is read. A marker is a few hundred
 * bytes, so a file longer than this is none.
 */
export const MARKER_BYTES = 65_536;

/**
 * How a marker's file is opened: waiting on nothing and following no
 * link, so a pipe or a link put at a marker's name holds no reader. A
 * start asks of every name in the folder, and a host of each parked
 * peer of each message heard.
 */
const OPENED = constants.O_RDONLY | constants.O_NONBLOCK | constants.O_NOFOLLOW;

/**
 * What the file at `path` says and what one look at it says, through
 * one descriptor, so both are one writing's. It throws where nothing
 * is there, or what is there is no plain file of a marker's length.
 */
function saidAt(path: string): { readonly text: string; readonly at: Stats } {
	const file = openSync(path, OPENED);
	try {
		const at = fstatSync(file);
		if (!at.isFile() || at.size > MARKER_BYTES)
			throw new Error(`${path} is no marker's file`);
		return { text: readFileSync(file, "utf8"), at };
	} finally {
		closeSync(file);
	}
}

/**
 * The boot the marker in `path` names, or none where it reads as
 * naming none. It throws where a fault of the moment kept it from
 * being read, as in a process out of file handles: that says nothing
 * of the marker, so whoever remembers answers keeps none of it. The
 * file is read through `said`, this module's own unless given.
 */
export function bootNamedIn(
	path: string,
	said: (path: string) => { readonly text: string } = saidAt,
): string | undefined {
	let text: string;
	try {
		text = said(path).text;
	} catch (error) {
		if (isPassingFault(error)) throw error;
		// Gone, a link, a pipe or no file of a marker's length: it names no
		// boot, and its time judges it, as it judged every marker before
		// one named a boot.
		return undefined;
	}
	try {
		return bootNamedBy(JSON.parse(text));
	} catch {
		// What reads as no marker names no boot.
		return undefined;
	}
}

/** What tells one writing of a marker's file from the next. */
interface Written {
	readonly ino: number;
	readonly mtimeMs: number;
	readonly ctimeMs: number;
	readonly size: number;
}

/**
 * How many markers' tokens a process remembers. A machine parks its
 * sessions by the hundred, and a host asks of each for every message
 * heard; past this many every one is forgotten and read again.
 */
export const MARKERS_REMEMBERED = 4096;

/** The boot the marker in a path names, as of what its file's look says. */
export type NamedBoot = (path: string, at: Written) => string | undefined;

/**
 * A reader of the boot each marker names, through `read`, which keeps
 * each answer until the marker's file is written anew, and keeps
 * nothing of a read that throws, which the next ask makes again: a
 * marker remembered as naming no boot would be judged by time for the
 * process's life. So asking
 * whether a session is parked costs the one look at its file that it
 * cost before markers named a boot: a host asks for each parked peer
 * of each message heard, and on 26 November 2026 one look each was
 * 1.4 s of one start's catch-up (`lib/mesh/parked.ts`). A marker is
 * written whole, under a new name moved into place, so its file's
 * number, times and size tell one writing from the next. It keeps
 * {@link MARKERS_REMEMBERED} at most.
 */
export function namedBootReader(
	read: (path: string) => string | undefined = bootNamedIn,
): NamedBoot {
	const kept = new Map<string, Written & { readonly boot?: string }>();
	return (path, at) => {
		const known = kept.get(path);
		if (
			known !== undefined &&
			known.ino === at.ino &&
			known.mtimeMs === at.mtimeMs &&
			known.ctimeMs === at.ctimeMs &&
			known.size === at.size
		) {
			return known.boot;
		}
		const boot = read(path);
		if (kept.size >= MARKERS_REMEMBERED) kept.clear();
		kept.set(path, {
			ino: at.ino,
			mtimeMs: at.mtimeMs,
			ctimeMs: at.ctimeMs,
			size: at.size,
			...(boot === undefined ? {} : { boot }),
		});
		return boot;
	};
}

/** The boot each marker names, remembered for this process's life. */
const namedBoot = namedBootReader();

/** The boot a marker was made in, and the token it names for it, if any. */
interface Judged {
	readonly made: MadeIn;
	readonly boot?: string;
}

/** The marker at `path` judged `by` this boot, as {@link madeIn} says. */
function judgedAt(
	path: string,
	by: JudgedBy,
	names: NamedBoot,
): Judged | undefined {
	let at: Written;
	try {
		at = statSync(path);
	} catch (error) {
		if (isGone(error)) return undefined;
		throw error;
	}
	let boot: string | undefined;
	try {
		boot = names(path, at);
	} catch {
		// What it names couldn't be read this once: nothing judges it now,
		// by token or by time, and the next ask reads it again.
		return { made: "untold" };
	}
	const made = judged(boot, at.mtimeMs, by);
	return boot === undefined ? { made } : { made, boot };
}

/**
 * The boot the marker at `path` was made in, judged `by` this boot,
 * or nothing where no marker is there. Untold too where a fault of
 * the moment kept what it names from being read. It throws where the
 * marker can't be looked at, which is not the marker being gone.
 */
export function madeIn(
	path: string,
	by: JudgedBy = machineBooted,
	names: NamedBoot = namedBoot,
): MadeIn | undefined {
	return judgedAt(path, by, names)?.made;
}

/**
 * What the marker at `path` outlived, where it doesn't stand as this
 * boot's ({@link standsThisBoot}): the other boot's token it names, or
 * no token where it names none, isn't there or can't be looked at.
 * Nothing where it stands.
 */
export function outlived(
	path: string,
	by: JudgedBy = machineBooted,
	names: NamedBoot = namedBoot,
): { readonly boot?: string } | undefined {
	try {
		const judged = judgedAt(path, by, names);
		if (judged === undefined) return {};
		if (judged.made !== "another") return undefined;
		return judged.boot === undefined ? {} : { boot: judged.boot };
	} catch {
		// One that can't be looked at is no park, as before.
		return {};
	}
}

/**
 * Whether the marker at `path` stands as this boot's: made in it, or
 * in a boot untold, since nothing can be judged by it there. False for
 * a marker that isn't there or can't be looked at.
 */
export function standsThisBoot(
	path: string,
	by: JudgedBy = machineBooted,
	names: NamedBoot = namedBoot,
): boolean {
	return outlived(path, by, names) === undefined;
}

/**
 * Whether the file at `path` was written in this boot by its time
 * alone, whatever it says: an awake note names no boot, and is no
 * marker to be read for one. It stands too where the machine won't say
 * when it booted.
 */
export function writtenThisBoot(
	path: string,
	booted: Booted = machineBooted,
): boolean {
	return standsThisBoot(path, booted, () => undefined);
}

/**
 * The marker a file holds, whenever written, or none: none too where a
 * fault of the moment kept it from being read, which its one reader, of
 * a marker set aside (park.ts), takes as one to put back.
 */
export function markerIn(path: string): Parked | undefined {
	try {
		const value: unknown = JSON.parse(saidAt(path).text);
		return isParkedMarker(value) ? value : undefined;
	} catch {
		// None there, or what reads as no marker, is no marker.
		return undefined;
	}
}

/** What one look at a marker's file says: its words and when it was written. */
export type MarkerSaid = (path: string) => {
	readonly text: string;
	readonly at: { readonly mtimeMs: number };
};

/**
 * The marker at `path` and the boot it was made in, judged `by` this
 * boot, from one look at its file, so what it says and the time it is
 * judged by are one writing's. Nothing where no marker reads there. It
 * throws where a fault of the moment kept the file from being read, as
 * {@link bootNamedIn} does: that says nothing of the marker, and read
 * as a session not parked it had a host write a new marker over one
 * that stood, and a sweep take the folder a park's wake starts in. The
 * file is read through `said`, this module's own unless given.
 */
export function markerRead(
	path: string,
	by: JudgedBy = machineBooted,
	said: MarkerSaid = saidAt,
): { readonly marker: Parked; readonly made: MadeIn } | undefined {
	let read: ReturnType<MarkerSaid>;
	try {
		read = said(path);
	} catch (error) {
		if (isPassingFault(error)) throw error;
		// None there, a link, a pipe or no file of a marker's length is a
		// session not parked.
		return undefined;
	}
	try {
		const marker: unknown = JSON.parse(read.text);
		if (!isParkedMarker(marker)) return undefined;
		return { marker, made: judged(bootNamedBy(marker), read.at.mtimeMs, by) };
	} catch {
		// What reads as no marker is a session not parked.
		return undefined;
	}
}

/**
 * The marker at `path` that stands as this boot's ({@link standsThisBoot}),
 * or nothing where none does. It throws where a fault of the moment
 * kept it from being read ({@link markerRead}): for whoever would act
 * on a park that is none.
 */
export function markerStandingAt(
	path: string,
	by: JudgedBy = machineBooted,
	said: MarkerSaid = saidAt,
): Parked | undefined {
	const read = markerRead(path, by, said);
	return read === undefined || read.made === "another"
		? undefined
		: read.marker;
}

/**
 * The marker at `path` that stands as this boot's, or nothing where
 * none reads: nothing too where a fault of the moment kept it from
 * being read, for the readers that only miss by it and ask again
 * (`../machine/README.md` names what each misses).
 */
export function markerAt(
	path: string,
	by: JudgedBy = machineBooted,
): Parked | undefined {
	try {
		return markerStandingAt(path, by);
	} catch {
		// Unread for the moment, which these readers take as no park.
		return undefined;
	}
}
