/**
 * The trees a session released on this machine that it had arrived
 * here with, noted so its next carry from here says them, and read
 * from the done file that says them.
 *
 * A session carried from one machine to another and back leaves a
 * copy of each tree on the machine it passed through, held there by
 * its record until that machine's node settles the carry a day on.
 * Back where its trees were cut, the session released some; carried
 * to the other machine again inside the day, it found the old copies
 * standing and still its own by record, and the next carry from
 * there brought every one back (T6DKAW, 18 Dec: sixteen released,
 * sixteen returned).
 *
 * Nothing said the session had given those trees back. A tree that
 * a done file doesn't name is no word of it: one its arrival refused
 * is absent too, and the copy left behind is then the only one. Nor
 * is a bare word that a tree was released enough: the tree released
 * here may be an older one that stood at the same place, while the
 * one the other machine sent was refused on arrival. So a release is
 * noted only of a tree this session's last arrival here took
 * (arrived-by.ts), with the carry that brought it and the name that
 * carry's done file gave the tree; and the session's done file from
 * here says, as `released`, each such name and carry whose folder it
 * doesn't hand on as it leaves. The machine that wrote that carry
 * acts on the word only for that very carry (given-back.ts), so a
 * word of an earlier round, said again, is acted on by nobody.
 *
 * The notes lie in the machine's own state beside its tree records,
 * where no fenced command writes. They stay until the session next
 * arrives here, which takes them away ({@link dropReleased}): a
 * carry that fails after its done file is written is made again,
 * and must say the same, and by its next arrival the done file that
 * said them has gone where the session went. What it costs is one
 * small file a session between a release and its next arrival, the
 * newest {@link MOST_RELEASED} of its trees.
 *
 * What it doesn't do: say a release to any machine but the one the
 * session goes to next, or of any carry but the one it last arrived
 * by; a copy a third machine keeps is its node's to settle.
 */

import { rmSync } from "node:fs";
import { join } from "node:path";
import { readPlain } from "../../core/work/plain-file.ts";
import { stateDir } from "../paths.ts";
import { isRecord } from "../record.ts";
import { writeWhole } from "../write-whole.ts";
import { carryOf } from "./arrival-holds.ts";
import { arrivedBy, arrivedDir } from "./arrived-by.ts";
import { type Handover, isPlace } from "./handover.ts";
import { folderAt, folderNamed } from "./held-once.ts";

/** A tree a done file says its session released: the tree as another machine's carry named it. */
export interface Released {
	/** The tree's path as the done file of `carry` names it. */
	readonly path: string;
	/** The carry that brought it where it was released ({@link carryOf}). */
	readonly carry: string;
}

/** One release, as this machine notes it. */
interface Noted extends Released {
	/** The folder released here, every link followed while it stood. */
	readonly at: string;
}

/** The most trees kept of one session's releases, and read from a done file. */
export const MOST_RELEASED = 64;

/** The most a note file is read to, in bytes: 64 releases are a few kilobytes. */
const NOTES_LIMIT = 256 * 1024;

/** A session's id as a file may be named for it. */
const NAMED = /^[A-Za-z0-9_][A-Za-z0-9._-]*$/;

/** Where the notes of releases and of arrivals lie. */
export interface NotedIn {
	readonly released: string;
	readonly arrived: string;
}

/** The folder the notes lie in, beside the work tool's tree records. */
export function releasedDir(): string {
	return join(stateDir("work"), "released");
}

const notedIn = (): NotedIn => ({
	released: releasedDir(),
	arrived: arrivedDir(),
});

/** `one` as a tree and the carry that brought it, or nothing where it says neither. */
function releasedOf(one: unknown): Released | undefined {
	if (!isRecord(one) || !isPlace(one.path)) return undefined;
	const carry = carryOf(one.carry);
	return carry === undefined ? undefined : { path: one.path, carry };
}

/**
 * The releases noted of `session` on this machine, the oldest first;
 * none where nothing is noted or the note can't be read.
 */
function notedBy(session: string, dir: string): Noted[] {
	if (!NAMED.test(session)) return [];
	try {
		const text = readPlain(join(dir, `${session}.json`), NOTES_LIMIT);
		const said: unknown = text === undefined ? [] : JSON.parse(text);
		if (!Array.isArray(said)) return [];
		return said
			.flatMap((one): Noted[] => {
				const released = releasedOf(one);
				const { at } = one as { at?: unknown };
				return released !== undefined && typeof at === "string"
					? [{ ...released, at }]
					: [];
			})
			.slice(-MOST_RELEASED);
	} catch {
		// Cut short or no JSON: nothing is noted that can be said.
		return [];
	}
}

/**
 * The trees noted as released by `session` on this machine, each as
 * the carry that brought it named it, the oldest first.
 */
export function releasedBy(
	session: string,
	dir: string = releasedDir(),
): Released[] {
	return notedBy(session, dir).map(({ path, carry }) => ({ path, carry }));
}

/**
 * Notes that `session` released the tree at `path` on this machine,
 * where its last arrival here took that tree: one it cut here, or
 * that stood here before, was sent by no carry another machine
 * could let a copy go for. Never throws: a note that can't be
 * written leaves the far copy as it was before notes were kept,
 * held and carried back.
 */
export function noteReleased(
	session: string,
	path: string,
	dirs: NotedIn = notedIn(),
): void {
	if (!NAMED.test(session)) return;
	try {
		const arrived = arrivedBy(session, dirs.arrived);
		const at = folderAt(path);
		const took = arrived?.took.find(
			(one) => one.at === at || folderAt(one.at) === at,
		);
		if (arrived === undefined || took === undefined) return;
		const noted = notedBy(session, dirs.released).filter(
			(one) => one.at !== at,
		);
		const now = { at, path: took.named, carry: arrived.carry };
		writeWhole(
			join(dirs.released, `${session}.json`),
			`${JSON.stringify([...noted, now].slice(-MOST_RELEASED))}\n`,
		);
	} catch {
		// Not noted, as the header says what that costs.
	}
}

/**
 * Takes away what is noted of `session`'s releases here, as its
 * arrival does: its last done file from here said them. Never throws.
 */
export function dropReleased(
	session: string,
	dir: string = releasedDir(),
): void {
	if (!NAMED.test(session)) return;
	try {
		rmSync(join(dir, `${session}.json`), { force: true });
	} catch {
		// It stays, and is said again: a word of a carry no done file
		// here is of by then, which nothing acts on.
	}
}

/**
 * What a done file of `session` says of the trees it released here:
 * each noted release whose folder is none of `handed`, the trees it
 * hands on from `home` or tried to, since a tree cut again at a
 * released place goes with it or stays here as its own word says;
 * nothing where there is none, so a done file of a
 * session that released nothing reads as it did.
 */
export function releasedSaid(
	session: string,
	handed: readonly { readonly path: string }[],
	home: string,
	dir: string = releasedDir(),
): { readonly released?: readonly Released[] } {
	const held = new Set(handed.map(({ path }) => folderNamed(path, home)));
	const released = notedBy(session, dir)
		.filter((one) => !held.has(one.at) && !held.has(folderAt(one.at)))
		.map(({ path, carry }) => ({ path, carry }));
	return released.length === 0 ? {} : { released };
}

/**
 * The trees `done` says its session released on the machine that
 * wrote it, each with the carry that brought it there; none where it
 * says none, or says them as an older harness did, by path alone.
 */
export function releasedIn(done: Handover): Released[] {
	const { released } = done;
	if (!Array.isArray(released)) return [];
	return released.flatMap((one) => releasedOf(one) ?? []).slice(-MOST_RELEASED);
}
