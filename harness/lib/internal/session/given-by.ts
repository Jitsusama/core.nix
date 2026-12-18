/**
 * Who gives the answer a want is taking now.
 *
 * A want takes an answer as its person's, with no word of who gave it
 * (wants.ts): what it is handed is the pick alone. One ask needs more.
 * A guard's gate said as an approval with no screen runs a guarded
 * call on a yes, so its own take asks whether this machine's node
 * vouched that the person gave the answer at a window of their own
 * (lib/guardian/approval-vouch.ts). The rule is that raising's and no
 * other's, so it is the take that asks, and whoever gives a steer's
 * answer to a want says here, for as long as the want takes it, what
 * the node laid on the steer.
 *
 * A take may tell its session of the answer in a line of its own, as
 * a row held for the person's word does, and that line starts the
 * session on the act. Where the answer was kept before it was handed
 * on (lib/mesh/steer-kept.ts), the line is where its age has to be
 * said: a message after it is read once the act is done. So whatever
 * tells a session of an answer reads here what to say of its keeping
 * ({@link keptAtTake}), and whoever gave the answer reads whether it
 * was said ({@link toldAtTake}), to say it no second time.
 *
 * Kept in a session's cell and not in this module: a reload loads the
 * module afresh while an approval raised by the old copy still stands,
 * and its take must read what the new copy's giver said.
 */

import { type SessionRef, sessionCell } from "../../core/session/index.ts";
import { type KeptAnswer, keptPassedSaid } from "../../mesh/steer-kept.ts";

/** What of an answer's steer says who gave it (lib/mesh/steer.ts). */
export interface Giver {
	/** What the node laid on it, where the node vouched for it. */
	readonly asked?: { readonly surface?: string | undefined } | undefined;
	/** Whether a page said it. */
	readonly page?: true | undefined;
	/** How it was kept before it was handed on, where the steer says. */
	readonly kept?: KeptAnswer | undefined;
	/** The want it answers, whose id ends with when its ask began. */
	readonly want?: string | undefined;
}

const GIVER = "agentic-harness.answer-giver";

/** The session cell keeping the giver whose answer's keeping a take last said. */
const TOLD = "agentic-harness.answer-kept-told";

/** What `take` answers, run while `giver` is who gives the answer it takes. */
export function givenBy<T>(giver: Giver, take: () => T): T {
	const cell = sessionCell<Giver>(GIVER);
	const before = cell.get();
	cell.set(giver);
	try {
		return take();
	} finally {
		if (before === undefined) cell.clear();
		else cell.set(before);
	}
}

/**
 * Whether the answer being taken now was given at a window of the
 * person's own, as this machine's node vouched: a surface it proved,
 * and no page, which proves no key of theirs. Not where the node
 * proved their login alone, as from a terminal, and not where nobody
 * said who gives it.
 */
export function givenAtWindow(): boolean {
	const giver = sessionCell<Giver>(GIVER).get();
	return giver?.asked?.surface !== undefined && giver.page !== true;
}

/**
 * What the line that tells a session of the answer being taken now
 * says after its own words, where that answer was kept before it
 * reached the session: when it was given, how long before, the ask it
 * answered and to weigh it by that age, after a space. Nothing where
 * it was handed on at once, names no second it was given, or nobody
 * said who gives it. Reading it notes the answer as told.
 */
export function keptAtTake(): string {
	const giver = sessionCell<Giver>(GIVER).get();
	const said = giver === undefined ? undefined : keptPassedSaid(giver);
	if (giver === undefined || said === undefined) return "";
	sessionCell<Giver>(TOLD).set(giver);
	return ` ${said}`;
}

/**
 * Whether a line of the take that took `giver`'s answer, in the
 * session `session` names or the ambient one, said how long it was
 * kept: that very answer, and no other of the same words.
 */
export function toldAtTake(giver: Giver, session?: SessionRef): boolean {
	return sessionCell<Giver>(TOLD, session).get() === giver;
}
