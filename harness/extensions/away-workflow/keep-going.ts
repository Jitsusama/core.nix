/**
 * Whether an unattended run has really finished, and what to tell it
 * when it has not.
 *
 * Once the person has said they are away, a run may end in three ways
 * only: its last line starts `Done:` (the goal is met), `Blocked:`
 * (everything left needs the person) or `Waiting:` (everything left
 * waits on a peer, a job, a merge or a machine, and nothing on the
 * person). A time is waited on only as the bound of such a wait, or
 * where the person passed it in: until 16 December a run could rest on
 * a time alone, and cells chose a day, named it and stopped. Any other
 * ending (a summary, a question, an error) is answered with the goal
 * again.
 *
 * The bounds are what stop this becoming a machine that spends all
 * night. A run that makes no tool calls at all is idle, and three idle
 * runs in a row stop the nudging; so do fifty nudges in one absence,
 * however busy the runs. A stop is said, not silent, so the person can
 * see in the morning why the work rested.
 *
 * A `Blocked:` or `Waiting:` run rests only once something will wake
 * it when what it waits on happens: a background job or watched check of its own, a
 * question of its own awaiting an answer, a hold it waits on, a call
 * held for the person, or a Needs You item it filed. Nothing wakes a
 * session for a pull request merging, main going green or a time, and
 * from 8 to 10 November 20 runs that rested blocked with nothing of
 * their own out sat half an hour or more, 124 hours in all. So a
 * resting run with nothing out is sent back once per line, naming the
 * ways to be woken; said again unchanged, the line rests, so a wait no
 * waker fits is not sent back every run.
 *
 * A reply that ends `Needs you:` is an unmarked ending here, and its
 * ask reaches nobody. Until 17 December 2026 nothing said so: the
 * send-back named no ask, and a session sent back no more rested on
 * an ask no list held. So the ask is kept ({@link KeepGoingMemory})
 * until a reply ends it, named in each send-back, and handed on in
 * the verdict once the session rests on it, to be listed (here.ts).
 * A start of the session takes it up from the log (forgotten-ask.ts).
 *
 * A run no line of the person's began, settling while a `Blocked:`
 * of the session's stands for them, rests on that block where it
 * leaves it standing (block-stands.ts): it is not sent back for
 * ending unmarked, or on a `Done:` or `Waiting:` that says nothing
 * of the block. One that asks them something is sent back as any is.
 * A question of the session's that stands through such a run rests
 * nothing: the run is judged as any is, and what is sent back names
 * the question (question-stands.ts).
 */

import type { PlanProgress } from "../../lib/internal/away/state.ts";
import {
	type Ending,
	endingOf,
	lastLineOf,
} from "../../lib/internal/session/ending.ts";
import { askIn, needsNothing } from "./asking.ts";
import { blockStandsText, stoodThrough } from "./block-stands.ts";
import { askedThrough, questionStandsText } from "./question-stands.ts";
import { absentAskText, restsAskingText } from "./settle-first.ts";

/** Idle runs in a row before the nudging stops. */
export const MAX_IDLE_RUNS = 3;

/** Nudges in one absence before the nudging stops regardless. */
export const MAX_NUDGES = 50;

/**
 * A reply that ended on an ask, with another reply after it before
 * the session settled: the ask stands though the last text judged
 * says nothing of it.
 */
export interface EarlierAsk {
	/** That reply's text, whole. */
	readonly lastText: string;
	/** When that reply ended, in milliseconds. */
	readonly endedAt: number;
	/**
	 * Set where it was written in an absence that ended before its
	 * session rested on it: it is judged as their return's.
	 */
	readonly absent?: true;
}

