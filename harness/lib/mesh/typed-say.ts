/**
 * The person's typed word on the hold a session's own end laid for
 * their say (extensions/mesh-workflow/tools/end-self.ts): which line
 * they type in the session's window is their yes to it.
 *
 * On 17 December a session that meant to end with the person's ask
 * unfinished laid its row, and they answered by typing a yes in its
 * window in place of pressing the row. mesh_end still answered
 * «Nothing ended»: their say was read only from the mark their press
 * writes (lib/mesh/remains.ts), never from a line they typed. An
 * answer of theirs that nothing followed.
 *
 * A yes here stands for the end of a session with their ask
 * unfinished, so none is guessed. It is the harness's own judge that
 * reads it (`saysPlainYes`), never the session's claim, and it is
 * awaited narrowly:
 *
 * - only from the end of a run in which the session was told its hold
 *   stands, and only where that run ended on a reply, which is what
 *   told them. A run they stopped, or one that failed or was cut
 *   short, told them nothing, and the yes they type after it is for
 *   something else: it falls to their press, and is carried to no
 *   later run;
 * - only as their first line after that reply. Any line spends it,
 *   and so does the end of another run, whose reply was about
 *   something else;
 * - never from a line typed into a run under way, which they typed
 *   before that run replied. Such a line spends nothing either;
 * - anew only once the session next calls its end: a line of theirs
 *   that is no yes is their word on the hold, taken as work, and an
 *   «ok» to the reply that did it is a yes to nothing.
 * - on a row not confirmed at their side, only in words of assent:
 *   a saying that tells a session to act («go ahead», «proceed»)
 *   may mean carry on, and ends nothing.
 *
 * Any other line ends nothing: the row stands as it was.
 */

import { meant, saysPlainYes } from "../core/review/posting/plain-yes.ts";

/** What a session keeps of the person's typed word on its hold. */
export interface TypedSay {
	/** When the row was laid whose hold their yes is awaited for. */
	since?: string;
	/**
	 * Whether their next line, where a yes, takes the hold: `soon`
	 * once the session is told the hold stands, true once that run
	 * ended on a reply, and unset where it did not or a line came.
	 */
	awaits?: "soon" | true;
}

/**
 * Why a line typed while a hold stood was not read as their yes to
 * it: it says more or other than a yes (`no-yes`); it is a yes that
 * was not their first line after a reply that told them the hold
 * stands (`not-awaited`); or it was typed into a run under way
 * (`into-a-run`).
 */
export type Unread = "no-yes" | "not-awaited" | "into-a-run";

/**
 * What a session told its hold stands is told where the person's
 * plain yes is awaited from the end of the run under way: it tells
 * them so, since a yes is theirs to type only once a reply has told
 * them it ends this, and never reads one itself.
 */
export const YES_AWAITED =
	"Their plain yes ends it too: tell them so in one plain line of this reply, which asks nothing itself, as that a plain yes typed here as their next line is taken as their done on the row. The harness reads that line itself, only as their first after this reply, and tells this session of it: never take a yes on this session's own reading.";

/**
 * The ask itself, as the person reads it. A reply that ends on these
 * words has told them a yes ends the session, so the harness awaits
 * one after it ({@link endsOnAsk}): the words do what they say.
 */
export const END_ASK =
	"Type yes to end this session; any other line keeps it and is taken as work.";

/**
 * What the ask a session writes puts to the person where no row of
 * its is confirmed at their side and their plain yes is awaited: one
 * question, whether it may end. An ask that offers «carry on or stay
 * resting» beside it lets «go ahead», meant as carry on, end the
 * session.
 */
export const YES_ASKED = `one question only, whether this session may end, in these words: «${END_ASK}» It offers no carrying on and no resting, which a yes could be read of instead. The harness reads their line itself, only as their first after this reply, and tells this session of it: never take a yes on this session's own reading.`;

