/**
 * What a recall says where the log it would read next is the whole
 * log of a session carried here, which has yet to be laid.
 *
 * A session carried to this machine starts on a rolled log, and its
 * whole log up to the roll follows it, laid beside the rolled log
 * under a name only a carry gives (../carry/log-rolled.ts,
 * ../carry/parent-late.ts). Until it is laid, a recall finds no file
 * where the rolled log's record names its parent, and an answer that
 * said only what it found would read as though the session had no
 * more history than that. So the answer says the rest is on its
 * way.
 *
 * Only the log the session's own record names is told so. A whole
 * log that was read holds the records of the rolls before its own,
 * each naming the place a machine the session has since left laid
 * its parent, and the log that was read holds all those would: a
 * place gone behind a log that was read is nothing to wait for.
 */

import { PARENT } from "../carry/log-rolled.ts";
import type { OnDisk } from "./recall-on-disk.ts";

/** What an answer ends with while a carried session's whole log has yet to be laid. */
export const PARENT_AWAITED =
	"This session's whole log, which holds what came before it was moved to this machine, hasn't been laid here yet: it follows the session from the machine it left, and is laid as a run of the session begins once it has landed whole. Until then this answer holds nothing older than the move, so ask again in a later run.";

/**
 * {@link PARENT_AWAITED} where the read `disk` ended, with no log
 * read, at a place a carry lays a whole log that holds no file;
 * nothing for any other read.
 */
export function awaitedSaid(
	disk: Pick<OnDisk, "logs" | "unread">,
): string | undefined {
	const { logs, unread } = disk;
	if (logs > 0 || unread?.reason !== "ENOENT") return undefined;
	return unread.path.endsWith(`.jsonl${PARENT}`) ? PARENT_AWAITED : undefined;
}