/** What one run, from prompt to settling, did. */
export interface RunSummary {
	/** The text of the last assistant message. */
	readonly lastText: string;
	/** Tool calls made across the run. */
	readonly toolCalls: number;
	/**
	 * How many of those may have changed something: every call but one
	 * to a tool that only reads ({@link READS}). Unsaid where nobody
	 * counted, which is read as some.
	 */
	readonly changes?: number;
	/** Whether its last assistant message was stopped by the person. */
	readonly aborted: boolean;
	/**
	 * When its last assistant message ended, in milliseconds, where
	 * that message is a reply that ended by itself: one that stopped
	 * to call no tool and was not cut short.
	 */
	readonly repliedAt?: number;
	/**
	 * The newest reply before its last that ended on an ask, where no
	 * reply since took that ask back or asked anew.
	 */
	readonly earlierAsk?: EarlierAsk;
	/**
	 * Whether a reply before its last took back, or asked in the place
	 * of, whatever ask stood before this run began.
	 */
	readonly askCleared?: boolean;
	/**
	 * The newest reply before its last that ended `Blocked:`, where no
	 * reply since ended `Done:`, `Waiting:` or on another `Blocked:`.
	 */
	readonly earlierBlocked?: EarlierAsk;
	/** As {@link RunSummary.askCleared}, of a `Blocked:` that stood. */
	readonly blockedCleared?: boolean;
}

/** A run in which nothing was said or done. */
export const NOTHING_RUN: RunSummary = {
	lastText: "",
	toolCalls: 0,
	changes: 0,
	aborted: false,
};

/**
 * The tools a call to which changes nothing a question could rest
 * on: every act of theirs reads, or says where the session is on its
 * own strip. Any other call may have, a shell command, a tool with
 * one act that writes and a tool nobody listed among them: a
 * question kept quiet rests on the run having changed nothing, and a
 * new choice left unrung costs its person more than a bell for
 * nothing.
 */
const READS: ReadonlySet<string> = new Set([
	"read",
	"grep",
	"find",
	"ls",
	"web_search",
	"web_read",
	"result_query",
	"review_see",
	"session_recall",
	"memory_recall",
	"mesh_read",
	"mesh_recall",
	"mesh_groups",
	"tool_search",
	"standing",
]);

/** The absence the decision is made in. */
export interface Absence {
	readonly since: string;
	readonly goal?: string;
	readonly held: number;
	readonly progress?: PlanProgress;
	/**
	 * What will wake the session when what it waits on happens, each in a
	 * phrase. Left out when nobody asked, and then a resting run rests.
	 */
	readonly wakers?: readonly string[];
	/**
	 * The `Blocked:` line that stands for the person as the run
	 * settles, where no line of theirs began the run: a reply to a peer
	 * or to background work, which is no word on the block.
	 */
	readonly block?: string;
	/**
	 * The line of the question the session asked them that stands as
	 * the run settles, where no line of theirs began the run.
	 */
	readonly question?: string;
}

/** What the nudger remembers between runs of one absence. */
export interface KeepGoingMemory {
	absence?: string;
	idleRuns: number;
	nudges: number;
	/** The plan a premature `Done:` was already sent back for. */
	doneChallenged?: string;
	/** The resting line last sent back for having nothing to wake it. */
	blockedChallenged?: string;
	/** Set once the nudging has stopped for this absence. */
	stopped: boolean;
	/**
	 * The ask a reply of this absence ended on, which an absence lists
	 * nowhere: kept until a reply ends it, or the session rests on it
	 * and it is handed on to be listed.
	 */
	ask?: EarlierAsk;
}

/**
 * What to do at the end of a run. Its `ask` is one a reply ended on
 * that the absence lists nowhere: with a `nudge`, the ask this run
 * made, which the text names; with a `stop` or `quiet`, the one the
 * session now rests on, to be listed.
 */
export type Verdict =
	| {
			readonly kind: "nudge";
			readonly text: string;
			readonly ask?: EarlierAsk;
	  }
	| { readonly kind: "rest"; readonly why: Ending | "block stands" }
	| {
			readonly kind: "stop";
			readonly note: string;
			readonly ask?: EarlierAsk;
	  }
	| { readonly kind: "quiet"; readonly ask?: EarlierAsk };

/** A nudger that has seen nothing yet. */
export function freshMemory(): KeepGoingMemory {
	return { idleRuns: 0, nudges: 0, stopped: false };
}

