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
 * Kept in a session's cell and not in this module: a reload loads the
 * module afresh while an approval raised by the old copy still stands,
 * and its take must read what the new copy's giver said.
 */

import { sessionCell } from "../../core/session/index.ts";

/** What of an answer's steer says who gave it (lib/mesh/steer.ts). */
export interface Giver {
	/** What the node laid on it, where the node vouched for it. */
	readonly asked?: { readonly surface?: string | undefined } | undefined;
	/** Whether a page said it. */
	readonly page?: true | undefined;
}

const GIVER = "agentic-harness.answer-giver";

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
