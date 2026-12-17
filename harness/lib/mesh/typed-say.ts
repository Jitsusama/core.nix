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
 * - never anew inside a run a line of theirs began or came into while
 *   the hold stood: there the session is told what they typed and
 *   asks them to type nothing, so an «ok» to that is no yes.
 *
 * Any other line takes nothing: the row stands as it was for their
 * press.
 */

import { saysPlainYes } from "../core/review/posting/plain-yes.ts";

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
	/**
	 * Their line typed while the hold stood, which began the run under
	 * way or came into it, until that run ends.
	 */
	theirLine?: string;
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
 * The session of `state` is told, by its own mesh_end, that the hold
 * whose row was laid at `since` stands. Answers that their yes is
 * awaited from the end of the run under way; or, inside a run a line
 * of theirs began or came into while the hold stood, that line, and
 * no yes is awaited by this telling.
 */
export function holdTold(
	state: TypedSay,
	since: string,
): { readonly awaited: true } | { readonly line: string } {
	if (state.theirLine !== undefined) return { line: state.theirLine };
	state.since = since;
	state.awaits = "soon";
	return { awaited: true };
}

/**
 * The run under way in the session of `state` has ended: on a reply
 * that `told` the person what it said, or on none. A yes awaited
 * since an earlier run's reply is awaited no longer.
 */
export function runEnded(state: TypedSay, told: boolean): void {
	delete state.theirLine;
	if (state.awaits === "soon" && told) state.awaits = true;
	else delete state.awaits;
}

/**
 * The person typed `line` in the window of the session of `state`,
 * `into` a run under way or beginning one, while the hold whose row
 * was laid at `since` stands, or none does. Answers `takes` where it
 * is their yes to that hold, why it is not, or nothing where no hold
 * stands for it to be a word on.
 */
export function lineTyped(
	state: TypedSay,
	line: { readonly text: string; readonly into: boolean },
	since: string | undefined,
): "takes" | Unread | undefined {
	if (since === undefined) {
		delete state.awaits;
		return undefined;
	}
	state.theirLine = line.text;
	if (line.into) return "into-a-run";
	const awaited = state.awaits === true && state.since === since;
	delete state.awaits;
	if (!saysPlainYes(line.text)) return "no-yes";
	if (!awaited) return "not-awaited";
	// Their yes is no line the run it begins is told to answer.
	delete state.theirLine;
	return "takes";
}
