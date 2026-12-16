/**
 * A park's marker: what it says, where it is kept, and which boot it
 * was made in.
 *
 * A park lasts only as long as the boot it was made in (park.ts), so
 * every reader of a marker asks which boot that was. A marker names
 * it, as `boot`, by the token the machine mints as it boots
 * (`../boot-token.ts`), which no clock and no sleep moves, and a
 * marker that names one is judged by it alone. Until 16 December 2026
 * the only sign was the marker's file's time set against the boot's,
 * and the boot's time is the wall clock less the time since boot: a
 * clock stepped forward by more than a park's age past the boot read a
 * live park as an earlier boot's, no message woke it from then on, and
 * the next session to start removed its marker though its holder ran
 * (`../machine/README.md`).
 *
 * A marker that names no token, as one made before that day or by a pi
 * still on an older harness, is judged by its file's time as it was.
 * Once every pi running names its boot, a week or so after this is on
 * every machine, no such marker is left and the time rule can go.
 *
 * Every process that shares the markers' folder must read one token,
 * as they must to share the queue (`../boot-token.ts`): a reader with
 * another would take every park for an earlier boot's.
 */

import {
	closeSync,
	fstatSync,
	openSync,
	readFileSync,
	statSync,
} from "node:fs";
import { join } from "node:path";
import { currentBootToken } from "../boot-token.ts";
import { isGone } from "../files/errno.ts";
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

/** The boot the marker in `path` names, or none where it reads as naming none. */
function bootNamedIn(path: string): string | undefined {
	try {
		return bootNamedBy(JSON.parse(readFileSync(path, "utf8")));
	} catch {
		// Gone, half written or no file: it names no boot, and its time
		// judges it, as it judged every marker before one named a boot.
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
 * each answer until the marker's file is written anew, so asking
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

/**
 * The boot the marker at `path` was made in, judged `by` this boot,
 * or nothing where no marker is there. It throws where the marker
 * can't be looked at, which is not the marker being gone.
 */
export function madeIn(
	path: string,
	by: JudgedBy = machineBooted,
	names: NamedBoot = namedBoot,
): MadeIn | undefined {
	let at: Written;
	try {
		at = statSync(path);
	} catch (error) {
		if (isGone(error)) return undefined;
		throw error;
	}
	return judged(names(path, at), at.mtimeMs, by);
}

/**
 * Whether the marker at `path` stands as this boot's: made in it, or
 * in a boot untold, since nothing can be judged by it there. False for
 * a marker that isn't there or can't be looked at.
 */
export function standsThisBoot(
	path: string,
	by: JudgedBy = machineBooted,
): boolean {
	try {
		return (madeIn(path, by) ?? "another") !== "another";
	} catch {
		// One that can't be looked at is no park, as before.
		return false;
	}
}

/** The marker a file holds, whenever written, or none. */
export function markerIn(path: string): Parked | undefined {
	try {
		const value: unknown = JSON.parse(readFileSync(path, "utf8"));
		return isParkedMarker(value) ? value : undefined;
	} catch {
		// None there, or one half written, is no marker.
		return undefined;
	}
}

/**
 * The marker at `path` and the boot it was made in, judged `by` this
 * boot, from one look at its file, so what it says and the time it is
 * judged by are one writing's. Nothing where no marker reads there.
 */
export function markerRead(
	path: string,
	by: JudgedBy = machineBooted,
): { readonly marker: Parked; readonly made: MadeIn } | undefined {
	let file: number;
	try {
		file = openSync(path, "r");
	} catch {
		// No marker is a session not parked.
		return undefined;
	}
	try {
		const marker: unknown = JSON.parse(readFileSync(file, "utf8"));
		if (!isParkedMarker(marker)) return undefined;
		const made = judged(bootNamedBy(marker), fstatSync(file).mtimeMs, by);
		return { marker, made };
	} catch {
		// One half written, or no file, is a session not parked.
		return undefined;
	} finally {
		closeSync(file);
	}
}

/**
 * The marker at `path` that stands as this boot's ({@link standsThisBoot}),
 * or nothing where none reads.
 */
export function markerAt(
	path: string,
	by: JudgedBy = machineBooted,
): Parked | undefined {
	const read = markerRead(path, by);
	return read === undefined || read.made === "another"
		? undefined
		: read.marker;
}