function goalLine(absence: Absence): string {
	return absence.goal
		? `The user is away and asked you to keep working until this is done: ${absence.goal}`
		: "The user is away and asked you to keep working.";
}

function progressLine(progress: PlanProgress | undefined): string {
	if (!progress) return "";
	const next = progress.next ? ` Next: ${progress.next}` : "";
	return `${progress.document}: ${progress.done} of ${progress.total} items done.${next}`;
}

function heldLine(held: number): string {
	if (held === 0) return "";
	return `${held} ${held === 1 ? "call is" : "calls are"} held for their return; carry on with work that does not need ${held === 1 ? "it" : "them"}.`;
}

/** What is out, nothing of which will wake the session. */
const NOTHING_OUT =
	"nothing is set to wake this session when what it waits on happens: no background job, watched check, question awaiting an answer, hold, held call or Needs You item of its own is out, and nothing else wakes it for a pull request merging, main going green or a time.";

/** The ways to set a waker up that need nobody but a peer. */
const SET_ONE_UP =
	"a background poll of what you wait on (a loop checking a PR's state or main's head, or the clock only for a time the user passed in, run with background: true), so its end wakes you; a question to the peer whose work you wait on, so its answer does";

/** Why a run that rests on something was sent back: nothing will wake it. */
function nothingWakes(label: "Blocked:" | "Waiting:"): string {
	if (label === "Waiting:")
		return `You ended with Waiting:, but ${NOTHING_OUT} Before resting, set one up: ${SET_ONE_UP}. Or take the plan's next item. Until one is set, a Waiting: line does not end the run; if what is left needs the user after all, end with Blocked: naming it.`;
	return `You ended with Blocked:, but ${NOTHING_OUT} Before resting, set one up: ${SET_ONE_UP}; or a Needs You item (mesh_wait) for what only the user can do. Or take the plan's next item. If none fits, end with the same Blocked: line and the run rests.`;
}

/** What a nudge opens with: why this ending did not end the run. */
function openingFor(
	ending: Ending | undefined,
	progress: PlanProgress | undefined,
	open: number,
): string {
	if (ending === "blocked") return nothingWakes("Blocked:");
	if (ending === "waiting") return nothingWakes("Waiting:");
	if (ending === "done" && progress) {
		return `You ended with Done:, but ${progress.document} still has ${open} open ${open === 1 ? "item" : "items"}. Finish them, or say why they are out of scope, then end with Done: again.`;
	}
	return "Your last reply did not end with a `Done:`, `Blocked:` or `Waiting:` line, so the run is not over. Carry on.";
}

/**
 * Keep in `memory` the ask a reply of `run` ended on: its last
 * reply's, else an earlier one's that is still to be judged. A run
 * that ends `Done:`, `Waiting:`, `Blocked:` or `Needs you: nothing`,
 * or that took the ask back on its way, ends what was kept, and any
 * other run leaves it. Answers the ask this run made, where it did.
 */
function keepAsk(
	run: RunSummary,
	memory: KeepGoingMemory,
): EarlierAsk | undefined {
	const lastText = run.lastText;
	const own =
		askIn(lastText) === undefined
			? undefined
			: { lastText, endedAt: run.repliedAt ?? Date.now() };
	const ask = own ?? earlierAskOf(run);
	const over =
		endingOf(lastText) !== undefined ||
		needsNothing(lastText) ||
		run.askCleared === true;
	if (ask !== undefined) memory.ask = ask;
	else if (over) memory.ask = undefined;
	return ask;
}

/**
 * The ask `memory` keeps, handed on to be listed as the session comes
 * to rest on it: kept no longer.
 */
function askKept(memory: KeepGoingMemory): EarlierAsk | undefined {
	const ask = memory.ask;
	memory.ask = undefined;
	return ask;
}

/** A verdict's `ask`, where there is one. */
function asking(ask: EarlierAsk | undefined): { ask?: EarlierAsk } {
	return ask === undefined ? {} : { ask };
}

/**
 * The verdict on a session that is sent back no more, or whose
 * absence ends: nothing is sent back, and the ask `memory` keeps is
 * handed on, to be listed where the session rests on it.
 */
