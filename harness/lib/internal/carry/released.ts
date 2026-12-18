/**
 * The trees a session released on this machine, noted so its next
 * carry from here says them, and read from the done file that says
 * them.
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
 * is absent too, and the copy left behind is then the only one. So
 * the work tool notes each tree it releases for a session, in the
 * machine's own state beside its tree records, where no fenced
 * command writes; and the session's done file from here says, as
 * `released`, each noted tree it doesn't hold as it leaves. The
 * machine it lands on reads that as it next carries the session on
 * (given-back.ts).
 *
 * A note stays once said: a carry that fails after its done file is
 * written is made again, and must say the same. What it costs is one
 * small file a session that ever released a tree, the newest
 * {@link MOST_RELEASED} of its trees, and a word said again at each
 * later leaving, which the machine that hears it weighs against what
 * stands there.
 */

import { homedir } from "node:os";
import { join } from "node:path";
import { readPlain } from "../../core/work/plain-file.ts";
import { stateDir } from "../paths.ts";
import { writeWhole } from "../write-whole.ts";
import { type Handover, isPlace, withinHome } from "./handover.ts";

/** The most trees kept of one session's releases, and read from a done file. */
export const MOST_RELEASED = 64;

/** The most a note file is read to, in bytes: 64 paths are a few kilobytes. */
const NOTES_LIMIT = 256 * 1024;

/** A session's id as a file may be named for it. */
const NAMED = /^[A-Za-z0-9_][A-Za-z0-9._-]*$/;

/** The folder the notes lie in, beside the work tool's tree records. */
export function releasedDir(): string {
	return join(stateDir("work"), "released");
}

/** The places among `said`, each once, the last {@link MOST_RELEASED} of them. */
function places(said: unknown): string[] {
	if (!Array.isArray(said)) return [];
	return [...new Set(said.filter(isPlace))].slice(-MOST_RELEASED);
}

/**
 * The trees noted as released by `session` on this machine, each
 * within home, the oldest first; none where nothing is noted or the
 * note can't be read.
 */
export function releasedBy(
	session: string,
	dir: string = releasedDir(),
): string[] {
	if (!NAMED.test(session)) return [];
	try {
		const text = readPlain(join(dir, `${session}.json`), NOTES_LIMIT);
		return text === undefined ? [] : places(JSON.parse(text));
	} catch {
		// Cut short or no JSON: nothing is noted that can be said.
		return [];
	}
}

/**
 * Notes that `session` released the tree at `path` on this machine.
 * Never throws: a note that can't be written leaves the far copy as
 * it was before notes were kept, held and carried back.
 */
export function noteReleased(
	session: string,
	path: string,
	home: string = homedir(),
	dir: string = releasedDir(),
): void {
	if (!NAMED.test(session)) return;
	const place = withinHome(path, home);
	if (!isPlace(place)) return;
	try {
		const noted = releasedBy(session, dir).filter((one) => one !== place);
		writeWhole(
			join(dir, `${session}.json`),
			`${JSON.stringify(places([...noted, place]))}\n`,
		);
	} catch {
		// Not noted, as the header says what that costs.
	}
}

/**
 * What a done file of `session` says of the trees it released here:
 * each noted tree that is none of `handed`, which it holds as it
 * leaves; nothing where there is none, so a done file of a session
 * that released nothing reads as it did.
 */
export function releasedSaid(
	session: string,
	handed: readonly { readonly path: string }[],
	dir: string = releasedDir(),
): { readonly released?: readonly string[] } {
	const held = new Set(handed.map(({ path }) => path));
	const released = releasedBy(session, dir).filter((one) => !held.has(one));
	return released.length === 0 ? {} : { released };
}

/**
 * The trees `done` says its session released on the machine that
 * wrote it, each within home; none where it says none or what it
 * says is no list of places.
 */
export function releasedIn(done: Handover): string[] {
	return places(done.released);
}
