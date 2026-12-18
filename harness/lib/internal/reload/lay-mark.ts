/**
 * The mark a node puts on its refusal of a seat's ask to be started
 * again at once (laid.ts's `askAgain`), where its pacing of a newly
 * laid harness made the refusal.
 *
 * Of the holds on one machine, a node starts only the first to ask
 * under a harness it has just laid, and refuses the rest until that
 * one presents from a new program: a harness that starts nothing then
 * costs a machine one seat and not all of them. Such a refusal is one
 * line, `{"Err": "<sentence>", "lay": "waiting"}` or
 * `{"Err": "<sentence>", "lay": "stopped"}`. Every other refusal is
 * `{"Err": "<sentence>"}` alone, as is every one of a node from before
 * the mark. Only an ask made at once that names no harness tree is
 * paced.
 *
 * The field and its two words are the node's, said here once: a seat
 * reads the mark and never the sentence beside it, which is the
 * node's to reword.
 */

/** The field of a refusal that holds the mark. */
export const LAY_MARK = "lay";

/**
 * Another hold went first under this lay and has no verdict yet: ask
 * again shortly.
 */
export const LAY_WAITING = "waiting";

/**
 * The first hold to go under this lay didn't come back: ask no more
 * until the node's link names another harness.
 */
export const LAY_STOPPED = "stopped";

/** What a node's pacing says of a lay, beside its refusal. */
export type LayMark = typeof LAY_WAITING | typeof LAY_STOPPED;

/**
 * The mark on what a node `said`, its line read as JSON: nothing where
 * it holds none, or one whose value isn't a word known here, which is
 * then a refusal as any other.
 */
export function layMarkOf(said: unknown): LayMark | undefined {
	const mark =
		typeof said === "object" && said !== null
			? Reflect.get(said, LAY_MARK)
			: undefined;
	return mark === LAY_WAITING || mark === LAY_STOPPED ? mark : undefined;
}
