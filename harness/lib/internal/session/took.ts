/**
 * What became of an answer given to a want from away from its panel.
 *
 * Kept apart from wants.ts, which may not grow, and from line-ask.ts,
 * which reads wants.ts: an ask's `take` answers one of these, and
 * whoever gave the answer says of it what its person's list shows.
 */

/** What an ask's `take` answers of words it leaves to be handed on as a line. */
export const LINE = "line";

/**
 * What an ask's `take` answers where it read the answer and nothing
 * was there to tell its session of it: nothing is kept, the ask
 * stands as it was, and the answer is to be given again.
 */
export const UNTOLD = "untold";

/**
 * Whether an ask took the answer, left its words to be handed on as a
 * line, or stands untold of it. False where nothing was there to take
 * it.
 */
export type Took = boolean | typeof LINE | typeof UNTOLD;

/** What an ask's `take` answered, read as what became of the answer. */
export function tookAs(answered: unknown): Took {
	return answered === LINE || answered === UNTOLD ? answered : true;
}
