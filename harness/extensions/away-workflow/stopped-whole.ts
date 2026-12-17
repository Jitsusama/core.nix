/**
 * A run pi settles as stopped though its last reply was whole.
 *
 * pi's compact stops the run under way before it compacts, and a
 * compaction asked as a run's last turn ends finds that run still
 * counted as under way: pi then settles it as stopped, with every
 * word of its last reply said. A stopped settle was taken for the
 * person's Escape, and nothing of a stopped run's last reply is
 * judged. On 17 December 2026 a reply ended `Needs you: nothing` a
 * millisecond before such a compaction, and the question it took
 * back stood on its person's list for 15 min 38 s, until they typed
 * to ask what it wanted. A reply closing on an ask or a `Blocked:`
 * at that instant raised no row and was kept nowhere.
 *
 * So a stopped settle whose run ended on a finished reply is judged
 * by that reply, as any settled run is: its ask is said, its
 * `Blocked:` is said, its `Needs you: nothing` takes the question
 * back, and the question a line of theirs was written to is settled.
 * Whatever stopped it, since the reply is what the session said to
 * them: their own Escape in the instant after it was whole raises
 * what it asked. Nothing is sent back, with them here or away, since
 * a run sent back may be one they stopped. A run stopped before its
 * last reply was whole is judged as stopped, as it was.
 *
 * Each judging is said in the session's log, by kind alone, so how
 * often it happens is counted from its first hour.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { hosted } from "../../lib/core/session/index.ts";
import { endingOf, lastLineOf } from "../../lib/internal/session/ending.ts";
import type { KeptKind } from "../../lib/internal/session/kept-wants.ts";
import { type CarryOnMemory, takeBackSaid } from "./carry-on.ts";
import type { HereWants } from "./here.ts";
import {
	type KeepGoingMemory,
	type RunSummary,
	restsQuiet,
	settledAborted,
	type Verdict,
} from "./keep-going.ts";
import type { KeptWants } from "./kept-wants.ts";

/**
 * The log entry left each time a stopped run's whole last reply is
 * judged: its data is a {@link StoppedWhole}.
 */
export const STOPPED_WHOLE_ENTRY = "away-stopped-whole";

/** What judging a stopped run's whole last reply did. */
export interface StoppedWhole {
	/**
	 * `raised` where a question stands that did not, or stands anew;
	 * `said blocked` where a `Blocked:` does; `took back` where one of
	 * the two stood and stands no more; `nothing` where each is as it
	 * was.
	 */
	readonly did: "raised" | "said blocked" | "took back" | "nothing";
	/** Set where its person was away. */
	readonly away?: true;
}

/**
 * Whether pi settled as stopped a run that had ended on a finished
 * reply: its last message the session's own, ended by itself, with
 * words in it.
 */
export function stoppedWhole(event: unknown, ran: RunSummary): boolean {
	const whole = ran.repliedAt !== undefined && lastLineOf(ran.lastText) !== "";
	return settledAborted(event) && !ran.aborted && whole;
}

/**
 * The verdict on a run their absence judges that is left where it
 * ended: one that would be sent back rests instead, on its `Blocked:`
 * where it closed on one, and else quietly, the ask `memory` keeps
 * handed on to be listed. The nudge that was not sent is not counted.
 */
export function leftWhereItEnded(
	verdict: Verdict,
	ran: RunSummary,
	memory: KeepGoingMemory,
): Verdict {
	if (verdict.kind !== "nudge") return verdict;
	memory.nudges -= 1;
	return endingOf(ran.lastText) === "blocked"
		? { kind: "rest", why: "blocked" }
		: restsQuiet(memory);
}

/** What a judge of stopped runs reads and writes through. */
export interface StopJudgeBy {
	readonly pi: Pick<ExtensionAPI, "appendEntry">;
	readonly here: Pick<HereWants, "passed" | "settled" | "unjudged">;
	readonly wanting: Pick<KeptWants, "standing" | "takeBack">;
	readonly carrying: CarryOnMemory;
	/** Judge what earlier replies of `ran` ended on, sending nothing back. */
	earlier(ctx: ExtensionContext, ran: RunSummary, weigh: false): unknown;
}

/** Judges a run that settled as stopped. */
export interface StopJudge {
	/**
	 * With its person here: a run stopped short is judged as stopped,
	 * its earlier replies' asks alone said; one `whole` is judged by
	 * its last reply too.
	 */
	here(ctx: ExtensionContext, ran: RunSummary, whole: boolean): void;
	/**
	 * With its person away, around `judge`, which judges a whole run
	 * left where it ended: says in the log what that did.
	 */
	away(judge: () => void): void;
}

/** A judge of stopped runs, over one session's wants. */
export function stopJudge(by: StopJudgeBy): StopJudge {
	const { pi, here, wanting } = by;
	const one = (kind: KeptKind) => {
		const kept = wanting.standing(kind);
		return kept === undefined ? undefined : `${kept.since} ${kept.said}`;
	};
	const stands = () => ({ question: one("question"), blocked: one("blocked") });
	type Stood = ReturnType<typeof stands>;
	/** What a judging did, by what stood `before` it and stands `now`. */
	const didBy = (before: Stood, now: Stood): StoppedWhole["did"] => {
		const came = (kind: KeptKind) =>
			now[kind] !== undefined && now[kind] !== before[kind];
		const went = (kind: KeptKind) =>
			before[kind] !== undefined && now[kind] === undefined;
		if (came("question")) return "raised";
		if (came("blocked")) return "said blocked";
		return went("question") || went("blocked") ? "took back" : "nothing";
	};
	const say = (before: Stood, away: boolean) => {
		const did = didBy(before, stands());
		const entry: StoppedWhole = { did, ...(away ? { away: true } : {}) };
		pi.appendEntry(STOPPED_WHOLE_ENTRY, entry);
	};
	return {
		here(ctx, ran, whole) {
			const before = stands();
			if (whole) takeBackSaid(pi, ran.lastText, wanting, by.carrying);
			by.earlier(ctx, ran, false);
			if (!whole) {
				here.passed();
				return;
			}
			if (ctx.hasUI || hosted()) here.settled(ctx, ran);
			else here.unjudged(ran);
			say(before, false);
		},
		away(judge) {
			const before = stands();
			judge();
			say(before, true);
		},
	};
}
