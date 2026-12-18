/**
 * The command that sends a change to a merge queue, as words posted
 * on the change can hold it.
 *
 * A queue reads its command from the first line of what is posted, so
 * a remark or a review that opened with it would queue a merge no
 * gate of the merge's saw. Kept apart from the watching of queued
 * changes (extensions/review-integration/queued.ts), since a review
 * posted from the person's own machine for another is held to it by a
 * program that loads no session (home/at-home.ts).
 */

/**
 * The command that sends a change to the merge queue, opening what
 * is said, alone or before an option or more lines.
 */
const MERGE_COMMAND = /^\s*\/merge(?:\s|$)/i;

/**
 * Whether `said` sends a change to the merge queue: a comment, a
 * reply, a line note, or a review's own words. It is read wider
 * than the queue is known to read, since a miss here would queue a
 * merge as a remark: in any case of letter, and with a NUL byte
 * taken as the blank a parser that strips its line takes it for.
 * The queue's parser is not in this repository; a peer read it.
 */
export function queuesMerge(said: string): boolean {
	return MERGE_COMMAND.test(said.replaceAll("\u0000", " "));
}
