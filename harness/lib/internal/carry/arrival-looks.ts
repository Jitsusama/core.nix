/**
 * How often an arrival that waits for its handover looks for it.
 *
 * A session's start may ask it to arrive a moment before its done
 * file, or a file that names, has landed in the share. A look a
 * second made a whole second of every such wait, whenever in it the
 * file came: of 33 arrivals on one machine on 17 December 11 waited,
 * 15 seconds between them, and 8 of those for exactly one look. So a
 * wait looks often while a share on its way would land, and no more
 * than it did once that has passed, since a wait may go on for hours
 * and each look reads the done file and asks after every file it
 * names.
 */

/** How often the handover folder is looked at once a wait has gone on {@link SOON_MS}. */
const LOOK_MS = 1000;

/** How often it is looked at until then. */
const LOOK_SOON_MS = 100;

/** How long a wait looks that often: a share on its way lands within it. */
const SOON_MS = 10_000;

/** How long an arrival that has waited `waited` milliseconds sleeps before it looks again. */
export function looksAgainIn(waited: number): number {
	return waited < SOON_MS ? LOOK_SOON_MS : LOOK_MS;
}
