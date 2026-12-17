/**
 * What a run that settled with its person not away says it needs them
 * for, and what takes that back.
 *
 * Three things are said, each a want the launcher lists: a reply that
 * asks (asking.ts), by its `Needs you:` line and never by a question
 * it merely ends on, as a question; a reply that ends `Blocked:`, which
 * said a want only while away, though the machine's word of an absence
 * can be wrong for a day; and a reply that answered a line they wrote
 * while no window showed it (answered.ts). The question and the
 * `Blocked:` are kept on disk (kept-wants.ts).
 *
 * A line the person writes, typed here or sent from the launcher,
 * ends a `Blocked:` and an answer kept to be read. It ends no
 * question the session itself asked: on 16 December a question with
 * two choices left its person's list at a line asking where things
 * stood, the choice still theirs, and rang as new when its session
 * asked again. Their line marks the question as written to, and the
 * reply to that line settles it: one that ends on the same ask keeps
 * the want it was, with the mark off and the words that first laid
 * it out, and one that ends on another ask, on `Blocked:` or on none
 * ends it as of their line. A run that is stopped, or ends with no
 * words, takes the mark off and leaves the ask as it stood. A reply
 * their absence judges, or one in a session nobody reads, settles
 * it by the same rule. Words written before a want first
 * stood answer nothing it asks. A later reply ends a `Blocked:` only
 * by ending `Done:` or `Waiting:`: a reply to a peer's line, ending
 * unmarked or on `Needs you: nothing`, is no word that the block is
 * over. Those two, and that last line, take a question of the
 * session's own back (carry-on.ts). While an answer is listed as
 * unseen, a later reply nobody sees is listed in its place, and one a
 * window shows, or one that ends `Done:` or `Waiting:`, ends it. A
 * reply that closes on `Needs you: nothing` is listed by the line
 * above it where it answers a line of theirs, and otherwise leaves
 * the answer listed as it was. A question of the session's own is
 * never replaced so. A run that ends with no words says nothing and
 * ends nothing.
 *
 * A run that ends again on the line it last said, with no word of
 * theirs since, says nothing anew: the want stands as it first stood,
 * with the words of the reply that first said it. On 9 December a
 * seat ended eleven runs in seventeen minutes on one `Needs you:`
 * line, each started by a peer's message, and each end said the ask
 * again with that reply's own words, so its person was told of one
 * ask eleven times. The first reply is the one that lays the ask
 * out; those after it mostly say a peer wrote and nothing changed.
 * An ask whose line changed is said. Where they wrote to the one
 * before, that one is over and the changed line is raised anew; one
 * that comes within the hour and is near it in words says when the
 * ask first stood (kept-wants.ts), so what orders their list by how
 * long each has waited can. So is
 * a reply that answers a line of theirs, a `Blocked:` that names
 * nothing, and a line its file says stands that nothing is saying.
 *
 * The line is the ask's name. A reply that asks something else and
 * ends on the very line that stands is taken for that ask, and the
 * row keeps the first reply's words until they write: a reply's
 * other words differ every run, so nothing else tells a repeat from
 * a new ask, and saying each anew is what told them eleven times.
 * A run their absence judges that rests on its `Blocked:` is held
 * to the same: the line it last said is not said anew, but a reply
 * that answers a line of theirs is, since their words from the
 * launcher end no absence.
 *
 * One ask is one want. Where a look of the session's own that they
 * can answer was raised in the run that ends asking, the look is the
 * ask, and its line says no question beside it: on 14 December a
 * session's look and its closing line rang its person twice, 29
 * seconds apart, for one thing. The question is kept all the same,
 * in the session's file, with the look that asks it named: it stands
 * as any question does, through a reload, a park, a stopped run and
 * every reply that ends unmarked, and is ended as any question is,
 * by a line of theirs or the session's own word. Their answer to
 * that look ends it too, and their answer to another look leaves it
 * to its own. Once the look asks no more, unanswered, the question
 * is said: at once where the session rests, and else as the run
 * under way ends, unless that run took it back or asked anew. A look
 * that went while the session was down is known gone once its start
 * has raised the looks that stand, and the question is said then.
 *
 * A run can end more than once before its session settles, and only
 * the last reply was judged: on 16 December a reply that ended on a
 * `Needs you:` line had a reply to a peer after it 3.6 seconds on,
 * and no row rose for 3 h 20 min. So the ask an earlier reply of the
 * settling ended on is judged first, as a reply that settled then
 * would have been, and stands from when that reply ended. Not where
 * the last reply governs, nor where a line of theirs came after the
 * ask: the reply to that line settles it, as it does one that stood.
 *
 * Nothing tells whether the line and the look ask one thing, so the
 * look is taken for the ask only where that costs least. A look
 * raised in an earlier run, raised again by a start, or said again
 * in place, which rings nothing, is no later line's ask. A question
 * that stands by itself was asked before the look was, and is said
 * as it was before looks were weighed; so is a reply that answers a
 * line of theirs. What is left: a run that raises a look and ends on
 * a line asking something else says that line only once the look is
 * gone unanswered; and a look is this run's by this machine's clock,
 * which a clock set back can mislead.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { hosted } from "../../lib/core/session/index.ts";
import type { Earlier } from "../../lib/internal/session/askings.ts";
import {
	blockedLine,
	endingOf,
	lastLineOf,
} from "../../lib/internal/session/ending.ts";
import type {
	KeptKind,
	KeptLook,
	KeptWant,
} from "../../lib/internal/session/kept-wants.ts";
import {
	sessionWants,
	type WantMore,
} from "../../lib/internal/session/wants.ts";
import {
	type Asking,
	looksAsking,
	looksBeside,
	looksStood,
	onLookLeft,
} from "../../lib/mesh/looks/raised.ts";
import {
	type Answering,
	answeredLine,
	answersLine,
	freshAnswering,
	heard,
} from "./answered.ts";
import { askIn, askPartsIn, needsNothing } from "./asking.ts";
import { choiceOnlyInQuestion } from "./folded.ts";
import {
	combine,
	type EarlierAsk,
	earlierAskOf,
	earlierBlockedOf,
	NOTHING_RUN,
	type RunSummary,
	type Verdict,
} from "./keep-going.ts";
import { type KeptWants, sweepKept } from "./kept-wants.ts";
import {
	type CarriedAsk,
	carriedAsk,
	EARLIER_ASK_ENTRY,
	SETTLE_FIRST_ENTRY,
	unreadAskText,
} from "./settle-first.ts";
import type { OverCause } from "./written-to.ts";

/** What a `Blocked:` line that names nothing is listed as. */
const BLOCKED_UNSAID = "Blocked, and it didn't say on what";

