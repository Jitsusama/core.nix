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
 * Such a raising is remembered by its want's id and its count, while
 * it stands and after: the person's words to it answer nothing and
 * run no call, so whoever was given them hands them on as a line of
 * theirs, and tells that raising from a row held for their word, which
 * shares the id's opening, by asking here.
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

const ASKED = "agentic-harness.answer-giver-asked";

/** How many raisings are remembered: more than a session's gates leave unanswered words to. */
const MOST_ASKED = 32;

/** Remember that raising `raised` of the want `id` asks who gives its answer. */
export function asksGiver(id: string, raised: number): void {
	const cell = sessionCell<readonly string[]>(ASKED);
	cell.set([...(cell.get() ?? []), `${id}#${raised}`].slice(-MOST_ASKED));
}

/** Whether raising `raised` of the want `id` asked who gives its answer, standing or over. */
export function askedGiver(id: string, raised: number | undefined): boolean {
	const asked = sessionCell<readonly string[]>(ASKED).get() ?? [];
	return raised !== undefined && asked.includes(`${id}#${raised}`);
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
