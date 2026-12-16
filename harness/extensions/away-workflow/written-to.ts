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
 * A line of theirs can also be written to an asking that gave way
 * before it arrived (lib/internal/session/askings.ts). To the same
 * ask said again, the session is told that as well. To another ask,
 * or to none, the line answers nothing asked now: the session is told
 * what it was written to, that it is their answer to that ask alone
 * and leave for nothing asked now, and to say so to its person, who
 * otherwise reads their words as taken for the question they see
 * (VV0WMB and XL4N3E, 16 December 2026).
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
import type { Earlier } from "../../lib/internal/session/askings.ts";
import type {
	KeptWant,
	TakenAsk,
} from "../../lib/internal/session/kept-wants.ts";
import { sayWithTurn } from "./told.ts";

/** The message that tells a session its person wrote while its ask stood. */
const WRITTEN_TO_MESSAGE = "away-written-to";

/** What a session is told of a line written `to` an asking that gave way to another ask, or to none. */
function earlierText(ask: string | undefined, to: Earlier): string {
	const stands = ask === undefined ? "" : ": that ask stands as it is";
	const tell =
		"Tell them first, in one sentence, that their line came for an earlier ask and what you did with it.";
	// The asking they wrote to is named only where its line is still
	// held: after a start it is not, nothing shows it another ask, and
	// the session has no earlier ask to take their line as answering.
	if (to.was === undefined) {
		const now =
			ask === undefined
				? "You ask them nothing in its place now"
				: `What you ask them now may not be that ask: "${ask}"`;
		return `Harness note: this line of the user's was written to an earlier ask of yours, whose words this session no longer holds. ${now}. Their line settles nothing you ask now and is leave for nothing${stands}. ${tell}`;
	}
	// Their words may still answer the ask they were written to, and
	// are leave for that alone (KP0L6A, 16 December 2026).
	const take =
		ask === undefined
			? "You ask them nothing now. Take their line as their answer to that earlier ask, where it still has something to act on, and as leave for nothing else."
			: `What you ask them now is another ask: "${ask}". Take their line as their answer to the earlier ask, where that ask still has something to act on; it settles nothing you ask now and is leave for nothing you ask now${stands}.`;
	return `Harness note: this line of the user's was written to an earlier ask of yours: "${to.was}". ${take} ${tell}`;
}

/**
 * What a session is told with a line of theirs that came while `ask`
 * stood, or that was written `to` an asking that gave way.
 */
export function writtenToText(ask: string | undefined, to?: Earlier): string {
	if (ask === undefined || (to !== undefined && to.asking !== "again")) {
		return earlierText(ask, to ?? { asking: "none", kind: "question" });
	}
	const again =
		to === undefined
			? ""
			: " It was written to an earlier asking of this same ask, which you have said again since.";
	return `Harness note: this line of the user's came while your ask to them stands: "${ask}".${again} If their line does not answer it, end your reply on that same \`Needs you:\` line, word for word, with the lines under it: the ask stays on their list as it was and rings nothing. If their line answers it, end without that line, and the ask is read as answered. A different \`Needs you:\` line is a new ask, which ends this one and rings.`;
}

/**
 * Tell the session of `ctx`, where it has one, that a line of its
 * person's came while `ask` stood, or was written `to` an asking that
 * gave way: with that line where the session rests, and alongside
 * the run under way where it does not.
 */
export function tellWritten(
	pi: ExtensionAPI,
	ctx: ExtensionContext | undefined,
	ask: string | undefined,
	to?: Earlier,
): void {
	if (ctx) sayWithTurn(pi, ctx, WRITTEN_TO_MESSAGE, writtenToText(ask, to));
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
 * none where no line of theirs was written to it.
 */
export function outcomeOf(
	wrote: KeptWant,
	cause: KeptCause | OverCause,
	now: Date,
): WrittenRecord | undefined {
	const { said, since, writtenTo: at, firstSince } = wrote;
	if (at === undefined) return undefined;
	const stood = firstSince === undefined ? {} : { firstSince };
	const taken: TakenAsk = { said, since, at, ...stood, by: "word" };
	const when = now.toISOString();
	const ended = keeps(cause) ? { kept: when } : { over: when };
	return { asked: said, taken, ...ended, cause };
}
