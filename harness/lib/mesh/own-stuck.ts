/**
 * What a session knows of itself being stuck, weighed into the one
 * word its presence says (presence-stuck.ts).
 *
 * Stuck means the session can't go on by itself. A word said of a
 * session that is working on teaches every reader to pass it by, so
 * each case is held to what the harness can know:
 *
 * - `turn-failed`: a run ended on a model call that failed, and pi has
 *   settled with no try of its own left; never a run its person
 *   stopped. Since the failure, until the next run starts.
 * - `calls-refused`: {@link REFUSED_IN_A_ROW} calls in a row refused
 *   by a guard, with none run between. Since the first of them, until
 *   a call runs or the next run starts.
 * - `call-held`: a call held for its person while they are away, said
 *   only at rest: its last run settled, with nothing of pi's own to
 *   follow it, and no job of its own running, since a cell that had a
 *   call held and carried on is not stuck. Since the hold or the
 *   run's end, whichever came later.
 * - `peer-silent`: a question it put to peers by name, unanswered for
 *   {@link ASK_AGAIN_MS}, said only at rest in the same way. Since
 *   that time passed or the rest began, whichever came later.
 * - `job-late`: a job of its own past the limit it was given, since
 *   that limit. A job given no limit is never late: long work is
 *   honest work.
 * - `step-silent`: a run under way with no sign of it (a step, a word
 *   of the model's, a tool's update) for {@link STEP_SILENT_MS}, and
 *   no panel open for its person, which is a wait on them. Since that
 *   time passed, until the next sign or the run's end.
 *
 * Where more than one holds, the one that has held longest is said,
 * and at a tie the first in the order of the words: the word then
 * stands, unmoved, until what holds the session moves.
 */

import type { JobWait } from "../jobs/waits.ts";
import { ASK_AGAIN_MS } from "./owed.ts";
import { STUCK_WHYS, type StuckWhy } from "./presence-stuck.ts";

/** How long a run goes with no sign before its step is said to be silent. */
export const STEP_SILENT_MS = 15 * 60_000;

/** How many calls a guard refuses in a row before the session says so. */
export const REFUSED_IN_A_ROW = 3;

/** What a run with no tool running waits on. */
const MODEL_CALL = "a model call";

/** A question out past its time, as the account of answers owed names it. */
export interface SilentQuestion {
	/** The question's short id, as a line names it. */
	readonly id: string;
	/** When it was sent, in milliseconds. */
	readonly sent: number;
	readonly waitingOn: readonly string[];
}

/** A call held for the person, as an absence keeps it. */
export interface HeldForPerson {
	readonly id: number;
	readonly title: string;
	/** When it was held, as an ISO string. */
	readonly at: string;
}

/** What stands around a session as its word is weighed. */
export interface StuckAround {
	/** The calls held for its person. */
	readonly held: readonly HeldForPerson[];
	/** The questions it put that are out past their time. */
	readonly silent: readonly SilentQuestion[];
	/** The jobs of its own that run. */
	readonly waits: readonly JobWait[];
	/** Whether a panel is open for its person. */
	readonly panelOpen: boolean;
}

/** A session's stuck word before it is held to its shape. */
export interface StuckWord {
	readonly why: StuckWhy;
	readonly since: number;
	readonly of?: string;
}

/** What follows a session's runs and says whether it is stuck. */
export interface StuckWatch {
	/** A run started. */
	runBegan(now: number): void;
	/** The run started a tool, with what the call is about. */
	stepped(now: number, tool: string, detail?: string): void;
	/** The run asked the model again. */
	thinking(now: number): void;
	/** Any other sign of the run: a word of the model's, a tool's update. */
	sign(now: number): void;
	/**
	 * The model's answer ended, on `failed` where its call failed: the
	 * run's last answer says how the run ended.
	 */
	answered(now: number, failed: { readonly error?: string } | undefined): void;
	/** The run ended; pi may yet try again or carry on by itself. */
	runEnded(now: number): void;
	/**
	 * pi settled after the run, with nothing of its own to follow it:
	 * the session rests from the run's end, `stopped` where its person
	 * stopped it.
	 */
	settled(stopped: boolean): void;
	/** A guard refused a call. */
	refused(now: number, guard: string, title: string): void;
	/**
	 * A call ended: a refused one's own end, or one that ran. True
	 * where calls stood refused, so the word may have moved.
	 */
	callEnded(now: number): boolean;
	/** The word the session says now, or nothing while it is not stuck. */
	word(around: StuckAround, now: number): StuckWord | undefined;
}