/** What opens a line that is part of the ask above it (want-parts.ts). */
const PART = /^(?:Led to it|Options|I'd choose|Holds up):/u;

/** What may close the ask's line after its words: a quote or emphasis. */
const CLOSES = /[\s»"'*_`]+$/u;

/**
 * Whether `reply` ends on the ask, word for word: its last line ends
 * on {@link END_ASK}, or its `Needs you:` line does and only the
 * lines that make an ask whole stand under it, which are part of
 * that line. A reply that names the ask and ends on another, or one
 * that rewords it, puts another question, and a yes to it is not a
 * yes to this.
 */
export function endsOnAsk(reply: string): boolean {
	const lines = reply
		.split("\n")
		.map((line) => line.trim())
		.filter((line) => line !== "");
	const under = [...lines].reverse().findIndex((line) => !PART.test(line));
	const line = under < 0 ? undefined : lines.at(-1 - under);
	if (line === undefined) return false;
	if (!line.replace(CLOSES, "").endsWith(END_ASK)) return false;
	return under === 0 || line.startsWith("Needs you:");
}

/** A word that assents by itself and tells nobody to act. */
const ASSENT =
	"yes|yep|yeah|yup|ok|okay|sure|alright|absolutely|definitely|approved|confirmed|granted";

/** A line that is such words from end to end. */
const ONLY_ASSENT = new RegExp(
	`^(?:(?:${ASSENT}|please|pls|and) )*(?:${ASSENT})(?: (?:please|pls))?$`,
	"u",
);

/**
 * Whether the plain yes `typed` is words of assent alone, with no
 * saying that tells a session to act («go ahead», «proceed», «do
 * it»): to a session resting on its ask, such a saying may mean
 * carry on. A word is read through one slip of the fingers, as
 * `saysPlainYes` reads it: «yees» is a yes, «procede» is «proceed».
 */
function onlyAssents(typed: string): boolean {
	return typed
		.split("\n")
		.map((line) =>
			line
				.toLowerCase()
				.replace(/[^a-z]+/gu, " ")
				.trim()
				.split(" ")
				.map(meant)
				.join(" "),
		)
		.filter((line) => line !== "")
		.every((line) => ONLY_ASSENT.test(line));
}

/**
 * The session of `state` is told, by its own mesh_end, that the hold
 * whose row was laid at `since` stands: their yes is awaited from
 * the end of the run under way, where it ends on a reply.
 */
export function holdTold(state: TypedSay, since: string): void {
	state.since = since;
	state.awaits = "soon";
}

/**
 * A reply of the session of `state` ended on the ask
 * ({@link endsOnAsk}) while the hold whose row was laid at `since`
 * stands: it told them a yes ends this, whichever run wrote it, so
 * theirs is awaited as their first line after it.
 */
export function askTold(state: TypedSay, since: string): void {
	state.since = since;
	state.awaits = true;
}

/**
 * The run under way in the session of `state` has ended: on a reply
 * that `told` the person what it said, or on none. A yes awaited
 * since an earlier run's reply is awaited no longer.
 */
export function runEnded(state: TypedSay, told: boolean): void {
	if (state.awaits === "soon" && told) state.awaits = true;
	else delete state.awaits;
}

/**
 * The person typed `line` in the window of the session of `state`,
 * `into` a run under way or beginning one, while the hold whose row
 * was laid at `since` stands, or none does. Answers `takes` where it
 * is their yes to that hold, why it is not, or nothing where no hold
 * stands for it to be a word on. `confirmed` where the row is
 * confirmed at their side: elsewhere only words of assent are a yes.
 */
export function lineTyped(
	state: TypedSay,
	line: { readonly text: string; readonly into: boolean },
	since: string | undefined,
	confirmed = false,
): "takes" | Unread | undefined {
	if (since === undefined) {
		delete state.awaits;
		return undefined;
	}
	if (line.into) return "into-a-run";
	const awaited = state.awaits === true && state.since === since;
	delete state.awaits;
	if (!saysPlainYes(line.text)) return "no-yes";
	if (!(confirmed || onlyAssents(line.text))) return "no-yes";
	return awaited ? "takes" : "not-awaited";
}
