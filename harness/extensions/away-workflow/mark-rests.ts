/**
 * The mark of a panel left unanswered comes down as a run ends that
 * leaves no ask of the person standing.
 *
 * A session whose approval panel nobody answered refuses calls that
 * need a yes until the person is seen, and marks itself on their list
 * for as long (`lib/guardian/unanswered.ts`). On 18 December such a
 * mark stood for an hour after its session's reply said it needed
 * nothing of them: a row with nothing behind it. What a run's end
 * asks of them is judged here, in away mode, so here is where the
 * mark is rested: once the run has settled and its end has said
 * what it asks, a mark with no ask beside it comes down. The refusing
 * stays, and the next call refused says the mark again.
 *
 * A reply that ends on an ask, or blocked, keeps the mark whatever
 * stands: such an ask may be sent back to be weighed before it is
 * said (settle-first.ts), and the run that answers it is judged in
 * its place.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { restUnanswered } from "../../lib/guardian/unanswered.ts";
import { endingOf } from "../../lib/internal/session/ending.ts";
import { askIn } from "./asking.ts";
import { summarize } from "./keep-going.ts";

/**
 * Rest the mark at each run of `pi`'s session that settles asking
 * nothing. Called after away mode's own hearing of a run's settling
 * is registered, since pi tells an extension's handlers in the order
 * they were registered and the mark is weighed against the wants that
 * hearing says.
 */
export function markRests(pi: ExtensionAPI): void {
	// The last words of the run settling, as its newest end said them.
	let said = "";
	pi.on("agent_end", (event) => {
		said = summarize(event.messages).lastText;
	});
	pi.on("agent_settled", () => {
		const asks = askIn(said) !== undefined || endingOf(said) === "blocked";
		said = "";
		if (!asks) restUnanswered();
	});
}
