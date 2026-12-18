/**
 * A question its person wrote a line to: what the session is told
 * with that line, and what its log says became of the ask.
 *
 * A line of theirs ends no question the session itself asked
 * (here.ts): the reply to that line asks it again by ending on it,
 * and ends it otherwise. The rules a session reads say so,
 * and are read as it starts. On 16 December 2026 a session whose ask
 * its person had written past was told by a peer, in a message, to
 * say its line again; its next replies said only that the choice was
 * still theirs, and the choice was off their list for forty minutes.
 * So the session is told at the moment it matters: with their line,
 * in the turn that answers it, which ask stands and how its reply
 * asks it again or ends it.
 *
 * From the second their line is written to it the ask is said as
 * answered then, and only a reply settles that. On 18 December 2026
 * an ask Joel had answered went back to waiting on him, in place and
 * with no bell, as a compaction cut the run his answer began, which
 * then carried on; a reply that ended on the same ask did the same.
 * So the reply that asks again ends the ask as of their line and
 * raises it anew, once, and a run that ends with no reply changes
 * nothing.
 *
 * What became of each such ask is written to the session's log, so
 * the rule can be weighed afterwards: when the mark came, how long
 * the run their line began took to settle it, how many asks a reply
 * ended that their line had not in truth answered, and how many runs
 * ended with no reply at all.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import type {
	KeptKind,
	KeptWant,
	TakenAsk,
} from "../../lib/internal/session/kept-wants.ts";
import type { KeptStore } from "./kept-wants.ts";
import { sayWithTurn } from "./told.ts";

/** The message that tells a session its person wrote while its ask stood. */
const WRITTEN_TO_MESSAGE = "away-written-to";

/** What a session is told with a line of theirs that came while `ask` stood. */
export function writtenToText(ask: string): string {
	return `Harness note: this line of the user's came while your ask to them stands: "${ask}". From now their list says it answered, and your reply settles that. If their line does not answer it, end your reply on that same \`Needs you:\` line, word for word, with the lines under it: it is put to them once more, saying it asks again, and rings once. If their line answers it, end without that line, and the ask is over. A different \`Needs you:\` line is a new ask, which ends this one and rings.`;
}

/**
 * Tell the session of `ctx`, where it has one, that a line of its
 * person's came while `ask` stood: with that line where the session
 * rests, and alongside the run under way where it does not.
 */
function tellWritten(
	pi: ExtensionAPI,
	ctx: ExtensionContext | undefined,
	ask: string,
): void {
	if (ctx) sayWithTurn(pi, ctx, WRITTEN_TO_MESSAGE, writtenToText(ask));
}

/**
 * What a session's kept wants say to it and to its log of a line
 * written to an ask: `ctx` gives the session as it is now, and
 * `unsaid` whether the want of a kind, as it was last said, lacks
 * the mark of a line written at a time (kept-raised.ts).
 */
export function askLog(
	pi: ExtensionAPI,
	ctx: () => ExtensionContext | undefined,
	unsaid: (kind: KeptKind, at: string) => boolean,
): Pick<KeptStore, "askedAgain" | "written" | "stamped" | "unreplied"> {
	let told = false;
	return {
		// Said in the log, to explain a launcher that stayed quiet for an ask.
		askedAgain: (again) => pi.appendEntry(ASKED_AGAIN_ENTRY, again),
		// Said with their line, in the turn that answers it.
		written: (ask) => tellWritten(pi, ctx(), ask),
		stamped: (stamp) => {
			pi.appendEntry(WRITTEN_ENTRY, stamp);
			if (told || !unsaid(stamp.kind, stamp.at)) return;
			told = true;
			pi.appendEntry(UNSAID_ENTRY, stamp);
		},
		unreplied: (ended) => pi.appendEntry(NO_REPLY_ENTRY, ended),
	};
}

/**
 * How the run a line of their person's began ended with no reply to
 * settle the ask that line was written to: it ended with no words;
 * it was stopped, by them or by the harness's own compaction, which
 * carries it on after; or it ended with its process and the session
 * started again.
 */
