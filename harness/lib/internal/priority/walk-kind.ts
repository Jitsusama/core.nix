/**
 * The word a walk of a heavy checkout's git objects is queued under.
 *
 * The queue is one folder that every session on a machine shares, and
 * its sessions don't all run one harness: a session keeps the harness
 * it started on until it starts again. So the word a job's file says
 * its kind by is read by harnesses older and newer than the one that
 * wrote it, and the record of how each job ended is read the same way,
 * by the harness and by the program that measures the queue's hours.
 *
 * The kind was first named for one place's repository, and the package
 * holds no place's names. A word on a shared record can't change in one
 * step, since a harness that knows only the old word would meet a kind
 * it can't weigh. So it changes in two. This harness writes the word
 * every harness knows, and reads the word that follows it as the same
 * kind. Once every session on every machine runs a harness that reads
 * both, the two words below change places; the head after that drops
 * the first. Nothing else in the package says either word.
 */

/**
 * The word written, and the kind as every reader here holds it. It is
 * held as this one word and no wider, so a record built with it reads
 * as a walk's wherever it is handed on.
 */
export const WALK = "world-walk" as const;

/** The word that follows it, read as the same kind wherever it is met. */
export const WALK_TO_BE = "heavy-walk";

/**
 * `read` with its kind as this harness holds it: a record that says the
 * word to be is one of a walk. Whatever else it says is left as it is.
 */
export function withKindRead<T extends { readonly kind?: unknown }>(
	read: T,
): T {
	return read.kind === WALK_TO_BE ? { ...read, kind: WALK } : read;
}
