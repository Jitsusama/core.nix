/**
 * The judging of an ask a reply ended on before its session settled,
 * and of one a reply ended on in its person's absence.
 *
 * Neither is an ask the last reply of a settling says: one an earlier
 * reply of that settling ended on, the other one an absence kept in
 * memory or a start found in its log (forgotten-ask.ts). Each is
 * judged as a reply that settled then would have been, through what
 * here.ts says of a want ({@link HereWants}), and each is told to the
 * session's log. They stand apart from here.ts, which holds the wants
 * a settled run says: this file holds who is sent back, told or
 * listed before one is said.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { hosted } from "../../lib/core/session/index.ts";
import { rehearsed } from "../../lib/internal/session/rehearsal.ts";
import { askIn } from "./asking.ts";
import { type HereWants, rests } from "./here.ts";
import {
	combine,
	type EarlierAsk,
	earlierAskOf,
	NOTHING_RUN,
	type RunSummary,
	type Verdict,
} from "./keep-going.ts";
import {
	type CarriedAsk,
	carriedAsk,
	EARLIER_ASK_ENTRY,
	sentBackSaid,
	unreadAskText,
} from "./settle-first.ts";

/**
 * An earlier reply's ask, or its `Blocked:`, as it is judged when its
 * session settles.
 */
export interface EarlierAsked extends EarlierAsk {
	/** The line it asks on, or its `Blocked:` line with the mark. */
	readonly asked: string;
	/** Whether that line stood already before it was judged. */
	readonly stood: boolean;
	/**
	 * What the settling it is judged in may have changed, as its run
	 * counts it (keep-going.ts): the replies after it among them,
	 * which errs toward a new ask.
	 */
	readonly changes?: number;
}

/** What judging an earlier reply takes of the session it is judged in. */
export interface EarlierJudge {
	/** Send an ask back to be weighed first, answering whether it went. */
	sendBack(ask: EarlierAsked): boolean;
	/** A run settles: say whether it asks, where it answers a return's send-back. */
	answered?(ran: RunSummary): void;
	/** Say in the session's log what became of one. */
	log(entry: CarriedAsk): void;
}

/** What an ask written in an absence says of itself, beside the log. */
export interface AbsentJudge
	extends Required<Pick<EarlierJudge, "log" | "answered">> {
	/** Tell the session `text`, starting no run. */
	tell(text: string): void;
	/**
	 * Send the session back with `text` to weigh an ask, as a message
	 * that starts a run and waits on no job host; `asked`, where it is
	 * given, is said in the log as an ask that did not reach its person.
	 */
	weigh(text: string, asked?: string): void;
}

/** A session sent back as it starts, to weigh the ask an absence kept. */
const WEIGH_MESSAGE = "away-weigh-kept";

/**
 * What judging an ask says through `pi`: in the session's log, and to
 * the session as a message named `note` that starts no run.
 */
export function askJudge(
	pi: Pick<ExtensionAPI, "appendEntry" | "sendMessage">,
	note: string,
): AbsentJudge {
	// Whether a return's send-back waits on the run that answers it.
	let weighing = false;
	const log = (entry: CarriedAsk) => {
		if (entry.did === "weighed-at-return") weighing = true;
		pi.appendEntry(EARLIER_ASK_ENTRY, rehearsed(entry));
	};
	return {
		log,
		answered: (ran) => {
			const answers = weighing;
			weighing = false;
			const lastText = earlierAskOf(ran)?.lastText ?? ran.lastText;
			const asked = askIn(lastText);
			if (!answers || asked === undefined) return;
			const endedAt = ran.repliedAt ?? Date.now();
			log(carriedAsk({ asked, endedAt, stood: false }, "asked-at-return"));
		},
		tell: (content) =>
			pi.sendMessage(
				{ customType: note, content, display: true },
				{ triggerTurn: false },
			),
		weigh: (content, asked) => {
			if (asked !== undefined) sentBackSaid(pi, asked);
			pi.sendMessage(
				{ customType: WEIGH_MESSAGE, content, display: true },
				{ triggerTurn: true },
			);
		},
	};
}