export type NoReplyCause = "no words" | "stopped" | "start";

/** An ask as a line of its person's was written to it. */
export interface WrittenStamp {
	/** Which of the session's asks it is. */
	readonly kind: KeptKind;
	/** The ask's line. */
	readonly asked: string;
	/** When the ask began, as an ISO time. */
	readonly since: string;
	/** When it first stood, where that was before `since`. */
	readonly firstSince?: string;
	/** When their line came, as an ISO time: the ask reads answered from then. */
	readonly at: string;
}

/** `wrote` as the line written to it at `at` found it. */
export function stampOf(wrote: KeptWant, at: string): WrittenStamp {
	const { kind, said, since, firstSince } = wrote;
	const stood = firstSince === undefined ? {} : { firstSince };
	return { kind, asked: said, since, ...stood, at };
}

/**
 * The log entry left as a line of its person's is first written to
 * an ask, a {@link WrittenStamp}: counted against what their machine
 * showed from that second.
 */
export const WRITTEN_ENTRY = "away-ask-written-to";

/**
 * The log entry left where an ask was said with the mark of their
 * line and no want the session said bore it, a {@link WrittenStamp},
 * once for each load of the session: its wants were made by a
 * harness from before the mark, or another's ask stands over this
 * one, and their machine goes on reading the ask as waiting.
 */
export const UNSAID_ENTRY = "away-ask-written-unsaid";

/**
 * The log entry left as a run their line began ends with no reply,
 * a {@link NoReply}: the ask stands answered, as it did.
 */
export const NO_REPLY_ENTRY = "away-ask-no-reply";

/** A run that ended with no reply to the line written to an ask. */
export interface NoReply extends WrittenStamp {
	/** When the run ended; for a `start`, when the session started again. */
	readonly ended: string;
	/** How it ended. */
	readonly cause: NoReplyCause;
}

/**
 * How the reply to a line of their person's ended the ask that line
 * was written to: it ended unmarked; on another `Needs you:` line; on
 * `Blocked:`; or saying nothing is left for them (`Done:`, `Waiting:`
 * or `Needs you: nothing`).
 */
export type OverCause = "unmarked" | "other ask" | "blocked" | "nothing left";

/** What became of an ask its person wrote a line to, as its log says it. */
export interface WrittenOutcome {
	/**
	 * When the reply to their line ended on the same ask, as an ISO
	 * time: the ask is raised anew from then, once, saying when it
	 * first stood. `taken.at` beside it is when their line came.
	 * Counted to learn how often an answer of theirs did not answer
	 * (VV0WMB, 16 December 2026).
	 */
	readonly kept?: string;
	/**
	 * When the reply to their line ended, the ask with it, as an ISO
	 * time. Counted to read afterwards how many of the asks a reply
	 * ended so their line had in truth answered.
	 */
	readonly over?: string;
	/** What ended the ask, or `reply` where the reply asked it again. */
	readonly cause?: OverCause | "reply";
	/** Set where the ask is a `Blocked:`; a question says none. */
	readonly kind?: "blocked";
	/**
	 * Set where the reply asked the ask again in other words,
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
 * line a reply asked it again on in other words, where it did.
 */
export function outcomeOf(
	wrote: KeptWant,
	cause: OverCause | "reply",
	now: Date,
	askedAs?: string,
): WrittenRecord | undefined {
	const { said, since, writtenTo: at, firstSince } = wrote;
	if (at === undefined) return undefined;
	const stood = firstSince === undefined ? {} : { firstSince };
	const taken: TakenAsk = { said, since, at, ...stood, by: "word" };
	const when = now.toISOString();
	const ended = cause === "reply" ? { kept: when } : { over: when };
	const other =
		askedAs === undefined ? {} : { reworded: true as const, askedAs };
	const block = wrote.kind === "blocked" ? { kind: wrote.kind } : {};
	return { asked: said, taken, ...ended, cause, ...block, ...other };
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