/** What the session's events tell of its person being here. */
export interface HereWants {
	/**
	 * Their line arrived, written at `at`: what asked for them is
	 * answered. A question of the session's own stands, marked as
	 * written to, for the reply to settle; the rest ends. Answers with
	 * the kinds it was written to, which leaves out one that first
	 * stood after their words were written. `awaited` is
	 * whether they wait on the reply as on a typed line's: a pick's
	 * reply answers no line of theirs, and is listed as none. `toLook`
	 * is whether the words are their answer to a look: a question that
	 * another look still asks is left for that look's own answer. `to`
	 * is what became of the asking they wrote to, where it gave way
	 * before their words arrived: the same ask said again is marked or
	 * ended, and nothing beside it; another ask, or none, leaves all
	 * that stands as it is, since a yes to one question settles no
	 * other.
	 */
	wrote(
		at: number,
		awaited?: boolean,
		toLook?: boolean,
		to?: Earlier,
	): readonly KeptKind[];
	/** A run settled on `text` with them not away, in a session they can read. */
	settled(ctx: ExtensionContext, text: string, now?: number): void;
	/**
	 * The line `text` asks them on, where no question of the session's
	 * own stands: an ask said for the first time, which is sent back
	 * once before it is said (settle-first.ts). Nothing while one
	 * stands, whatever its line, since a run a peer woke says it again
	 * in other words; an answer listed as unseen is no such question.
	 * A question their line was written to stands only on its own
	 * line: the reply to them that asks on another asks anew.
	 */
	asksAnew(text: string): string | undefined;
	/**
	 * The ask an earlier reply of the settling `ran` ended on, where it
	 * is still to be judged before the last reply is: its reply, the
	 * line it asks on, and whether a question stood on that line
	 * already. Nothing where the last reply governs (keep-going.ts), or
	 * a line of theirs was written since that reply ended.
	 */
	earlier(ran: RunSummary): EarlierAsked | undefined;
	/**
	 * As {@link HereWants.earlier}, of the `Blocked:` an earlier reply
	 * of the settling `ran` ended on: its whole line, mark and all, and
	 * whether that line stood already. A line of theirs written since
	 * ended it, as it ends any.
	 */
	earlierBlocked(ran: RunSummary): EarlierAsked | undefined;
	/**
	 * A run their absence judges rests blocked, on `text`: what it is
	 * blocked on is said for them, once while that line stands, as with
	 * them here. `answers` is whether it answers a line of theirs, as
	 * {@link HereWants.passed} said of it: a line typed here ends the
	 * absence, but their words from the launcher end none, and the
	 * reply to those is said whatever line it rests on.
	 */
	restedBlocked(text: string, answers: boolean): void;
	/**
	 * A run ended that isn't judged here: one stopped, or one their
	 * absence judges. Their line before it is answered by it all the
	 * same, and whether there was one, written within the eight hours
	 * before `now`, is answered. A question that line was written to
	 * is settled by {@link HereWants.unjudged}, as `ran` ended.
	 */
	passed(now?: number, ran?: Ran): boolean;
	/**
	 * Settle the question their line was written to as a run ended
	 * that {@link HereWants.settled} does not judge. With no `ran`, or
	 * one stopped, no reply settles it: the mark comes off and the ask
	 * stands as it did, as it does for a reply of no words. A reply
	 * that ends on the same ask keeps it so too; any other asks it no
	 * more, and the ask is over as of their line.
	 */
	unjudged(ran?: Ran, now?: number): void;
	/**
	 * Whether a question to them still stands, however long ago it was
	 * asked: each carry-on while it does is told how to keep it standing.
	 * An answer listed as unseen is none, since the session asked nothing.
	 */
	asksStill(): boolean;
	/** A key, a click or focus came in its window. */
	present(): void;
	/** Take up what the session's file says still stands. */
	restore(): void;
}