export function restsQuiet(memory: KeepGoingMemory): Verdict {
	return { kind: "quiet", ...asking(askKept(memory)) };
}

const RULE =
	"If a choice is reversible, make it and say what you chose. End a run only with a last line starting `Done:` when the goal is met, `Blocked:` naming what needs the user, or `Waiting:` naming the peer, job, merge or machine everything left waits on when nothing needs the user (a time only as the bound of such a wait, or one the user passed in), once nothing within your reach is left.";

/**
 * Decide what follows a run that settled while the person is away.
 * Updates `memory`.
 */
export function afterRun(
	run: RunSummary,
	absence: Absence,
	memory: KeepGoingMemory,
): Verdict {
	if (memory.absence !== absence.since) {
		Object.assign(memory, freshMemory(), {
			absence: absence.since,
			ask: undefined,
		});
	}
	const ending = endingOf(run.lastText);
	const asked = keepAsk(run, memory);
	// Stopped sends nothing back, yet a Blocked: ask still rests as one,
	// so it reaches the person however the absence went before it. So
	// does an ask the session rests on, which nothing will name to it.
	if (memory.stopped)
		return ending === "blocked"
			? { kind: "rest", why: "blocked" }
			: restsQuiet(memory);
	// A block that stands through the run is what it rests on, whatever
	// it answered: nothing is sent back, and nothing counted against it.
	const stood = stoodThrough(run.lastText, absence.block) !== undefined;
	if (stood && memory.ask === undefined)
		return { kind: "rest", why: "block stands" };

	memory.idleRuns = run.toolCalls === 0 ? memory.idleRuns + 1 : 0;
	if (ending === "blocked" || ending === "waiting") {
		const line = lastLineOf(run.lastText);
		// A Blocked: line said again rests, since it reaches the person. A
		// Waiting: line reaches nobody, so it never rests without a waker,
		// or it would rest unseen for good: the idle and nudge bounds end
		// it instead, with the quiet note that it rests.
		const challenged =
			ending === "blocked" && memory.blockedChallenged === line;
		if (absence.wakers === undefined || absence.wakers.length > 0 || challenged)
			return { kind: "rest", why: ending };
		// Only a Blocked: line is remembered, so a Waiting: between two of
		// the same ask never costs the ask its rest.
		if (ending === "blocked") memory.blockedChallenged = line;
	}

	const { progress } = absence;
	const open = progress ? progress.total - progress.done : 0;
	if (ending === "done") {
		if (!progress || open <= 0 || memory.doneChallenged === progress.document)
			return { kind: "rest", why: "done" };
		memory.doneChallenged = progress.document;
	}

	// The session rests from here on: an ask it rests on opens the
	// note, which their notice shows, and is handed on to be listed.
	const line = memory.ask && askIn(memory.ask.lastText);
	const rests = line === undefined ? "" : `${restsAskingText(line)} `;
	if (memory.idleRuns >= MAX_IDLE_RUNS) {
		memory.stopped = true;
		return {
			kind: "stop",
			...asking(askKept(memory)),
			note: `${rests}Away mode stopped sending the run back to work: its last ${MAX_IDLE_RUNS} runs made no tool calls. Calls held so far stay held for the user.`,
		};
	}
	if (memory.nudges >= MAX_NUDGES) {
		memory.stopped = true;
		return {
			kind: "stop",
			...asking(askKept(memory)),
			note: `${rests}Away mode stopped sending the run back to work after ${MAX_NUDGES} nudges in this absence. Calls held so far stay held for the user.`,
		};
	}
	memory.nudges += 1;

	const opening = openingFor(ending, progress, open);
	const lastChance =
		memory.idleRuns === MAX_IDLE_RUNS - 1
			? "Your last runs made no tool calls; one more and away mode stops sending you back until the user returns."
			: "";
	return {
		kind: "nudge",
		...asking(asked),
		text: [
			goalLine(absence),
			progressLine(progress),
			heldLine(absence.held),
			// An ask no list holds is named, each time it is sent back.
			line === undefined
				? ""
				: absentAskText(line, askIn(run.lastText) === undefined),
			stood && absence.block ? blockStandsText(absence.block) : "",
			absence.question && askedThrough(run.lastText, absence.question)
				? questionStandsText(absence.question)
				: "",
			opening,
			RULE,
			lastChance,
		]
			.filter(Boolean)
			.join("\n"),
	};
}

