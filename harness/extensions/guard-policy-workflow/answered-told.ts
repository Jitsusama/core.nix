/**
 * What a session is told the second the person answers an approval
 * of its own.
 *
 * A session whose approval stands on the person's list may end its
 * reply on a `Needs you:` line asking the same yes, and then one act
 * holds two rows of theirs. Their answer at the panel ends the first;
 * the second stood until the session next ran, since nothing told it.
 * The entry a panel writes as it settles (`lib/ui/panel/panel-answered.ts`)
 * says the answer and its road, so the telling is made from it: which
 * approval, the second, the road and which way, and what the session
 * does with its line. A panel a stop or its asker took was answered
 * by nobody and is told to nobody here.
 */

import type { GateAnswered, GuardReport } from "../../lib/guardian/report.ts";

/** The roads an answer of the person's own takes, as the telling names each. */
const ROAD: Partial<Record<GateAnswered["road"], string>> = {
	window: "by a key in its window",
	list: "from their list",
};

/** What the session does with a line of its own, which ends the telling. */
const THEN =
	"Where your `Needs you:` line asked only for that answer, take it back: end your reply with the last line `Needs you: nothing`. Where it asked for anything else it still stands: end your reply without one, or on a new `Needs you:` line where what you need has changed.";

/** Which way they answered, as far as the entry knows. */
function wayOf(report: GuardReport, answered?: GateAnswered): string {
	if (report.kind === "approved") return "they approved it";
	if (report.kind === "rejected") return "they rejected it";
	return answered?.choice === undefined
		? "they answered it"
		: `they chose «${answered.choice}»`;
}

/** The time of day `at` falls on, to the second, in UTC. */
const secondOf = (at: number): string =>
	new Date(at).toISOString().slice(11, 19);

/**
 * The telling of `report`, answered at `at`, or nothing where nobody
 * answered: a panel a stop or its asker took, or a report that is no
 * answer. A pick made where pi draws no panel is reported approved or
 * rejected with no road (`lib/guardian/gate-prompt.ts`), and is told
 * with none.
 */
export function answeredTold(
	report: GuardReport,
	at: number,
): string | undefined {
	const answered = report.answered;
	const road = answered && ROAD[answered.road];
	const picked = report.kind === "approved" || report.kind === "rejected";
	if (answered ? !road : !picked) return undefined;
	const by = road ? `, ${road}` : "";
	const noted = answered?.noted ? ", with a note its gate holds" : "";
	return `The person answered the approval «${report.title}» at ${secondOf(at)} UTC${by}: ${wayOf(report, answered)}${noted}. ${THEN}`;
}
