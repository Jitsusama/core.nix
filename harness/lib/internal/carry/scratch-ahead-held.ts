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
 * The hold is a file beside the record it guards, in this machine's
 * state, made new or not at all. It is told by its time and not by
 * a pid, as a laying's claim is (scratch-lay-claim.ts): a node runs
 * these in fences of their own, where another's pid names nothing.
 */

import { randomUUID } from "node:crypto";
import {
	closeSync,
	linkSync,
	lstatSync,
	mkdirSync,
	openSync,
	renameSync,
	unlinkSync,
} from "node:fs";
import { dirname } from "node:path";
import { errnoOf } from "../files/errno.ts";

/**
 * How long a hold nothing let go keeps others out: a pass of
 * gigabytes is packed or laid in about a minute, so one older than
 * this was left by a process that died.
 */
const HELD_FOR_MS = 10 * 60_000;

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

/**
 * Holds what the record at `record` says for this process alone,
 * and answers what lets it go; nothing where another holds it. One
 * older than {@link HELD_FOR_MS} was left by a process that died:
 * it is moved aside before it is taken away, and put back where it
 * turns out to be another's made since, so two never hold at once.
 */
export function heldAlone(
	record: string,
	now: number = Date.now(),
): (() => void) | undefined {
	const file = `${record}.held`;
	mkdirSync(dirname(file), { recursive: true });
	const fresh = (at: string) => {
		const stood = lstatSync(at, { throwIfNoEntry: false });
		return stood !== undefined && now - stood.mtimeMs <= HELD_FOR_MS;
	};
	for (const last of [false, true]) {
		try {
			closeSync(openSync(file, "wx"));
			return () => gone(file);
		} catch (error) {
			if (errnoOf(error) !== "EEXIST") throw error;
		}
		if (last || fresh(file)) return undefined;
		const aside = `${file}.${randomUUID()}`;
		try {
			renameSync(file, aside);
			if (fresh(aside)) linkSync(aside, file);
		} catch {
			// Gone since, or another made its own meanwhile, which stands.
		}
		gone(aside);
	}
	return undefined;
}