/**
 * When an assistant message ended: when its request started and how
 * long it ran, as pi says both, else `now`. One that says no length,
 * as an older pi's does, ended no sooner than it started, and a line
 * its person wrote while it ran is then taken as written after it.
 */
function endOf(message: object, now: number): number {
	const began = "timestamp" in message ? message.timestamp : undefined;
	const ran = "durationMs" in message ? message.durationMs : undefined;
	if (typeof began !== "number") return now;
	return began + (typeof ran === "number" ? ran : 0);
}

/** What one assistant message did, or nothing where `message` is none. */
function said(message: unknown, now: number): RunSummary | undefined {
	if (
		typeof message !== "object" ||
		message === null ||
		!("role" in message) ||
		message.role !== "assistant" ||
		!("content" in message) ||
		!Array.isArray(message.content)
	)
		return undefined;
	let toolCalls = 0;
	let changes = 0;
	const texts: string[] = [];
	for (const part of message.content) {
		if (typeof part !== "object" || part === null || !("type" in part))
			continue;
		if (part.type === "toolCall") {
			toolCalls += 1;
			const reads = "name" in part && READS.has(String(part.name));
			if (!reads) changes += 1;
		}
		if (part.type === "text" && "text" in part && typeof part.text === "string")
			texts.push(part.text);
	}
	const stopped = "stopReason" in message ? message.stopReason : undefined;
	// Only a reply that stopped by itself ended: words before a tool
	// call, or cut short by a stop or an error, are no reply's end.
	const ended = stopped === undefined || stopped === "stop";
	return {
		lastText: texts.join("\n"),
		toolCalls,
		changes,
		aborted: stopped === "aborted",
		...(ended ? { repliedAt: endOf(message, now) } : {}),
	};
}

/**
 * What a run did, read from the messages pi hands `agent_end` at
 * `now`. A message that waited while a reply was written is taken up
 * in the same run, so one run can hold several replies: each is
 * counted as a run's end is ({@link combine}), after what the runs
 * `before` it in the same settling did. Messages in which nothing was
 * said leave no last text, as a run that said nothing does, but for
 * those after a reply that ended, which stays the last.
 */
export function summarize(
	messages: readonly unknown[],
	now = Date.now(),
	before?: RunSummary,
): RunSummary {
	let run = before;
	let spoke = false;
	for (const message of messages) {
		const one = said(message, now);
		if (one === undefined) continue;
		run = run === undefined ? one : combine(run, one);
		spoke = true;
	}
	if (spoke && run !== undefined) return run;
	return before === undefined ? NOTHING_RUN : combine(before, NOTHING_RUN);
}

/**
 * The ask that stands once another reply follows `run`'s last, and
 * whether that leaves none of what stood before `run`: the one that
 * last reply ended on; none where it ended saying nothing is left for
 * its person, as `Done:`, `Waiting:` and `Needs you: nothing` do; and
 * else the one that stood before it.
 */
function askAfter(run: RunSummary): { ask?: EarlierAsk; cleared: boolean } {
	const { lastText, repliedAt: endedAt } = run;
	const kept = { ask: run.earlierAsk, cleared: run.askCleared === true };
	if (endedAt === undefined) return kept;
	if (askIn(lastText) !== undefined)
		return { ask: { lastText, endedAt }, cleared: true };
	const ending = endingOf(lastText);
	const nothingLeft = ending === "done" || ending === "waiting";
	return nothingLeft || needsNothing(lastText) ? { cleared: true } : kept;
}

/**
 * As {@link askAfter}, of a `Blocked:`: the one `run`'s last reply
 * ended on; none where it ended `Done:` or `Waiting:`, which say
 * nothing is left for its person; and else the one before it, which
 * no ask and no `Needs you: nothing` ends.
 */
