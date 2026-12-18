/**
 * A session carried, or begun again, while it rests on an ask to its
 * person lands resting.
 *
 * A node starts a session it carried with a line on pi's command
 * line, the launcher opens one again with the same words, and the
 * carry's own program tells it of its carry by steers. Pi reads
 * each as it reads a typed line, so each began a run. A session that
 * rested on an ask had nothing to carry on with: on 18 December 2026
 * one carried with a `Needs you:` line standing answered three times
 * in eleven seconds, the ask again and then `Blocked:` twice as its
 * person's absence sent it back, so a `Blocked:` rose beside the
 * question for one ask nobody had answered.
 *
 * So while a question of the session's own or a `Blocked:` stands, an
 * arrival line begins no run: it is laid to be read with the next
 * turn, with the ask that stands beside it. A session that rests on
 * no ask, or on an answer kept to be read, lands as it always did,
 * and so does any line that is no arrival's: a person's, a peer's, a
 * job's result.
 *
 * Where a run begins all the same, the landing's run is the one
 * under way as the line came, or the first begun within a minute of
 * it, as a peer's question that waited begins one. Where it ends on the ask that stands,
 * the ask stands as it stood: nothing is sent back over it while the
 * person is away, and the log says the ask was said again at a
 * landing ({@link SAID_AGAIN_ENTRY}), which the ask sensor counts.
 * Any other ending is judged as it always was.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { automatedReasonOf } from "../../lib/internal/automated.ts";
import { PI_CARRY } from "../../lib/internal/carry/ordered.ts";
import { blockedLine, endingOf } from "../../lib/internal/session/ending.ts";
import type { KeptWant } from "../../lib/internal/session/kept-wants.ts";
import { askIn } from "./asking.ts";
import { rests } from "./here.ts";
import type { KeptWants } from "./kept-wants.ts";
import { SAID_AGAIN_ENTRY, type SaidAgainAtLanding } from "./said-again.ts";

export { SAID_AGAIN_ENTRY };

/** The custom message an arrival line is laid as. */
export const LANDED_RESTING_MESSAGE = "away-landed-resting";

/** How the node's line for a session it carried gives its reason. */
const NODE_CARRIED = `${PI_CARRY} carried this session here from `;

/**
 * How the launcher opens what it says to a session it opened again:
 * as the reason of the line it starts one with, and as the words of
 * the steer it lays for one that already runs.
 */
const LAUNCHER_REOPENED =
	"Reopen Them All in the launcher reached this session";

/** How the reason of a steer this machine laid opens. */
const MACHINE_SAID = "said by this machine's ";

/**
 * How the reason of a steer the carry's program wrote opens. Each is
 * a telling of the carry: where the session landed, what came with it
 * and what stayed, or that it never left.
 */
const CARRY_SAID = `${MACHINE_SAID}${PI_CARRY}`;

/**
 * How long after an arrival a run may begin and still be the
 * landing's: a peer's question or a job's result that waited on the
 * session begins its run as the session starts, within seconds. A run
 * begun later is no landing's, and is judged as any run is.
 */
export const LANDING_RUN_BEGINS_MS = 60_000;

/**
 * Whether `text` is a line that says a session landed: the node's for
 * one it carried, the launcher's for one it opened again, or what the
 * carry's own program tells a session. Each opens with the harness's
 * header, so no line a person wrote is one.
 */
export function isArrivalLine(text: string): boolean {
	const reason = automatedReasonOf(text);
	if (reason === undefined) return false;
	if (
		reason.startsWith(NODE_CARRIED) ||
		reason.startsWith(LAUNCHER_REOPENED) ||
		reason.startsWith(CARRY_SAID)
	) {
		return true;
	}
	if (!reason.startsWith(MACHINE_SAID)) return false;
	const opening = text.trimStart();
	const body = opening.slice(opening.indexOf(".]") + 2).trimStart();
	return body.startsWith(LAUNCHER_REOPENED);
}

/** What a session is laid in place of a run: its arrival line, and the ask that stands. */
export function landedRestingText(line: string, ask: string): string {
	return `${line}\n\nThis session began no run on that line: it rests on an ask to the person that stood as it landed and stands still, unanswered, as it was: «${ask}». Nothing said it again. Where a later run ends with that ask still open, end on its line word for word, so it stays the one ask.`;
}

/** What the landing reads of the session's kept wants. */
type Kept = Pick<KeptWants, "standing" | "asksOn" | "another" | "says">;

/** The ask to the person that stands unanswered, a question before a block. */
function standingAsk(wanting: Kept): KeptWant | undefined {
	const question = wanting.standing("question");
	if (question !== undefined && question.answered !== true) return question;
	return wanting.standing("blocked");
}

/** The ask `stood` as the reply `text` ends on it again, or nothing where it doesn't. */
function saidAgainIn(
	wanting: Kept,
	stood: KeptWant,
	text: string,
): string | undefined {
	if (stood.kind === "blocked") {
		const line = endingOf(text) === "blocked" ? blockedLine(text) : undefined;
		return line && wanting.says("blocked", line) ? line : undefined;
	}
	const asked = askIn(text);
	if (asked === undefined) return undefined;
	return wanting.asksOn(asked) || !wanting.another(asked) ? asked : undefined;
}

/** What the session's events ask of its landing. */
export interface LandsResting {
	/**
	 * A run settled on `text`, stopped or not: whether it is the
	 * landing's run ending on the ask that stood, which is then counted
	 * and stands as it stood. The landing's run is the one under way as
	 * an arrival line came, or the first begun within
	 * {@link LANDING_RUN_BEGINS_MS} of it.
	 */
	saidAgain(text: string, aborted: boolean): boolean;
}

/**
 * Hold a session's arrival lines on `pi` while an ask of `wanting`
 * stands: `seen` is told the context each line came with, before the
 * wants are read for it.
 */
export function landsResting(
	pi: ExtensionAPI,
	wanting: Kept,
	seen: (ctx: ExtensionContext) => void,
): LandsResting {
	/** When an arrival line came while an ask stood, until a run answers for it. */
	let arrived: number | undefined;
	/** Whether the run under way is the landing's. */
	let landing = false;
	pi.on("agent_start", () => {
		if (arrived === undefined || landing) return;
		if (Date.now() - arrived <= LANDING_RUN_BEGINS_MS) landing = true;
		else arrived = undefined;
	});
	pi.on("input", (event, ctx) => {
		if (!isArrivalLine(event.text)) return undefined;
		seen(ctx);
		const ask = standingAsk(wanting);
		if (ask === undefined) return undefined;
		arrived = Date.now();
		// A run under way takes the line as it takes any, and is the landing's.
		landing = !rests(ctx);
		if (landing) return undefined;
		pi.sendMessage(
			{
				customType: LANDED_RESTING_MESSAGE,
				content: landedRestingText(event.text, ask.said),
				display: true,
			},
			{ deliverAs: "nextTurn" },
		);
		return { action: "handled" as const };
	});
	return {
		saidAgain(text, aborted) {
			if (!landing) return false;
			landing = false;
			arrived = undefined;
			const stood = standingAsk(wanting);
			if (aborted || stood === undefined) return false;
			const asked = saidAgainIn(wanting, stood, text);
			if (asked === undefined) return false;
			const again: SaidAgainAtLanding = {
				kind: stood.kind,
				asked,
				since: stood.since,
			};
			pi.appendEntry(SAID_AGAIN_ENTRY, again);
			return true;
		},
	};
}
