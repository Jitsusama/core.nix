/**
 * What is said of a clearing from away that its ask did not take.
 *
 * The person clears an ask held in an open panel from their list,
 * giving no yes and no no (lib/internal/session/given.ts). A clearing
 * is no answer, so where nothing took it the words an untaken answer
 * gets would mislead: one turned away for want of the node's vouch is
 * not a pick for a guarded call, and an ask that takes none still
 * waits for an answer, never for a clearing given again. These say
 * what happened to a clearing, for the session's window and for the
 * person's list, and what they can do there. One that came for an ask
 * that was over by then is said as an answer so come is.
 *
 * Kept apart from ../steer.ts, which is near the length a file here
 * may grow to, beside what is said of words written to an ask no
 * longer shown (steer-unshown.ts).
 */

import type { FromAway } from "../../../lib/internal/session/given.ts";
import {
	type Took,
	UNREAD,
	UNVOUCHED,
} from "../../../lib/internal/session/took.ts";
import { answerWant } from "../../../lib/internal/session/wants.ts";

/** What the window says, and why the person's list says it failed. */
type Said = readonly [string, string];

/** What the window says of a clearing no node vouched they gave at a window of their own. */
export const CLEARING_UNVOUCHED =
	"A clearing from outside this window came for something this session asks, and this machine's node did not vouch that the person gave it at a window of their own, so nothing was cleared and it still waits.";

/** Why such a clearing's talk says it failed: the ask still stands. */
export const ANSWER_CLEARING_UNVOUCHED =
	"this machine's node did not vouch that it was given at a window of the person's own, which a clearing is taken on from outside its session, so nothing was cleared: it still waits, for an answer or a clearing at such a window or, where pi draws its session, a key in its session's window";

/** What the window says of a clearing for an ask that takes none from outside. */
export const CLEARING_UNREAD =
	"A clearing from outside this window came for something this session asks that takes none from there, so nothing was cleared and it still waits.";

/** Why such a clearing's talk says it failed: the ask still stands. */
export const ANSWER_CLEARING_UNREAD =
	"what it clears takes no clearing from outside its session, so nothing was cleared: it still waits, for an answer or, where pi draws its session, a key in its session's window";

/**
 * What became of `given`, handed to the session's want `id` as the
 * raising `raised` of it. A session reloaded onto this copy keeps the
 * wants a copy from before clearings holds, which reads a clearing as
 * words it does not have and throws: such a clearing is taken by
 * none, and its ask stands until its session starts again.
 */
export function takenOf(
	id: string,
	given: FromAway,
	raised: number | undefined,
): Took {
	if (!("cleared" in given)) return answerWant(id, given, undefined, raised);
	try {
		return answerWant(id, given, undefined, raised);
	} catch {
		return UNREAD;
	}
}

/**
 * What is said of what named a look and answered nothing: for a
 * clearing, which a look takes none of, that nothing was cleared
 * where the look still `waits`, and `gone` for any other.
 */
export function lookUntaken(
	given: FromAway | undefined,
	waits: boolean,
	gone: string,
): readonly [string, string?] {
	const cleared = given !== undefined && "cleared" in given;
	return cleared && waits ? [CLEARING_UNREAD, ANSWER_CLEARING_UNREAD] : [gone];
}

/**
 * What is said of what came from away and was not taken, by what its
 * ask said became of it as `took`: what `untaken` says of that for an
 * answer, and for a clearing the same but where it lacked a vouch or
 * its ask takes none. Nothing where `took` names nothing that became
 * of it, as one taken does.
 */
export function untakenAs(
	given: FromAway | undefined,
	untaken: Partial<Record<string, Said>>,
	took: unknown,
): Said | undefined {
	if (typeof took !== "string") return undefined;
	if (given === undefined || !("cleared" in given)) return untaken[took];
	if (took === UNVOUCHED)
		return [CLEARING_UNVOUCHED, ANSWER_CLEARING_UNVOUCHED];
	if (took === UNREAD) return [CLEARING_UNREAD, ANSWER_CLEARING_UNREAD];
	return untaken[took];
}
