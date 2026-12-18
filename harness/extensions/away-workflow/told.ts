/**
 * What a session is told of an absence it didn't hear begin.
 *
 * A session hears that the person left from the `away` tool's own
 * answer, where it made the call, and from the send-back at the end of
 * a run that said neither `Done:`, `Blocked:` nor `Waiting:`. One the
 * machine's word sends away, or the person's own machine where it
 * runs on a room, heard neither: it worked as though they were there
 * until its first run ended, and one that started or arrived in the
 * absence did the same. A compaction can drop the tool's answer as
 * well.
 *
 * So whether the person is away stands in the session as a standing
 * context (lib/prompt): in the prompt of a session that first talks
 * while they are away, and said once, as a run starts, to one under
 * way each time it changes, and again after a compaction that dropped
 * it. It says the one fact and what follows from it, with no goal and
 * no time, so a leave taken up twice or a goal let go says nothing
 * new. Where a `Blocked:` of the session's stands for them it says
 * that too, with its line and how a reply to a peer is held to it
 * (block-stands.ts): the run that reads it is the one a peer's
 * message begins, hours after the session read its rules. Once the
 * block is over in the absence, the fact is said again without it.
 *
 * What it costs: one short message a session each time the person
 * leaves or comes back, or a block of its own rises or ends in an
 * absence, beside the tool's answer or the return's own
 * note where the session heard those too, and a ledger line in its
 * log beside each.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { isAway } from "../../lib/internal/away/state.ts";
import {
	registerStandingContext,
	type StandingContextWording,
} from "../../lib/prompt/index.ts";
import { blockStandsText } from "./block-stands.ts";

const LABEL = "[Away mode]";

/** What a session is told while the person is away. */
const AWAY =
	"The user is away, so away mode is on in this session: nothing waits on them, a blocking approval is held for their return and ask takes your recommendation. End a run only with a last line starting `Done:`, `Blocked:` or `Waiting:`.";

/** What it is told once they are back. */
const HERE =
	"the user is here, so away mode is off in this session: what needs them is asked of them.";

/**
 * Only the one fact is taken back: the goal, the calls held and what
 * was decided are said beside it and stand.
 */
const SUPERSEDES =
	"This supersedes what was said earlier of whether the user is away.";

/** How the absence reads in the prompt and when it changes. */
const AWAY_STANDS: StandingContextWording = {
	customType: "away-stands",
	inPrompt: (text) => `\n\n${LABEL} ${text}`,
	changed: (text) => `${LABEL} Now: ${text ?? HERE} ${SUPERSEDES}`,
};

/**
 * Say something to the model with the person's next message, or
 * alongside the run under way when there is one, so it is read now
 * rather than a turn late.
 */
export function sayWithTurn(
	pi: ExtensionAPI,
	ctx: ExtensionContext,
	customType: string,
	content: string,
): void {
	pi.sendMessage(
		{ customType, content, display: true },
		{ deliverAs: ctx.isIdle() ? "nextTurn" : "steer" },
	);
}

/**
 * Keep the session told of whether the person is away, and of the
 * `Blocked:` line of its own that `block` says stands for them then.
 */
export function tellOfAway(
	pi: ExtensionAPI,
	block: () => string | undefined = () => undefined,
): void {
	// Read by the context of the run that starts, never the ambient
	// conversation: a host keeps an absence for each conversation.
	registerStandingContext(pi, AWAY_STANDS, (ctx) => {
		if (!isAway(ctx)) return null;
		const stands = block();
		return stands === undefined ? AWAY : `${AWAY} ${blockStandsText(stands)}`;
	});
}