/**
 * An earlier reply's ask, or its `Blocked:`, as it is judged when its
 * session settles.
 */
export interface EarlierAsked extends EarlierAsk {
	/** The line it asks on, or its `Blocked:` line with the mark. */
	readonly asked: string;
	/** Whether that line stood already before it was judged. */
	readonly stood: boolean;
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
		pi.appendEntry(EARLIER_ASK_ENTRY, entry);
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
			if (asked !== undefined) pi.appendEntry(SETTLE_FIRST_ENTRY, { asked });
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
 * came since, which the reply to it settles. A session nobody reads
 * lists nothing, and is told so.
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
		here.settled(ctx, one.lastText, one.endedAt);
	};
	const first = ask === undefined || (block?.endedAt ?? 0) <= ask.endedAt;
	if (block !== undefined && first) says(block);
	const back = ask !== undefined && by.sendBack(ask);
	if (ask !== undefined && back) by.log(carriedAsk(ask, "sent-back"));
	else if (ask !== undefined) says(ask);
	if (block !== undefined && !first) says(block);
	return back;
}

/** How a run ended, as far as settling a line of theirs asks. */
export interface Ran {
	/** Whether it was stopped before it ended by itself. */
	readonly aborted: boolean;
	/** The last words it said. */
	readonly lastText: string;
}

const KEPT_KINDS: readonly KeptKind[] = ["question", "blocked"];

/** Whether a window shows this session's conversation, as its host says. */
function unseen(ctx: ExtensionContext): boolean {
	const host = hosted();
	return (
		host !== undefined &&
		host.viewed?.(ctx.sessionManager.getSessionId()) !== true
	);
}

/**
 * Whether the session rests, as `ctx` says. A context that can say
 * nothing any more is taken as resting: a line asked once too often
 * rings, and one never asked is lost.
 */
function rests(ctx: ExtensionContext): boolean {
	try {
		return ctx.isIdle();
	} catch {
		return true;
	}
}

/** Whether a want of `kind` is being said to the person now. */
export type Stands = (kind: KeptKind) => boolean;

/**
 * The wants of a session whose person is not away, over `wanting`;
 * `stands` says whether a kind is being said now, `asking` gives the
 * looks of its own they can answer that stand, as wants or on a list
 * their launcher reads, `left` has it told of each such look that is
 * lowered, and `beside` counts those another session of its hypha
 * laid.
 */
