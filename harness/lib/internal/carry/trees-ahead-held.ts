/**
 * One ask at a time cuts a session's trees ahead on a machine
 * (trees-ahead-cut.ts), and what an ask that was killed left staged
 * is found by any later one.
 *
 * A session's trees are staged in one folder, named for the session
 * alone, and what stands cut for it is written down whole by each
 * ask. Two asks for one session at once would take each other's
 * staged trees out and the last to write would drop what the other
 * cut, and on a cloud machine two at once is a case to expect: the
 * launcher starts one at every pass, at any fenced session's word.
 * So an ask holds its session first, by a file made only where none
 * stands, and a second waits for it within its own time, then cuts
 * what the first left to cut. One that outwaits it says each tree
 * left to its arrival.
 *
 * A hold whose process is gone, or that stood longer than any ask
 * lives, is one an ask that was killed left, and is taken over. Two
 * asks that take one over in the same instant may both hold, which
 * needs three at once and a kill before them; what follows is then
 * what stood before there was a hold, and each cut still looks at
 * what it moved into place (trees-ahead-cut.ts).
 *
 * A machine lets few asks cut at once, whoever's sessions they
 * name. Its launcher runs an ask outside every session's own limits,
 * at any fenced session's word and under any name it gives, so asks
 * for many names at once would each bring their gits beside the
 * rest. An ask that holds its session so takes a turn too, one of
 * {@link ASKS_AT_ONCE} held as a session is, and where none comes
 * free within its time it cuts nothing.
 *
 * An ask that was killed also leaves its staged trees, whole and
 * with their files, for a session that may never ask again. So each
 * ask looks for the staging folders of other sessions that no ask
 * holds and that nothing has written for as long, and hands them to
 * be emptied, a few an ask.
 */

