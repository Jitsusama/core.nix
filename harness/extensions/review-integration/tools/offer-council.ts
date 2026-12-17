/**
 * A proposal for review starting the council of ours it waits on.
 *
 * The wait is Joel's rule (reviewed-first.ts) and stands. What it cost
 * was how it was met: on 17 December one machine counted five
 * proposals in five sessions refused for it in a day, after the tool's
 * own description had begun to say the wait was there. Each then
 * started the round the refusal named and proposed again, its whole
 * description sent twice. A call with `draft: false` has asked for
 * what needs the round, so the proposal starts it, as `review_ask
 * start` would over the same range, and goes on.
 *
 * Apart from `offer-propose.ts` because it changes with how a round is
 * started, not with how a proposal is filled in.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { sessionCell } from "../../../lib/core/session/index.ts";
import { refusalOf } from "./ask-place.ts";
import { askModule } from "./ask-tool.ts";
import type { Answer } from "./shared.ts";

/** The range a council is started over, in the checkout that reads it. */
export interface CouncilRange {
	readonly checkout: string;
	readonly base: string;
	readonly head: string;
}

/** Starts a council over a range, answering as `review_ask start` does. */
export type StartsCouncil = (range: CouncilRange) => Promise<Answer>;

/**
 * The id the start is called under. Its slash says the call runs
 * inside another, so a start is never moved to a job of its own: the
 * proposal waiting on it couldn't go on.
 */
const INSIDE_PROPOSE = "review_offer/council";

/** Where a test's stand-in for the start is kept, a session's own. */
const STAND_IN = "agentic-harness.pi/review-council-start-stand-in";

/** Start councils by `start` instead of `review_ask`, for a test. */
export function startCouncilsWith(start: StartsCouncil | undefined): void {
	const cell = sessionCell<StartsCouncil>(STAND_IN);
	if (start === undefined) cell.clear();
	else cell.set(start);
}

/**
 * Start a council of ours over `range` in the background: what the
 * start said, or why it was refused.
 */
export async function startOwnCouncil(
	pi: ExtensionAPI,
	ctx: ExtensionContext,
	range: CouncilRange,
): Promise<{ said: string } | { refused: string }> {
	const standIn = sessionCell<StartsCouncil>(STAND_IN, ctx).get();
	const answer = await (standIn ?? startedByAsk(pi, ctx))(range);
	const refused = refusalOf(answer);
	if (refused !== undefined) return { refused };
	const [first] = answer.content;
	return {
		said: first?.type === "text" ? first.text : "Started a council of ours.",
	};
}

/** `review_ask start` over a local range, as a session would call it. */
function startedByAsk(pi: ExtensionAPI, ctx: ExtensionContext): StartsCouncil {
	return async ({ checkout, base, head }) => {
		const { runAsk } = await askModule();
		return runAsk(
			pi,
			INSIDE_PROPOSE,
			{ action: "start", repo: checkout, base, head },
			undefined,
			ctx,
		);
	};
}