/** The earliest of `words`, the first in the words' order at a tie. */
function longestHeld(words: readonly StuckWord[]): StuckWord | undefined {
	const order = (word: StuckWord) => STUCK_WHYS.indexOf(word.why);
	return [...words].sort(
		(one, other) => one.since - other.since || order(one) - order(other),
	)[0];
}

/** The first of `items` by `at`, which is the one standing longest. */
function oldest<T>(
	items: readonly T[],
	at: (item: T) => number,
): T | undefined {
	return [...items].sort((one, other) => at(one) - at(other))[0];
}

/** A watch over a session at rest since `started`, its start. */
export function createStuckWatch(started: number): StuckWatch {
	// Since when it rests; nothing from a run's start until pi settles.
	let rests: number | undefined = started;
	// When the run under way ended, until pi settles or starts another.
	let ended: number | undefined;
	// The run's last sign and the step it is on; nothing between runs.
	let step: { at: number; tool?: string; detail?: string } | undefined;
	// The failed call the run under way ended on, until pi settles.
	let ending: { at: number; error?: string } | undefined;
	let failed: { at: number; error?: string } | undefined;
	// The calls refused in a row, and how many of their ends are to come.
	let row: { at: number; guard: string; title: string }[] = [];
	let ends = 0;
	return {
		runBegan(now) {
			rests = undefined;
			ended = undefined;
			step = { at: now };
			ending = undefined;
			failed = undefined;
			row = [];
			ends = 0;
		},
		stepped(now, tool, detail) {
			if (step) step = { at: now, tool, ...(detail ? { detail } : {}) };
		},
		thinking(now) {
			if (step) step = { at: now };
		},
		sign(now) {
			if (step) step.at = now;
		},
		answered(now, failure) {
			ending = failure && { at: now, ...failure };
		},
		runEnded(now) {
			ended = now;
			step = undefined;
		},
		settled(stopped) {
			if (ended === undefined) return;
			rests = ended;
			ended = undefined;
			if (!stopped) failed = ending;
			ending = undefined;
		},
		refused(now, guard, title) {
			row.push({ at: now, guard, title });
			ends += 1;
		},
		callEnded(now) {
			if (step) step.at = now;
			const stood = row.length > 0;
			if (ends > 0) ends -= 1;
			else row = [];
			return stood;
		},
		word(around, now) {
			const words: StuckWord[] = [];
			if (failed) {
				words.push({
					why: "turn-failed",
					since: failed.at,
					...(failed.error ? { of: failed.error } : {}),
				});
			}
			const first = row[0];
			const newest = row.at(-1);
			if (first && newest && row.length >= REFUSED_IN_A_ROW) {
				words.push({
					why: "calls-refused",
					since: first.at,
					of: `${newest.guard}: ${newest.title}`,
				});
			}
			const resting = around.waits.length === 0 ? rests : undefined;
			const call = oldest(around.held, (one) => Date.parse(one.at));
			if (call && resting !== undefined) {
				const at = Date.parse(call.at);
				words.push({
					why: "call-held",
					since: Math.max(Number.isFinite(at) ? at : resting, resting),
					of: `#${call.id} ${call.title}`,
				});
			}
			const question = oldest(around.silent, (one) => one.sent);
			if (question && resting !== undefined) {
				words.push({
					why: "peer-silent",
					since: Math.max(question.sent + ASK_AGAIN_MS, resting),
					of: `[${question.id}] to ${question.waitingOn.join(", ")}`,
				});
			}
			const limit = (wait: JobWait) => Date.parse(wait.until ?? "");
			const late = oldest(
				around.waits.filter((wait) => limit(wait) <= now),
				limit,
			);
			if (late) {
				words.push({ why: "job-late", since: limit(late), of: late.label });
			}
			if (step && !around.panelOpen && now - step.at >= STEP_SILENT_MS) {
				words.push({
					why: "step-silent",
					since: step.at + STEP_SILENT_MS,
					of:
						step.tool === undefined
							? MODEL_CALL
							: [step.tool, step.detail].filter(Boolean).join(": "),
				});
			}
			return longestHeld(words);
		},
	};
}
