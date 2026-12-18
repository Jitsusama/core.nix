/**
 * The hold one process keeps on a session's passes ahead
 * (scratch-ahead.ts) while it packs, lays or places them.
 *
 * Two at once undo each other. On the machine a session runs on, a
 * pass takes out the parts of the one before it, and a carry's last
 * pass does the same. On the machine it would land on, a pass that
 * holds the scratch whole empties the folder the passes stand in,
 * and an arrival moving that folder's files into the scratch
 * meanwhile would say a scratch whole that isn't. So each takes the
 * hold first, and whoever comes second is refused at once, to ask
 * again: nothing waits, since a carry that waited would be no move
 * of seconds.
 *
 * The hold is a file beside the record it guards, in the scratch
 * (scratch-ahead-record.ts), made new or not at all, holding a word
 * only its maker knows. It is told by its time and not by a pid, as a laying's
 * claim is (scratch-lay-claim.ts): a node runs these in fences of
 * their own, where another's pid names nothing. As a claim's is,
 * its time is kept fresh by a thread of its own for as long as it
 * is held, since five gibibytes took up to 270 seconds to lay and a
 * flush waits on whatever else writes the disk: only a hold whose
 * process died goes stale. Whoever lets go takes away only a hold
 * that still holds its own word, so one that was taken over while
 * its process stood still never takes its successor's away.
 *
 * A stale hold is taken over inside a second file of the same
 * kind, so two that find it stale together don't each take it: one
 * makes that file, looks again, takes the stale hold away and makes
 * its own; the other is refused. A process that dies inside it
 * leaves that file, which goes once it is stale itself.
 */

import { randomUUID } from "node:crypto";
import {
	lstatSync,
	mkdirSync,
	readFileSync,
	unlinkSync,
	writeFileSync,
} from "node:fs";
import { dirname } from "node:path";
import { errnoOf } from "../files/errno.ts";
import { freshened } from "./scratch-lay-claim.ts";

/**
 * How long a hold nothing freshened keeps others out: it is
 * freshened every two seconds while its process lives, so one older
 * than this was left by a process that died.
 */
export const HELD_FOR_MS = 60_000;

/** Why nothing is done with a session's passes while another process holds them. */
export const HELD_BY_ANOTHER =
	"another process packs, lays or places this session's passes here now";

/** Takes away what stands at `file`, which may be gone already. */
function gone(file: string): void {
	try {
		unlinkSync(file);
	} catch {
		// Gone already: whoever made it took it away.
	}
}

/** Makes the file at `file` new, holding `word`; whether it was made. */
function made(file: string, word: string): boolean {
	try {
		writeFileSync(file, word, { flag: "wx" });
		return true;
	} catch (error) {
		if (errnoOf(error) !== "EEXIST") throw error;
		return false;
	}
}

/** Whether what stands at `at` was made or freshened within {@link HELD_FOR_MS} of `now`. */
function fresh(at: string, now: number): boolean {
	const stood = lstatSync(at, { throwIfNoEntry: false });
	return stood !== undefined && now - stood.mtimeMs <= HELD_FOR_MS;
}

/** The word the hold at `file` holds; nothing where none stands. */
function wordIn(file: string): string | undefined {
	try {
		return readFileSync(file, "utf8");
	} catch {
		// Gone, or none to read: no one's word.
		return undefined;
	}
}

/**
 * Takes over the stale hold at `file` with one that holds `word`,
 * alone among those that would; whether it was taken.
 */
function tookOver(file: string, word: string, now: number): boolean {
	if (fresh(file, now)) return false;
	const taking = `${file}.taking`;
	if (!made(taking, word)) {
		// One that died as it took over left it: the next to ask takes over.
		if (!fresh(taking, now)) gone(taking);
		return false;
	}
	try {
		if (fresh(file, now)) return false;
		gone(file);
		return made(file, word);
	} finally {
		gone(taking);
	}
}

/**
 * Holds what the record at `record` says for this process alone,
 * kept fresh every `everyMs`, and answers what lets it go, which
 * takes away only a hold that is still this one's; nothing where
 * another holds it. One nothing freshened for {@link HELD_FOR_MS}
 * was left by a process that died, and is taken over.
 */
export function heldAlone(
	record: string,
	now: number = Date.now(),
	everyMs?: number,
): (() => void) | undefined {
	const file = `${record}.held`;
	mkdirSync(dirname(file), { recursive: true });
	const mine = randomUUID();
	if (!(made(file, mine) || tookOver(file, mine, now))) return undefined;
	const stop = freshened(file, everyMs);
	return () => {
		stop();
		if (wordIn(file) === mine) gone(file);
	};
}