function blockedAfter(run: RunSummary): { ask?: EarlierAsk; cleared: boolean } {
	const { lastText, repliedAt: endedAt } = run;
	const ending = endedAt === undefined ? undefined : endingOf(lastText);
	if (endedAt !== undefined && ending === "blocked")
		return { ask: { lastText, endedAt }, cleared: true };
	if (ending !== undefined) return { cleared: true };
	return { ask: run.earlierBlocked, cleared: run.blockedCleared === true };
}

/**
 * Two runs' worth, as one: a run can end more than once before it
 * settles. The ask `earlier` left standing is kept beside `later`'s
 * last text, which is all that was judged before 17 December 2026: a
 * reply that ended `Needs you:` with a reply to a peer after it was
 * read by nothing. Not where a reply of `later` before its last took
 * that ask back or asked anew. A `Blocked:` is kept the same way.
 *
 * An end in which nothing was said is no reply: where `earlier` ended
 * on a reply and `later` said no words and was not stopped, as a
 * continuation that never ran or failed, that reply stays the run's
 * last and only what was done since is added. Before 18 December 2026
 * the empty end was judged in its place, so a reply that answered a
 * line of its person's settled nothing.
 */
export function combine(earlier: RunSummary, later: RunSummary): RunSummary {
	const counted = earlier.changes !== undefined && later.changes !== undefined;
	const wordless = !later.aborted && later.lastText.trim() === "";
	if (wordless && earlier.repliedAt !== undefined) {
		const { changes: _, ...replied } = earlier;
		return {
			...replied,
			toolCalls: earlier.toolCalls + later.toolCalls,
			...(counted ? { changes: earlier.changes + later.changes } : {}),
		};
	}
	const before = askAfter(earlier);
	const carried = later.askCleared === true ? undefined : before.ask;
	const earlierAsk = later.earlierAsk ?? carried;
	const askCleared = later.askCleared === true || before.cleared;
	const block = blockedAfter(earlier);
	const blockedCleared = later.blockedCleared === true || block.cleared;
	const earlierBlocked =
		later.earlierBlocked ?? (later.blockedCleared ? undefined : block.ask);
	return {
		lastText: later.lastText,
		toolCalls: earlier.toolCalls + later.toolCalls,
		...(counted ? { changes: earlier.changes + later.changes } : {}),
		aborted: later.aborted,
		...(later.repliedAt === undefined ? {} : { repliedAt: later.repliedAt }),
		...(earlierAsk === undefined ? {} : { earlierAsk }),
		...(askCleared ? { askCleared } : {}),
		...(earlierBlocked === undefined ? {} : { earlierBlocked }),
		...(blockedCleared ? { blockedCleared } : {}),
	};
}

/**
 * The ask of an earlier reply that is still to be judged as `run`
 * settles: nothing where its last reply governs, by ending on an ask,
 * on `Done:`, `Waiting:` or `Blocked:`, or on `Needs you: nothing`.
 */
export function earlierAskOf(run: RunSummary): EarlierAsk | undefined {
	const last = run.lastText;
	const governs =
		endingOf(last) !== undefined ||
		askIn(last) !== undefined ||
		needsNothing(last);
	return governs ? undefined : run.earlierAsk;
}

/**
 * The `Blocked:` of an earlier reply that is still to be said as
 * `run` settles: nothing where its last reply ends `Done:` or
 * `Waiting:`, which end it, or `Blocked:`, which stands in its place.
 */
export function earlierBlockedOf(run: RunSummary): EarlierAsk | undefined {
	return endingOf(run.lastText) === undefined ? run.earlierBlocked : undefined;
}

/**
 * Whether pi says the run was aborted. Its settled event carries the
 * flag from pi 1.1; older versions do not, which is why the run's own
 * last message is read as well.
 */
export function settledAborted(event: unknown): boolean {
	return (
		typeof event === "object" &&
		event !== null &&
		"aborted" in event &&
		event.aborted === true
	);
}
