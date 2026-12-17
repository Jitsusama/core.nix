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
import type { BoundTarget } from "../../../lib/core/review/index.ts";
import { ownCorners, ownListUnread } from "../own.ts";
import {
	type CouncilWait,
	councilStartStandIn,
	type StartsCouncil,
} from "../reviewed-first.ts";
import { refusalOf } from "./ask-place.ts";
import { askModule } from "./ask-tool.ts";

/** The id the start is called under, named on nothing: it runs in place. */
const INSIDE_PROPOSE = "review_offer-council";

/** A wait that a council started at the change's head would end. */
export type StartableWait = CouncilWait & {
	readonly start: NonNullable<CouncilWait["start"]>;
};

/**
 * Why a proposal's wait stays a refusal, or nothing where the proposal
 * starts the council itself. It stays one where no round would end it;
 * where the person's own list was meant to lift it and didn't read, so
 * a round would be spent on a slip; and, for a proposal naming no
 * reviewers, where that list keeps the repository to folders, since a
 * change wholly under them goes up as a draft and is marked ready with
 * no round at all, which only the change once put up can show.
 */
export async function staysRefused(
	bound: BoundTarget,
	waits: CouncilWait,
	namesReviewers: boolean,
): Promise<string | undefined> {
	if (waits.start === undefined) return waits.said;
	const unread = await ownListUnread();
	if (unread !== undefined) return `${waits.said} ${unread}`;
	const corners = namesReviewers ? [] : await ownCorners(bound);
	if (corners.length === 0) return undefined;
	return `${waits.said} No council was started for it: ${corners.join(", ")} of this repository is listed as the person's own, and a change wholly under that goes up with draft true and is marked ready with no council.`;
}

/** What a proposal's own start of its council needs from its call. */
export interface ProposalCall {
	readonly pi: ExtensionAPI;
	readonly ctx: ExtensionContext;
	readonly signal: AbortSignal | undefined;
	readonly checkout: string;
}

/**
 * Start the council `waits` names and judge the change again: the
 * lines the proposal's answer says of it, or why nothing is proposed.
 * Judged again rather than taken on trust, since a round that read
 * something other than the change's own commits lifts nothing; and
 * after a refused start too, since one refused because another began
 * meanwhile leaves a change the rule no longer holds.
 */
export async function beginCouncil(
	call: ProposalCall,
	waits: StartableWait,
	owed: () => Promise<CouncilWait | undefined>,
): Promise<{ begun: string } | { refusal: string }> {
	const range = `${waits.start.base}..${waits.start.head}`;
	const start = councilStartStandIn() ?? startedByAsk(call.pi, call.ctx);
	const started = await start(
		{ checkout: call.checkout, ...waits.start },
		call.signal,
	);
	const still = await owed();
	if ("refused" in started) {
		if (still === undefined) return { begun: "" };
		return {
			refusal: `${waits.said} This proposal started that council itself, over ${range}, and the start was refused, so nothing was proposed: ${started.refused}`,
		};
	}
	const round = `A council of ours was started over ${range} for this proposal:\n   ${started.said}`;
	if (call.signal?.aborted) {
		return { refusal: `Stopped, so nothing was proposed. ${round}` };
	}
	if (still) {
		return {
			refusal: `${round}\n   It still doesn't count for this change, so nothing was proposed. ${still.said}`,
		};
	}
	return {
		begun: `\n   No council of ours had read ${range}, so one was started over it first; its findings land as the next change (review_ask collect over that base and head).\n   ${started.said}`,
	};
}

/**
 * `review_ask start` over a local range, as a session would call it,
 * but in place: handed to a job, as a slow start is otherwise, it would
 * read as started while nothing was on the ledger yet.
 */
function startedByAsk(pi: ExtensionAPI, ctx: ExtensionContext): StartsCouncil {
	return async ({ checkout, base, head }, signal) => {
		const { runAsk } = await askModule();
		const answer = await runAsk(
			pi,
			INSIDE_PROPOSE,
			{ action: "start", repo: checkout, base, head },
			signal,
			ctx,
			true,
		);
		const refused = refusalOf(answer);
		if (refused !== undefined) return { refused };
		const [first] = answer.content;
		return {
			said: first?.type === "text" ? first.text : "Started a council of ours.",
		};
	};
}
