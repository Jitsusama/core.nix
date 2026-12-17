/**
 * What became of an answer given to a want from away from its panel.
 *
 * Kept apart from wants.ts, which may not grow, and from line-ask.ts,
 * which reads wants.ts: an ask's `take` answers one of these, and
 * whoever gave the answer says of it what its person's list shows.
 */

/** What an ask's `take` answers where it took the answer. */
export const TAKEN = "taken";

/** What an ask's `take` answers of words it leaves to be handed on as a line. */
export const LINE = "line";

/**
 * What an ask's `take` answers where it read the answer and nothing
 * was there to tell its session of it: nothing is kept, the ask
 * stands as it was, and the answer is to be given again.
 */
export const UNTOLD = "untold";

/**
 * What an ask's `take` answers where what it asked was over by then:
 * answered already, or its act done, ended or asked anew. The answer
 * did nothing.
 */
export const GONE = "gone";

/**
 * What an ask's `take` answers where it read the answer as none of
 * its own: nothing is kept and the ask stands as it was.
 */
export const UNREAD = "unread";

/**
 * What an ask's `take` answers where it read the answer as one of its
 * own and nothing vouched that its person gave it where the ask takes
 * one (`given-by.ts`): nothing is kept and the ask stands as it was.
 */
export const UNVOUCHED = "unvouched";

/**
 * What a want answers of an answer that named no raising where it has
 * said more than one ask: no ask reads it, since nothing shows which
 * of them its writer read.
 */
export const UNNAMED = "unnamed";

/** What an ask's `take` says became of the answer, by name. */
export type Became =
	| typeof TAKEN
	| typeof LINE
	| typeof UNTOLD
	| typeof GONE
	| typeof UNREAD
	| typeof UNVOUCHED;

/**
 * Whether an ask took the answer, or what became of it where none
 * did, or the answer named none of several asks. False where nothing
 * was there to take it.
 */
export type Took = boolean | Exclude<Became, typeof TAKEN> | typeof UNNAMED;

/**
 * What an ask's `take` answered, read as what became of the answer.
 * A take raised by a load from before these names answers none of
 * them, and took what it was given, as every take then did but for a
 * line: so one that names nothing is read as taken, and a take
 * written now names what became ({@link Became}).
 */
export function tookAs(became: unknown): Took {
	if (became === LINE || became === UNTOLD) return became;
	if (became === GONE || became === UNREAD) return became;
	return became === UNVOUCHED ? became : true;
}