import {
	closeSync,
	linkSync,
	mkdirSync,
	openSync,
	readdirSync,
	renameSync,
	rmdirSync,
	statSync,
	unlinkSync,
	writeSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { setTimeout as later } from "node:timers/promises";
import { readPlain } from "../../core/work/plain-file.ts";
import { errnoOf } from "../files/errno.ts";
import { isRecord } from "../record.ts";

/** The folder, where the work tool cuts trees, a tree is cut ahead in before it is moved into place. */
export const STAGE = ".cut-ahead";

/**
 * The folder under {@link STAGE} the holds lie in, a file each named
 * for its session. No session's id opens with a dot, so it is no
 * session's staging folder.
 */
const HOLDS = ".asking";

/** How long a hold stands before it is read as one an ask that was killed left, in milliseconds. */
export const HOLD_LEFT_MS = 180_000;

/** How long an ask waits for another of its session to end, in milliseconds. */
const HOLD_WAITED_MS = 60_000;

/** How often it looks meanwhile. */
const HOLD_LOOK_MS = 100;

/** The most of a hold that is read: it says a process and a time. */
const HOLD_BYTES = 256;

/** How many staging folders an ask that was killed left are handed to one ask. */
const LEFT_STAGED_MOST = 4;

/**
 * How many asks cut at once on a machine: two sessions landing
 * while two more are named ahead, each with as many gits at once as
 * half its cores.
 */
const ASKS_AT_ONCE = 4;

/** The file that holds `session` on the machine whose trees are cut in `trees`. */
const holdOf = (trees: string, session: string) =>
	join(trees, STAGE, HOLDS, session);

/** The file that holds the turn `at` there, named as no session is. */
const turnOf = (trees: string, at: number) =>
	join(trees, STAGE, HOLDS, `.turn-${at}`);

/** Whether a process `pid` runs here, as far as this account can tell. */
function runs(pid: number): boolean {
	try {
		process.kill(pid, 0);
		return true;
	} catch (error) {
		// Another account's process is one that runs.
		return errnoOf(error) === "EPERM";
	}
}

/**
 * Whether the hold at `file` is one an ask that was killed left:
 * its process is gone, or it has stood longer than an ask lives.
 * One that says neither is read by when it was written.
 */
function left(file: string, now: number): boolean {
	let said: unknown;
	try {
		said = JSON.parse(readPlain(file, HOLD_BYTES) ?? "");
	} catch {
		// Written this instant, or by no ask: its age says.
	}
	if (isRecord(said)) {
		const { pid, at } = said;
		if (typeof pid === "number" && typeof at === "number") {
			return now - at > HOLD_LEFT_MS || !runs(pid);
		}
	}
	try {
		return now - statSync(file).mtimeMs > HOLD_LEFT_MS;
	} catch {
		// Gone since it was found, so nobody holds.
		return false;
	}
}

/**
 * Takes the hold at `file` over where an ask that was killed left
 * it. It is moved aside before it is read again, so of two that
 * found it left only one takes it, and one moved from under an ask
 * that had just made it is put back.
 */
function takenOver(file: string, now: number): void {
	if (!left(file, now)) return;
	const aside = `${file}..${process.pid}`;
	try {
		renameSync(file, aside);
		if (!left(aside, now)) linkSync(aside, file);
	} catch {
		// Another took it first, or made its own where this one was.
	}
	try {
		unlinkSync(aside);
	} catch {
		// Never moved.
	}
}

/**
 * Lets the hold at `file` go, and takes away the folders every
 * session's holds and staged trees lie in once they are empty, so
 * nothing that lists the trees finds a folder that is no tree.
 */
function letGo(trees: string, file: string): void {
	try {
		unlinkSync(file);
	} catch {
		// Taken over as one left, which nothing here can hold against.
	}
	for (const folder of [join(trees, STAGE, HOLDS), join(trees, STAGE)]) {
		try {
			rmdirSync(folder);
		} catch {
			// Another session's ask still holds or stages there.
			return;
		}
	}
}

/** Makes this ask's hold at `file`, only where none stands; whether it did. */
function made(file: string): boolean {
	// Made again each time: an ask that ended takes the folder away.
	mkdirSync(dirname(file), { recursive: true });
	try {
		const fd = openSync(file, "wx", 0o600);
		try {
			writeSync(fd, JSON.stringify({ pid: process.pid, at: Date.now() }));
		} finally {
			closeSync(fd);
		}
		return true;
	} catch (error) {
		const code = errnoOf(error);
		if (code !== "EEXIST" && code !== "ENOENT") throw error;
		return false;
	}
}

/**
 * Holds the first of `files` that no ask holds, looking until
 * `until` and taking over each an ask that was killed left. Answers
 * what lets it go, or nothing where asks still held them all then.
 */
async function heldBy(
	trees: string,
	files: readonly string[],
	until: number,
): Promise<(() => void) | undefined> {
	for (;;) {
		for (const file of files) {
			if (made(file)) return () => letGo(trees, file);
			takenOver(file, Date.now());
		}
		if (Date.now() >= until) return undefined;
		await later(HOLD_LOOK_MS);
	}
}

/**
 * Holds `session` for one ask on the machine whose trees are cut in
 * `trees`, waiting `waits` milliseconds at most for another ask of
 * it to end. Answers what lets it go, or nothing where another
 * still held it then.
 */
export function askHeld(
	trees: string,
	session: string,
	waits = HOLD_WAITED_MS,
): Promise<(() => void) | undefined> {
	return heldBy(trees, [holdOf(trees, session)], Date.now() + waits);
}

/**
 * Holds one of the machine's turns to cut for an ask that began
 * waiting at `since`, `waits` milliseconds at most from then, so
 * what it waited for its session counts. Answers what lets the turn
 * go, or nothing where {@link ASKS_AT_ONCE} asks still cut then.
 */
export function turnHeld(
	trees: string,
	since: number,
	waits = HOLD_WAITED_MS,
): Promise<(() => void) | undefined> {
	const turns = Array.from({ length: ASKS_AT_ONCE }, (_, at) =>
		turnOf(trees, at),
	);
	return heldBy(trees, turns, since + waits);
}

/**
 * The sessions, other than `but`, whose trees an ask that was killed
 * left staged under `trees`: each has a staging folder nothing has
 * written for {@link HOLD_LEFT_MS} and no hold an ask still has.
 * The first {@link LEFT_STAGED_MOST}, so one ask pays for few.
 */
export function leftStaged(
	trees: string,
	but: string,
	now: number,
): readonly string[] {
	let names: string[] = [];
	try {
		names = readdirSync(join(trees, STAGE)).sort();
	} catch {
		// Never made, which is how most asks find it.
	}
	const found: string[] = [];
	for (const name of names) {
		if (found.length === LEFT_STAGED_MOST) break;
		if (name === but || name.startsWith(".")) continue;
		try {
			const folder = statSync(join(trees, STAGE, name));
			if (!folder.isDirectory()) continue;
			if (now - folder.mtimeMs <= HOLD_LEFT_MS) continue;
		} catch {
			// Gone since it was listed.
			continue;
		}
		found.push(name);
	}
	return found;
}
