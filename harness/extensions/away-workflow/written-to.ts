/**
 * A question its person wrote a line to: what the session is told
 * with that line, and what its log says became of the ask.
 *
 * A line of theirs ends no question the session itself asked
 * (here.ts): the reply to that line keeps the ask by ending on it
 * again, and ends it otherwise. The rules a session reads say so,
 * and are read as it starts. On 16 December 2026 a session whose ask
 * its person had written past was told by a peer, in a message, to
 * say its line again; its next replies said only that the choice was
 * still theirs, and the choice was off their list for forty minutes.
 * So the session is told at the moment it matters: with their line,
 * in the turn that answers it, which ask stands and how its reply
 * keeps or ends it.
 *
 * What became of each such ask is written to the session's log, so
 * the rule can be weighed afterwards: how long an ask a reply kept
 * went on standing, and how many asks a reply ended that their line
 * had not in truth answered.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import type {
	KeptWant,
	TakenAsk,
} from "../../lib/internal/session/kept-wants.ts";
import { sayWithTurn } from "./told.ts";

/** The message that tells a session its person wrote while its ask stood. */
const WRITTEN_TO_MESSAGE = "away-written-to";

/** What a session is told with a line of theirs that came while `ask` stood. */
export function writtenToText(ask: string): string {
	return `Harness note: this line of the user's came while your ask to them stands: "${ask}". If their line does not answer it, end your reply on that same \`Needs you:\` line, word for word, with the lines under it: the ask stays on their list as it was and rings nothing. If their line answers it, end without that line, and the ask is read as answered. A different \`Needs you:\` line is a new ask, which ends this one and rings.`;
}

/**
 * Tell the session of `ctx`, where it has one, that a line of its
 * person's came while `ask` stood: with that line where the session
 * rests, and alongside the run under way where it does not.
 */
export function tellWritten(
	pi: ExtensionAPI,
	ctx: ExtensionContext | undefined,
	ask: string,
): void {
	if (ctx) sayWithTurn(pi, ctx, WRITTEN_TO_MESSAGE, writtenToText(ask));
}

/**
 * How the run a line of their person's started left standing the ask
 * that line was written to: its reply ended on that ask; it ended
 * with no words; it was stopped; or it ended with its process and
 * the session started again.
 */
export type KeptCause = "reply" | "no words" | "stopped" | "start";

/**
 * How the reply to a line of their person's ended the ask that line
 * was written to: it ended unmarked; on another `Needs you:` line; on
 * `Blocked:`; or saying nothing is left for them (`Done:`, `Waiting:`
 * or `Needs you: nothing`).
 */
export type OverCause = "unmarked" | "other ask" | "blocked" | "nothing left";

/** Whether `cause` is one that left the ask standing. */
function keeps(cause: KeptCause | OverCause): cause is KeptCause {
	return ["reply", "no words", "stopped", "start"].includes(cause);
}

/** What became of an ask its person wrote a line to, as its log says it. */
export interface WrittenOutcome {
	/**
	 * When the run their line started ended and left the ask standing,
	 * as an ISO time; for a `start`, when the session started again,
	 * since nothing recorded when that run ended. `taken.at` beside it
	 * is when their line came. Counted to learn how long an ask kept
	 * with no bell then stands (VV0WMB, 16 December 2026).
	 */
	readonly kept?: string;
	/**
	 * When the reply to their line ended, the ask with it, as an ISO
	 * time. Counted to read afterwards how many of the asks a reply
	 * ended so their line had in truth answered.
	 */
	readonly over?: string;
	/** What left the ask standing, or ended it. */
	readonly cause?: KeptCause | OverCause;
	/**
	 * Set where the reply kept the ask by asking it in other words,
	 * after a run that changed nothing: `asked` is the line it stood
	 * on and `askedAs` the line the reply asked it on, each whole, so
	 * every one kept so can be read for a new question taken as the
	 * old (VV0WMB, 17 December 2026).
	 */
	readonly reworded?: true;
	/** The line the reply asked it on, where that is `reworded`. */
	readonly askedAs?: string;
}

/** What a session's log says became of an ask their line was written to. */
interface WrittenRecord extends WrittenOutcome {
	/** The ask's line. */
	readonly asked: string;
	/** The ask as it stood: its line, its start and when their line came. */
	readonly taken: TakenAsk;
}

/**
 * The log's record of what became of `wrote` at `now`, by `cause`, or
 * none where no line of theirs was written to it. `askedAs` is the
 * line a reply asked it on in other words, where it kept it so.
 */
export function outcomeOf(
	wrote: KeptWant,
	cause: KeptCause | OverCause,
	now: Date,
	askedAs?: string,
): WrittenRecord | undefined {
	const { said, since, writtenTo: at, firstSince } = wrote;
	if (at === undefined) return undefined;
	const stood = firstSince === undefined ? {} : { firstSince };
	const taken: TakenAsk = { said, since, at, ...stood, by: "word" };
	const when = now.toISOString();
	const ended = keeps(cause) ? { kept: when } : { over: when };
	const other =
		askedAs === undefined ? {} : { reworded: true as const, askedAs };
	return { asked: said, taken, ...ended, cause, ...other };
}

/** The log entry that says an ask was taken for the one its session took back. */
export const ASKED_AGAIN_ENTRY = "away-ask-asked-again";

/**
 * What {@link ASKED_AGAIN_ENTRY} says: the ask, and the one it was
 * taken for, which its session took back unless its `by` says a word
 * of its person's ended it. Where it says `kept` or `over`, it says
 * what became of an ask a line of its person's was written to.
 */
export interface AskedAgain extends WrittenOutcome {
	/** The line asked now. */
	readonly asked: string;
	/** The line that ended, when it began, when it ended and by whose word. */
	readonly taken: TakenAsk;
	/**
	 * Set where the line that ended gave way to another question its
	 * session asked in its place, with no line of its person's between:
	 * the one asked now is a new asking of the same want, known by a
	 * count of its own. It says what the session asked, not how it was
	 * said: a session reloaded in place holds wants from before a
	 * count could be made anew, and says it under the old one until
	 * it starts again. Counted to learn how often a session changes
	 * what it asks (VV0WMB, 16 December 2026).
	 */
	readonly changed?: true;
	/**
	 * With `changed`, when a line or a pick of its person's, or their
	 * key on an approval of its session's (approval-key.ts), first came
	 * for the ask that gave way, where one had since it rose: the one
	 * asked now is then a new ask, begun as it changed, that rings as
	 * one does and says this time on its row. Left out, nothing of
	 * theirs had come: the row keeps its start and rings nothing, and
	 * each such is an ask changed under its row, silent (VV0WMB, 17
	 * December 2026).
	 */
	readonly changedAfterPersonsWord?: string;
}

/**
 * The log's record that `stood` gave way at `now` to the line `asked`,
 * another question its session said in its place, with when what of
 * its person's first came for it where anything had.
 */
export function changedOf(
	stood: KeptWant,
	asked: string,
	now: Date,
): AskedAgain {
	const { said, since, firstSince, heardAt } = stood;
	const gave = { said, since, at: now.toISOString() };
	return {
		asked,
		taken: firstSince ? { ...gave, firstSince } : gave,
		changed: true,
		...(heardAt ? { changedAfterPersonsWord: heardAt } : {}),
	};
}