export function hereWants(
	wanting: KeptWants,
	stands: Stands = (kind) => sessionWants().stands?.(kind) ?? false,
	asking: () => readonly Asking[] = () => looksAsking(sessionWants()),
	left: typeof onLookLeft = onLookLeft,
	beside: () => number = () => looksBeside(sessionWants()),
): HereWants {
	const answering: Answering = freshAnswering();
	/** When the run before this one ended: a look raised since is this run's. */
	let ended = Date.now();
	/** When their newest line was written, of any kind. */
	let wroteAt: number | undefined;
	/**
	 * End the question their line was written to, since the reply to
	 * that line asks it no more: ended as their word ended one before
	 * a question stood through their line, and from when the line
	 * came, so the same ask said again within the hour still says
	 * when it first stood. Nothing where no line was written to it.
	 */
	const over = (cause: OverCause, now: number) => {
		const written = wanting.standing("question")?.writtenTo !== undefined;
		if (written) wanting.takeBack("question", new Date(now), cause);
	};
	/** How a reply that keeps no ask of theirs ended, as its log says it. */
	const overCause = (text: string): OverCause => {
		if (askIn(text) !== undefined) return "other ask";
		const ending = endingOf(text);
		if (ending === "blocked") return "blocked";
		const nothing = ending !== undefined || needsNothing(text);
		return nothing ? "nothing left" : "unmarked";
	};
	// Settle the question their line was written to as a run ends that
	// is not judged here, by the rule a judged reply is held to.
	const unjudged = (ran: Ran | undefined = undefined, now = Date.now()) => {
		const at = wanting.standing("question")?.writtenTo;
		if (at === undefined) return;
		const when = new Date(now);
		const text = ran === undefined || ran.aborted ? undefined : ran.lastText;
		if (text === undefined) wanting.unwritten("stopped", when);
		else if (lastLineOf(text) === "") wanting.unwritten("no words", when);
		else {
			const asked = askIn(text);
			const same = asked !== undefined && wanting.asksOn(asked);
			if (same) wanting.unwritten("reply", when, askPartsIn(text));
			else over(overCause(text), now);
		}
	};
	/**
	 * Whether the session rests, as the last run judged here left it
	 * to be asked. A load that has judged none takes it as resting: a
	 * line asked once too often rings, and one never asked is lost.
	 */
	let resting = () => true;
	/** Whether a look they can answer stands where `look` names. */
	const asks = (look: KeptLook) =>
		asking().some(
			(one) => one.look.kind === look.kind && one.look.target === look.target,
		);
	/**
	 * The look they can answer that is the ask `line` makes, where one
	 * is: one raised since `since` and by `until`, when the reply that
	 * asks ended, since a look a later reply raised is not an earlier
	 * reply's ask; or the one that asks `standing` on
	 * this very line. Never where a question
	 * stands by itself: that one was asked before the look was, so the
	 * look is not it said twice. `laid` is the look as this run raised
	 * it, where it did.
	 */
	const asker = (
		line: string,
		since: number,
		standing: KeptWant | undefined,
		until: number,
	): { look: KeptLook; laid?: Asking["look"] } | undefined => {
		const by = standing?.look;
		if (standing !== undefined && by === undefined) return undefined;
		// The newest raised is the one their list shows.
		const raised = asking()
			.filter(({ at }) => at !== undefined && at > since && at <= until)
			.at(-1);
		if (raised !== undefined) {
			const { kind, target } = raised.look;
			return { look: { kind, target }, laid: raised.look };
		}
		// Whether that look still asks is weighed as the run's end is.
		const same = wanting.says("question", line) && by !== undefined;
		return same ? { look: by } : undefined;
	};
	/** Keep the question `asked` under the look `by` names, where it can be. */
	const folds = (
		asked: string,
		text: string,
		by: ReturnType<typeof asker>,
	): boolean => {
		if (by === undefined) return false;
		// What the look's own words leave out goes with the question's row.
		const only = by.laid !== undefined && choiceOnlyInQuestion(text, by.laid);
		return wanting.sayByLook(asked, text, by.look, undefined, only);
	};
	/**
	 * Say the question a look asked, where that look asks no more: the
	 * question then asks by itself, with the words it was kept with and
	 * from when it was, so its file and its want say one start.
	 */
	const unasked = () => {
		const kept = wanting.standing("question");
		if (kept?.look === undefined || asks(kept.look)) return;
		wanting.say("question", kept.said, new Date(kept.since), kept.asked);
	};
	// Their answer to the look that asks the question ends it, as a
	// line of theirs would. Any other look lowered may be that one gone
	// unanswered: only while the session rests is the question said at
	// once, since a run under way may yet take it back or ask anew, and
	// its end says what is left.
	left(sessionWants(), (look, answered) => {
		const by = wanting.standing("question")?.look;
		const theirs =
			answered && by?.kind === look?.kind && by?.target === look?.target;
		if (theirs) wanting.settle("question");
		else if (resting()) unasked();
	});
	/**
	 * Whether `line` is what this kind already says, still unanswered,
	 * so a run ending on it tells its person nothing new. Never for a
	 * reply that answers a line of theirs, whose words are what they
	 * wait for; nor a `Blocked:` that names nothing, since nothing tells
	 * two of those apart; nor where the kind is not being said now,
	 * whatever its file holds, so saying it mends that.
	 */
	const saidAlready = (
		kind: KeptKind,
		line: string,
		answers: boolean,
		more?: WantMore,
	): boolean =>
		!answers &&
		line !== BLOCKED_UNSAID &&
		stands(kind) &&
		wanting.says(kind, line, more);
	/** Judge a run that settled on `text` at `now`, the one before at `since`. */
	const judged = (
		ctx: ExtensionContext,
		text: string,
		now: number,
		since: number,
	): void => {
		// No words: it answers no line of theirs, and ends nothing. A
		// line of theirs it was to answer has no reply to settle its
		// mark, which comes off: the ask stands as it did.
		if (lastLineOf(text) === "") {
			wanting.unwritten("no words", new Date(now));
			return;
		}
		const at = new Date(now);
		const answers = answersLine(answering, now);
		const ending = endingOf(text);
		const standing = wanting.standing("question");
		// An answer nobody has seen yet: a reply after it is one more.
		const unread = standing?.answered === true;
		// A line of theirs came for it, and this reply is the one that
		// settles it: kept where it ends on that ask, over where not.
		const written = standing?.writtenTo !== undefined;
		// A block is over once a run ends saying nothing is left for them.
		if (ending === "done" || ending === "waiting") wanting.settle("blocked");
		if (ending === "blocked") {
			if (unread) wanting.settle("question");
			over("blocked", now);
			const line = blockedLine(text) || BLOCKED_UNSAID;
			if (saidAlready("blocked", line, answers)) return;
			// From when its reply ended, as an ask is.
			wanting.say("blocked", line, at, text);
			return;
		}
		const asked = askIn(text);
		if (asked !== undefined) {
			// Another ask than the one they wrote to: that one is over,
			// and this is new, however near its words. The line is the
			// ask's name, so its parts may differ and it is the same.
			const other = written && !wanting.asksOn(asked);
			if (other) over("other ask", now);
			// The ask they wrote to, said again: the want it was, with the
			// words that first laid it out, so nothing of it reads as new.
			// Only the parts this reply says under its mark replace those.
			else if (written) {
				wanting.unwritten("reply", at, askPartsIn(text));
				return;
			}
			// A look they can answer, raised in this run, is the ask the
			// line makes: the question is kept, and said by nothing while
			// that look asks. Never where the reply answers a line of
			// theirs, whose words are what they wait for.
			const stood = other ? undefined : standing;
			const by = answers ? undefined : asker(asked, since, stood, now);
			if (folds(asked, text, by)) return;
			// What makes it whole, where the reply said any under its mark.
			const parts = askPartsIn(text);
			const more = parts === undefined ? undefined : { parts };
			// The line it last said, whole as it was: nothing is said anew.
			if (saidAlready("question", asked, answers, more)) return;
			// Its line asks; the launcher shows the whole. From when its
			// reply ended, which for an earlier reply is before now.
			wanting.say("question", asked, at, text, false, false, more);
			// Said beside a look that asks and folded with none: counted.
			wanting.unfolded(asked, asking().length, beside());
			return;
		}
		// What the session itself asked stands, whatever this reply
		// answers, but for the ask a line of theirs was written to: the
		// reply to that line asks it no more, so it is over.
		if (standing !== undefined && !unread) {
			if (!written) return;
			over("unmarked", now);
		}
		if (ending === undefined && (answers || unread) && unseen(ctx)) {
			// A reply to no line of theirs that closes on the mark tells
			// them nothing: the answer listed before it stays as it is.
			if (answers || !needsNothing(text))
				wanting.sayAnswered(answeredLine(text), text);
			return;
		}
		// Shown in a window now, or with nothing left for them.
		if (unread) wanting.settle("question");
	};
	return {
		wrote(at, awaited = true, toLook = false, to = undefined) {
			wroteAt = Math.max(wroteAt ?? at, at);
			// Written to an asking that gave way to another ask, or to
			// none: they answer nothing asked now. The frame their words
			// come under tells the session so (mesh-workflow's steer.ts).
			if (to !== undefined && to.asking !== "again") {
				if (awaited) heard(answering, at);
				return [];
			}
			// Words written before it stood answer nothing it asks: before
			// it first did, or for an ask taken back and asked again,
			// before it was asked again, when nothing stood.
			const answers = (kind: KeptKind) => {
				const raised = wanting.raised(kind);
				return raised === undefined || raised <= at;
			};
			// The look that asks the question is not the one they answered,
			// or its leaving would have ended it: it is that look's to end.
			const anothers = (kind: KeptKind) => {
				const look = toLook ? wanting.standing(kind)?.look : undefined;
				return look !== undefined && asks(look);
			};
			// Written to an earlier asking of one ask, said again since:
			// that ask alone, though it was said again after they wrote.
			const answered = KEPT_KINDS.filter((kind) =>
				to === undefined
					? answers(kind) && !anothers(kind)
					: kind === to.kind && wanting.standing(kind) !== undefined,
			);
			for (const kind of answered) {
				// Their line closes no question of the session's own: it
				// stands, marked, and the reply to the line settles it. A
				// block ends at their line, as does an answer they had not
				// read and a question a look asks.
				const stands = kind === "question" && wanting.written(new Date(at));
				if (!stands) wanting.endedByWord(kind, new Date(at));
			}
			if (awaited) heard(answering, at);
			return answered;
		},
		settled(ctx, text, now = Date.now()) {
			const since = ended;
			ended = now;
			resting = () => rests(ctx);
			judged(ctx, text, now, since);
			// A look that left in the run, which neither took its question
			// back nor asked anew: the question asks by itself now.
			unasked();
		},
		asksAnew(text) {
			const standing = wanting.standing("question");
			const asked = askIn(text);
			// One their line was written to stands only for the reply to
			// settle: another ask than it is said for the first time. So
			// is another ask said over one unwritten, which reaches them
			// as a new ask does (kept-wants.ts).
			const written = standing?.writtenTo !== undefined;
			const other =
				asked !== undefined &&
				(written ? !wanting.asksOn(asked) : wanting.another(asked));
			const stands = standing !== undefined && standing.answered !== true;
			return stands && !other ? undefined : asked;
		},
		earlier(ran) {
			const ask = earlierAskOf(ran);
			const asked = ask === undefined ? undefined : askIn(ask.lastText);
			if (ask === undefined || asked === undefined) return undefined;
			// Their line after it may answer it, and the reply to that
			// line is the one that says whether it does.
			if (wroteAt !== undefined && wroteAt >= ask.endedAt) return undefined;
			return { ...ask, asked, stood: wanting.asksOn(asked) };
		},
		earlierBlocked(ran) {
			const block = earlierBlockedOf(ran);
			if (block === undefined) return undefined;
			if (wroteAt !== undefined && wroteAt >= block.endedAt) return undefined;
			const line = blockedLine(block.lastText) || BLOCKED_UNSAID;
			const stood = saidAlready("blocked", line, false);
			return { ...block, asked: lastLineOf(block.lastText), stood };
		},
		restedBlocked(text, answers) {
			const line = blockedLine(text) || BLOCKED_UNSAID;
			if (saidAlready("blocked", line, answers)) return;
			wanting.say("blocked", line, undefined, text);
		},
		passed(now = Date.now(), ran = undefined) {
			ended = now;
			unjudged(ran, now);
			unasked();
			return answersLine(answering, now);
		},
		unjudged,
		asksStill() {
			const kept = wanting.standing("question");
			if (kept === undefined || kept.answered === true) return false;
			if (kept.look !== undefined) return asks(kept.look);
			return sessionWants().stands?.("question") ?? false;
		},
		present() {
			if (wanting.standing("question")?.answered) wanting.settle("question");
		},
		restore() {
			wanting.restore((kind) => sessionWants().stands?.(kind) ?? false);
			// A start that raised its looks before this file was read: a
			// question whose look is not among them is said now.
			if (looksStood(sessionWants())) unasked();
			// After its own file is read and written again, which keeps it.
			sweepKept(Date.now());
		},
	};
}
