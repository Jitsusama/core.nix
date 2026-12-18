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
 * what it asked, and while they are away that Escape is their return
 * first. Nothing is sent back, with them here or away, since a run
 * sent back may be one they stopped: while they are away a run
 * stopped from outside its window is left where it ended, and the
 * log says where that kept a send-back unsent. A run stopped before
 * its last reply was whole is judged as stopped, as it was.
 *
 * A line of theirs taken up after that reply, the run stopped before
 * any word answered it, leaves the reply whole all the same: read as
 * stopped, an ask it closed on would be said to nobody, which is the
 * worse of the two wrongs.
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
import { endsHere } from "./asks-stand.ts";
import type { CarryOnMemory } from "./carry-on.ts";
import type { HereWants } from "./here.ts";
import {
	type Absence,
	afterRun,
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
	/**
	 * Set where their absence would have sent the run back to work,
	 * and it was left where it ended.
	 */
	readonly unsent?: true;
}

/**
 * Whether pi settled as stopped a run that had ended on a finished
 * reply: the last the session said ended by itself, with words in
 * it.
 */
export function stoppedWhole(event: unknown, ran: RunSummary): boolean {
	const whole = ran.repliedAt !== undefined && lastLineOf(ran.lastText) !== "";
	return settledAborted(event) && whole;
}

/**
 * The verdict on a run their absence judges that is left where it
 * ended, and whether that kept a send-back unsent: as {@link afterRun}
 * says, but for a run it would send back, which rests instead, on its
 * `Blocked:` where it closed on one, and else quietly, the ask
 * `memory` keeps handed on to be listed. What is counted or
 * remembered only for a send-back is as it was before the run, since
 * none was said: the nudges, the idle runs, and the one challenge a
 * premature `Done:` or an unwoken `Blocked:` gets.
 */
function afterLeft(
	ran: RunSummary,
	absence: Absence,
	memory: KeepGoingMemory,
): { verdict: Verdict; unsent: boolean } {
	const { nudges, idleRuns, doneChallenged, blockedChallenged } = memory;
	const verdict = afterRun(ran, absence, memory);
	if (verdict.kind !== "nudge") return { verdict, unsent: false };
	Object.assign(memory, {
		nudges,
		idleRuns,
		doneChallenged,
		blockedChallenged,
	});
	const blocked = endingOf(ran.lastText) === "blocked";
	const rests: Verdict = { kind: "rest", why: "blocked" };
	return { verdict: blocked ? rests : restsQuiet(memory), unsent: true };
}

/** What a judge of stopped runs reads and writes through. */
interface StopJudgeBy {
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
	 * With its person away, a whole run `ran` stopped from outside its
	 * window: `judge` judges it as their absence does, told whether it
	 * answers a line of theirs, and the log says what that did.
	 */
	away(ran: RunSummary, judge: (answers: boolean) => void): void;
	/**
	 * The verdict on the run {@link StopJudge.away} is judging, which
	 * is left where it ended: as `afterRun`, sending nothing back.
	 */
	left(ran: RunSummary, absence: Absence, memory: KeepGoingMemory): Verdict;
}

/** A judge of stopped runs, over one session's wants. */
export function stopJudge(by: StopJudgeBy): StopJudge {
	const { pi, here, wanting } = by;
	// A reply kept to be read is no ask of the session's: it counts as none.
	const one = (kind: KeptKind) => {
		const kept = wanting.standing(kind);
		const asks = kept !== undefined && kept.answered !== true;
		return asks ? `${kept.since} ${kept.said}` : undefined;
	};
	/** Whether the run being judged away had a send-back kept unsent. */
	let unsent = false;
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
		const entry: StoppedWhole = {
			did: didBy(before, stands()),
			...(away ? { away: true } : {}),
			...(unsent ? { unsent: true } : {}),
		};
		unsent = false;
		pi.appendEntry(STOPPED_WHOLE_ENTRY, entry);
	};
	return {
		here(ctx, ran, whole) {
			const before = stands();
			if (whole) endsHere(pi, ran.lastText, wanting, by.carrying);
			by.earlier(ctx, ran, false);
			if (!whole) {
				here.passed();
				return;
			}
			if (ctx.hasUI || hosted()) here.settled(ctx, ran);
			else here.unjudged(ran);
			say(before, false);
		},
		away(ran, judge) {
			const before = stands();
			// Judged by its reply, which settles what a line of theirs marked.
			judge(here.passed(undefined, ran, false));
			say(before, true);
		},
		left(ran, absence, memory) {
			const left = afterLeft(ran, absence, memory);
			unsent = left.unsent;
			return left.verdict;
		},
	};
}
