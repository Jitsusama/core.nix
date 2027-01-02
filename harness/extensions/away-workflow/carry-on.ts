/**
 * Whether a session the person is at, but not answering, should carry
 * on with its plan.
 *
 * Away mode covers the person who said they were leaving. This covers
 * the one who did not: a run stops short, and nobody types. Before
 * this, the session sat there until the person came back and said
 * "keep going", which they did about 150 times between 12 and 21
 * October 2026. Now, after a quiet stretch, the session takes the
 * plan's next item, or what its run said comes next. When its run ended by asking the person something,
 * on a `Needs you:` line, the question stands, the person is reached
 * at the desktop once, and the session carries on with what does not
 * need the answer. A reply that merely ended on a question asked
 * nothing (asking.ts): it is carried on as any other.
 *
 * The gate is a run that was working (it made tool calls) when it
 * stopped short, with a plan in build still open, since that is the
 * person's agreement to implement, or with no plan open at all. On
 * 31 December a session whose plan had every item ticked ended a run
 * "Next, I'll have a fresh reviewer judge the whole app" at 05:44 and
 * sat until its person typed "continue" at 13:30: a plan with nothing
 * open, or none, let it stop short with nobody to carry it on. Only
 * its own ending (`Done:`, `Blocked:`, `Waiting:`) rests it now.
 *
 * A reply that only talked, such as "holding" after the person said
 * to wait, is never carried on, and the carry-on itself tells the
 * model to rest if the person asked it to stop. The bound is away
 * mode's: fifty carry-ons in one quiet stretch. Anything the person
 * types starts the count again.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import type { Notice } from "../../lib/internal/away/notify.ts";
import type { PlanProgress } from "../../lib/internal/away/state.ts";
import { endingOf } from "../../lib/internal/session/ending.ts";
import { askIn, needsNothing, saysAskOver } from "./asking.ts";
import { MAX_NUDGES, type RunSummary } from "./keep-going.ts";
import { withdrawNotices } from "./notices.ts";

/**
 * How long a run's end goes unanswered before the session carries on.
 *
 * Long enough to read what the run said and reply, short enough that a
 * person who stepped away comes back to work done rather than waiting.
 */
export const QUIET_MS = 10 * 60_000;

/** What carrying on remembers within one quiet stretch. */
export interface CarryOnMemory {
	/** Carry-ons sent since the person last typed. */
	carried: number;
	/** Whether the person was reached about a question this stretch. */
	askedSaid: boolean;
}

/** Nothing carried on yet: the person has just typed. */
export function freshCarryOn(): CarryOnMemory {
	return { carried: 0, askedSaid: false };
}

/** A reply's last line with anything on it, trimmed. */
export function lastLine(text: string): string | undefined {
	return text
		.split("\n")
		.map((line) => line.trim())
		.filter((line) => line.length > 0)
		.at(-1);
}

/**
 * Whether a reply ends by asking the person something (asking.ts), as
 * its `Needs you:` line does: not one that merely ends on a question,
 * nor one ending on a `Done:` or `Waiting:` line, which say nothing is
 * left for the person. On 2 December a room session's
 * "Waiting: Thu 09:00 ... or wait behind A, B and C?" sat on Joel's Needs
 * You as a question to him, from a session he had no window on.
 */
export function endsAsking(text: string): boolean {
	return askIn(text) !== undefined;
}

/**
 * The log entry left when a last line `Needs you: nothing` takes a
 * standing question back, since nothing else says why a row went from
 * its person's list: its data is a {@link TakenBack}.
 */
export const TAKEN_BACK_ENTRY = "away-ask-taken-back";

/** The question a `Needs you: nothing` line took back, and that line. */
export interface TakenBack {
	/** The question's one line, as it was listed. */
	readonly asked: string;
	/** The reply's last line, with any reason it gave. */
	readonly by: string;
}

/** The wants a take-back reads and takes from. */
export interface TakesBack {
	/**
	 * This session says nothing is left for its person, so the question
	 * no longer stands: its own word, not theirs.
	 */
	takeBack(kind: "question"): void;
	/** The question that stands, and whether it is only an unseen answer. */
	standing(
		kind: "question",
	): { readonly said: string; readonly answered?: true } | undefined;
}

