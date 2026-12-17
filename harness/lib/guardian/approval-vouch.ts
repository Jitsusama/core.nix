/**
 * Whose yes an approval takes in a session whose pi draws nothing.
 *
 * Such a session says its approval to whatever reads its node
 * (gate-prompt.ts), and a yes to it lets a guarded call run. A steer's
 * file says whom it claims, never who wrote it: where this machine's
 * node knows the word and laid no such steer, the answer has lost his
 * name before it comes here (lib/mesh/steer-vouch.ts), but where the
 * node is from before the word, or none answered, a steer is read by
 * the name its file claims. That reading stands for his words and his
 * picks elsewhere, so a node may be updated after the harness. It does
 * not stand for an approval said with no screen (KP0L6A, 17 December
 * 2026): there the want is all he was shown and its yes runs a call a
 * guard stopped, so it is taken only where the node vouched that he
 * gave it at a window of his own. A page's vouch is none: a page
 * proves no key of his.
 *
 * An answer so turned away is not taken and what it answers still
 * stands, so his list says why and he can give it again.
 */

import { drawsNothing } from "../internal/session/no-screen.ts";
import { wantId } from "../internal/session/wants.ts";

/** How the id of a want that is an approval opens. */
const APPROVAL = wantId("approval", "");

/**
 * What the window says of an answer to an approval, said with no
 * screen, that no node vouched he gave at a window of his own.
 */
export const APPROVAL_UNVOUCHED =
	"An answer from outside this window came for an approval this session asks with no screen of pi's, and this machine's node did not vouch that the person gave it at a window of their own, so nothing was answered and it still waits.";

/** Why such an answer's talk says it failed: the approval still stands. */
export const ANSWER_UNVOUCHED =
	"this machine's node did not vouch that it was given at a window of the person's own, which an approval asked with no screen of pi's is taken on, so nothing took the answer: it still waits";

/** What of an answer's steer says whose it is (lib/mesh/steer.ts). */
interface AnswerSteer {
	/** The id of the want it answers. */
	readonly want?: string | undefined;
	/** What the node laid on it, where the node vouched for it. */
	readonly asked?: object | undefined;
	/** Whether a page said it. */
	readonly page?: true | undefined;
}

/**
 * What is said of `steer` where it answers an approval of the ambient
 * session, bound with no screen, without the node's vouch that the
 * person gave it at a window of their own: what the window says, then
 * why its talk failed. Nothing where the answer may be given on.
 */
export function approvalUnvouched(
	steer: AnswerSteer,
): readonly [string, string] | undefined {
	if (steer.want?.startsWith(APPROVAL) !== true || !drawsNothing()) {
		return undefined;
	}
	return steer.asked === undefined || steer.page === true
		? [APPROVAL_UNVOUCHED, ANSWER_UNVOUCHED]
		: undefined;
}
