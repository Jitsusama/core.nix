/**
 * A session carried, or begun again, while it rests on an ask to its
 * person lands resting.
 *
 * A node starts a session it carried with a line on pi's command
 * line, the launcher opens one again with the same words, and the
 * carry's own program tells it of its arrival by a steer. Pi reads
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
 * Where a run begins all the same, since one was under way as the
 * line came or something else starts one, the first run to end after
 * the arrival is the landing's. Where it ends on the ask that stands,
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

/** How the launcher's line for a session it opened again gives its reason. */
const LAUNCHER_REOPENED =
	"the machine restarted, and the launcher reopened this session";

/** How the reason of a steer the carry's program wrote opens. */
const CARRY_SAID = `said by this machine's ${PI_CARRY}`;

/** How the carry's program opens what it tells a session of its arrival. */
const ARRIVALS: readonly string[] = [
	"This session arrived here",
	"This session was carried here from ",
];

/**
 * Whether `text` is a line that says a session landed: the node's for
 * one it carried, the launcher's for one it opened again, or the
 * carry's own telling of the arrival. Each opens with the harness's
 * header, so no line a person wrote is one.
 */
export function isArrivalLine(text: string): boolean {
	const reason = automatedReasonOf(text);
	if (reason === undefined) return false;
	if (reason.startsWith(NODE_CARRIED) || reason === LAUNCHER_REOPENED) {
		return true;
	}
	if (!reason.startsWith(CARRY_SAID)) return false;
	const opening = text.trimStart();
	const body = opening.slice(opening.indexOf(".]") + 2).trimStart();
	return ARRIVALS.some((arrival) => body.startsWith(arrival));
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
	 * and stands as it stood. Only the first run to settle after an
	 * arrival line is the landing's.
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
	/** Whether an arrival line came while an ask stood, its run not yet settled. */
	let landed = false;
	pi.on("input", (event, ctx) => {
		if (!isArrivalLine(event.text)) return undefined;
		seen(ctx);
		const ask = standingAsk(wanting);
		if (ask === undefined) return undefined;
		landed = true;
		// A run under way takes the line as it takes any, and is the landing's.
		if (!rests(ctx)) return undefined;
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
			if (!landed) return false;
			landed = false;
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