/** Tell a session nobody reads that its `ask` reached nobody. */
function tellUnread(ask: EarlierAsk, by: AbsentJudge): void {
	const asked = askIn(ask.lastText) ?? "";
	by.log(carriedAsk({ ...ask, asked, stood: false }, "told"));
	by.tell(unreadAskText(asked));
}

/**
 * List the ask a reply ended on while its person was away, as the
 * session rests on it in their absence, sent back no more. As of
 * when its reply ended and unweighed, since the send-backs before it
 * said what is the session's to settle; not where a line of theirs
 * to the session as it asks now came since, which the reply to it
 * settles. A session nobody reads lists nothing, and is told so.
 */
function raiseAbsent(
	here: Pick<HereWants, "earlier" | "earlierBlocked" | "settled">,
	ctx: ExtensionContext,
	ask: EarlierAsk,
	by: AbsentJudge,
): void {
	const run = { ...NOTHING_RUN, earlierAsk: ask };
	if (!ctx.hasUI && !hosted()) tellUnread(ask, by);
	else judgeEarlier(here, ctx, run, { sendBack: () => false, log: by.log });
}

/**
 * Their absence ended with the ask `verdict` hands on still kept,
 * its session not yet at rest on it. Nothing is listed for it then:
 * a row raised as they return would ring for a question hours old
 * (VV0WMB, 17 December 2026). It is judged as an earlier reply's ask
 * is with them here: as the run under way settles, which may yet end
 * it, and by `judge` at once where none is, so it is sent back once
 * to be weighed and reaches them only as the answering run asks it.
 * A session nobody reads is told. Answers `run`, the run under way,
 * holding the ask where it waits for that run.
 */
export function absenceEnded(
	ctx: ExtensionContext,
	verdict: Verdict,
	run: RunSummary,
	judge: (ctx: ExtensionContext, ran: RunSummary) => unknown,
	by: AbsentJudge,
): RunSummary {
	if (verdict.kind !== "quiet" || verdict.ask === undefined) return run;
	const ask: EarlierAsk = { ...verdict.ask, absent: true };
	const kept = { ...NOTHING_RUN, earlierAsk: ask };
	if (!ctx.hasUI && !hosted()) tellUnread(ask, by);
	else if (!rests(ctx)) return combine(kept, run);
	else judge(ctx, kept);
	return run;
}

/**
 * Do what an absence's `verdict` on a run says of an ask: one the
 * send-back names is said in the log, and one the session now rests
 * on is listed ({@link raiseAbsent}).
 */
export function judgeAbsent(
	here: Pick<HereWants, "earlier" | "earlierBlocked" | "settled">,
	ctx: ExtensionContext,
	verdict: Verdict,
	by: AbsentJudge,
): void {
	if (verdict.kind === "rest" || verdict.ask === undefined) return;
	if (verdict.kind !== "nudge") {
		raiseAbsent(here, ctx, verdict.ask, by);
		return;
	}
	const asked = askIn(verdict.ask.lastText) ?? "";
	by.log(carriedAsk({ ...verdict.ask, asked, stood: false }, "away"));
}

/**
 * Judge what earlier replies of the settling `ran` ended on, before
 * its last reply is, in the order they ended: a `Blocked:` is said,
 * and an ask is sent back to be weighed as a first ask is, where
 * `by` takes it, and else said, each as of when its own reply ended
 * and each told to the log. Answers whether an ask was sent back, for
 * which the last reply waits.
 */
export function judgeEarlier(
	here: Pick<HereWants, "earlier" | "earlierBlocked" | "settled">,
	ctx: ExtensionContext,
	ran: RunSummary,
	by: EarlierJudge,
): boolean {
	by.answered?.(ran);
	const block = here.earlierBlocked(ran);
	const ask = here.earlier(ran);
	const says = (one: EarlierAsked) => {
		by.log(carriedAsk(one, "judged"));
		here.settled(ctx, one, one.endedAt);
	};
	const first = ask === undefined || (block?.endedAt ?? 0) <= ask.endedAt;
	if (block !== undefined && first) says(block);
	const back = ask !== undefined && by.sendBack(ask);
	if (ask !== undefined && back) by.log(carriedAsk(ask, "sent-back"));
	else if (ask !== undefined) says(ask);
	if (block !== undefined && !first) says(block);
	return back;
}