/**
 * Take back this owner's question, and the desktop notice that reached
 * the person with it, when a reply ends saying nothing is left for
 * them; a later question in the same stretch reaches them afresh. A
 * session he has no window on never hears him type, and its ask would
 * otherwise stand for good.
 *
 * A last line `Needs you: nothing` says it of a question as `Done:`
 * and `Waiting:` do. On 9 December a seat's question was answered
 * through a peer, it ended its next reply so, and its row stood on his
 * list: only the two away endings took a question back, and a session
 * he is not away from is taught neither. The mark is narrower than the
 * two: it takes back no reply listed as answering him unseen, which is
 * no ask of the session's and which the model cannot know stands, and
 * what it does take back is answered with, for the session's log.
 *
 * Where the question is `held`, as through a run no line of their
 * person's began, away or here (question-stands.ts), `Done:` and
 * `Waiting:` say nothing of it: such a line takes it back only
 * where it says `no longer asked`, which is as narrow as the mark.
 */
export function takeBackOnNothingLeft(
	text: string,
	wanting: TakesBack,
	memory: CarryOnMemory,
	held = false,
): TakenBack | undefined {
	const ending = endingOf(text);
	const ended = !held && (ending === "done" || ending === "waiting");
	const said = needsNothing(text) || (held && saysAskOver(text));
	if (!ended && !said) return undefined;
	const standing = wanting.standing("question");
	if (!ended && standing?.answered === true) return undefined;
	wanting.takeBack("question");
	memory.askedSaid = false;
	void withdrawNotices(["asked"]);
	if (ended || standing === undefined) return undefined;
	return { asked: standing.said, by: lastLine(text) ?? "" };
}

/**
 * As {@link takeBackOnNothingLeft}, saying in the session's log what
 * a `Needs you: nothing` line took back, or a line that says a
 * `held` question is asked no longer.
 */
export function takeBackSaid(
	pi: Pick<ExtensionAPI, "appendEntry">,
	text: string,
	wanting: TakesBack,
	memory: CarryOnMemory,
	held = false,
): void {
	const taken = takeBackOnNothingLeft(text, wanting, memory, held);
	if (taken !== undefined) pi.appendEntry(TAKEN_BACK_ENTRY, taken);
}

/**
 * Whether to wait out a quiet stretch after this run, and carry on at
 * its end.
 */
export function shouldWait(run: RunSummary, memory: CarryOnMemory): boolean {
	if (run.aborted || run.toolCalls === 0) return false;
	if (endingOf(run.lastText)) return false;
	return memory.carried < MAX_NUDGES;
}

/**
 * Whether `progress` names a plan with an item still open, which the
 * session is pointed at when it carries on.
 */
function openPlan(
	progress: PlanProgress | undefined,
): progress is PlanProgress {
	return progress !== undefined && progress.total - progress.done > 0;
}

/** The first line of what the session is told, with or without a plan. */
function opening(progress: PlanProgress | undefined, minutes: number): string {
	if (!openPlan(progress)) {
		return `Nobody has answered for ${minutes} minutes, and your last run ended with no \`Done:\`, \`Blocked:\` or \`Waiting:\` line. Do what you said comes next.`;
	}
	const open = progress.total - progress.done;
	const next = progress.next ? ` Next: ${progress.next}` : "";
	return `Nobody has answered for ${minutes} minutes, and ${progress.document} has ${open} open ${open === 1 ? "item" : "items"}.${next}`;
}

/** What the session is told when the quiet stretch ends. */
export function carryOnText(
	progress: PlanProgress | undefined,
	asked: boolean,
	minutes = QUIET_MS / 60_000,
): string {
	return [
		opening(progress, minutes),
		asked
			? "Your question stands for the user, who has been reached at their desktop. Carry on with what does not need the answer, and make reversible choices yourself, saying what you chose. When nothing else within reach is left and it still needs their answer, end with `Blocked:` naming it: a `Done:` or `Waiting:` line takes the question back, and so does a last line `Needs you: nothing`, so write none of the three while it still needs their answer."
			: "Carry on with it. Make reversible choices yourself and say what you chose.",
		"If the user asked you to stop or wait, do nothing and end with a last line starting `Blocked:` that says so. When nothing within your reach is left, end with `Done:`, `Blocked:` naming what needs the user, or `Waiting:` naming the peer, job, merge or machine it waits on (a time only as the bound of such a wait, or one the user passed in).",
	].join("\n");
}

/**
 * The desktop notice for a question left unanswered, once a stretch.
 * Normal urgency: the session is not stuck, but the person's answer
 * would unblock part of it.
 */
export function askedNotice(
	where: string,
	lastText: string,
	memory: CarryOnMemory,
): Notice | undefined {
	if (memory.askedSaid) return undefined;
	memory.askedSaid = true;
	const question = askIn(lastText) ?? lastLine(lastText);
	return {
		title: `${where} asked you something`,
		body: `${(question ?? "").slice(0, 240)} It carries on with the rest meanwhile.`,
		urgency: "normal",
	};
}
