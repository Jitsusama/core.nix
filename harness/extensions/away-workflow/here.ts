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
 * ends an answer kept to be read. It ends no
 * question the session itself asked: on 16 December a question with
 * two choices left its person's list at a line asking where things
 * stood, the choice still theirs, and rang as new when its session
 * asked again. Their line marks the question as written to, read as
 * answered from then, and only the reply to that line settles it:
 * every reply ends it as of their line, and one that ends on the
 * same ask raises it anew, once, saying when it first stood. A run
 * that is stopped, or ends with no words, is no reply: the ask
 * stands marked until one comes (written-to.ts). A reply
 * their absence judges, or one in a session nobody reads, settles
 * it by the same rule. A `Blocked:` stands through their line the
 * same way: their line once ended it, and a run then stopped,
 * wordless or ended with its process left nothing on their list,
 * their answer spent and nothing taken of it. The reply that ends
 * on that very `Blocked:` line raises it anew too, and any other
 * ends it as of their line. Words written before a want first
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
 * settling ended on is judged first (earlier-ask.ts), as a reply
 * that settled then would have been, and stands from when that
 * reply ended. Not where the last reply governs, nor where a line
 * of theirs to the session as it asks now came after the ask: the
 * reply to that line settles it, as it does one that stood. Words
 * written to an asking that gave way are no such line.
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
 *
 * A gate's go is one ask too. Where an approval that is no look's
 * and no held call stands since before a reply ended, a line that
 * reply closes on is left to that row and said by nothing: on 17
 * December a guard's panel and the closing line asking for its go
 * rang 96 seconds apart (go-asked.ts). It is weighed as a look is:
 * never over a question that stood by itself, nor for a reply that
 * answers a line of theirs. Nothing tells whether the line asks
 * that go, so it is held: as the go leaves, a session that rests
 * with no command under way and no reply ended since says it as a
 * question of its own, since then. What is left: a line asking
 * something else waits for the go to leave, and where a command is
 * under way then, for the reply of the run its end begins.
 */

import type {
	EventBus,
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
import { keysHeardToo } from "./approval-key.ts";
import { askIn, askPartsIn, needsNothing } from "./asking.ts";
import type { EarlierAsked } from "./earlier-ask.ts";
import { choiceOnlyInQuestion } from "./folded.ts";
import { goAsked } from "./go-asked.ts";
import {
	earlierAskOf,
	earlierBlockedOf,
	type RunSummary,
} from "./keep-going.ts";
import { type KeptWants, sweepKept } from "./kept-wants.ts";
import type { OverCause } from "./written-to.ts";

/** What a `Blocked:` line that names nothing is listed as. */
const BLOCKED_UNSAID = "Blocked, and it didn't say on what";

/** What the session's events tell of its person being here. */
export interface HereWants {
	/**
	 * Their line arrived, written at `at`: what asked for them is
	 * answered. A question of the session's own stands, marked as
	 * written to, for the reply to settle, and so does a `Blocked:`;
	 * the rest ends. Answers with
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
	/**
	 * A run settled with them not away, in a session they can read:
	 * `ran` is the run, or the words it settled on alone. A question
	 * their line was written to is over as of that line, and asked
	 * again, raised anew, by a reply that ends on its line; and by one
	 * that asks the same ask in other words (same-ask.ts), where no
	 * run since their line may have changed something: with the words
	 * the reply gives it. A run that may have, or one nobody counted,
	 * has most likely moved the question on, and what it asks is
	 * another ask.
	 */
	settled(ctx: ExtensionContext, ran: Weighed | string, now?: number): void;
	/**
	 * The line `ran` asks them on, where no question of the session's
	 * own stands: an ask said for the first time, which is sent back
	 * once before it is said (settle-first.ts). Nothing while one
	 * stands, whatever its line, since a run a peer woke says it again
	 * in other words; an answer listed as unseen is no such question.
	 * A question their line was written to is the same ask only as
	 * {@link HereWants.settled} reads it: the reply to them that asks
	 * otherwise asks anew. What `ran` may have changed is weighed here
	 * too, as {@link HereWants.ran} weighs it.
	 */
	asksAnew(ran: Weighed | string): string | undefined;
	/**
	 * A run ended, whoever judges it and whether or not it is sent
	 * back: what it may have changed is weighed, so a question read
	 * as the same ask in other words rests on every run since their
	 * line, the ones nothing else here is told of among them. Handed
	 * back as it was.
	 */
	ran<R extends Ran | undefined>(run: R): R;
	/**
	 * The ask an earlier reply of the settling `ran` ended on, where it
	 * is still to be judged before the last reply is: its reply, the
	 * line it asks on, and whether a question stood on that line
	 * already. Nothing where the last reply governs (keep-going.ts), or
	 * a line of theirs to the session as it asks now was written since
	 * that reply ended.
	 */
	earlier(ran: RunSummary): EarlierAsked | undefined;
	/**
	 * As {@link HereWants.earlier}, of the `Blocked:` an earlier reply
	 * of the settling `ran` ended on: its whole line, mark and all, and
	 * whether that line stood already. A line of theirs written since
	 * leaves it to the reply to that line; words to an asking that
	 * gave way to another ask, or to none, leave it as it is.
	 */
	earlierBlocked(ran: RunSummary): EarlierAsked | undefined;
	/**
	 * A run their absence judges rests blocked, on `text`: what it is
	 * blocked on is said for them, once while that line stands, as with
	 * them here. `answers` is whether it answers a line of theirs, as
	 * {@link HereWants.passed} said of it: a line typed here ends the
	 * absence, but their words from the launcher end none, and the
	 * reply to those is said whatever line it rests on: the block
	 * their words were written to as one raised anew, once.
	 */
	restedBlocked(text: string, answers: boolean): void;
	/**
	 * A run ended that isn't judged here: one stopped, or one their
	 * absence judges. Their line before it is answered by it all the
	 * same, and whether there was one, written within the eight hours
	 * before `now`, is answered. A question or a block that line was
	 * written to is settled by {@link HereWants.unjudged}, as `ran`
	 * ended: as a run stopped where `stopped` says its settling was,
	 * though its last words are an earlier reply's and read as none.
	 */
	passed(now?: number, ran?: Ran, stopped?: boolean): boolean;
	/**
	 * Settle the question their line was written to as a run ended
	 * that {@link HereWants.settled} does not judge. With no `ran`, or
	 * one stopped, no reply settles it: the ask stands marked, as it
	 * does for a reply of no words, and its log says so. A reply ends
	 * it as of their line, and one that ends on the same ask says it
	 * anew here, once. A block their line was written to is settled
	 * by the same rule: raised anew by a reply that ends on its very
	 * `Blocked:` line, over by any other.
	 */
	unjudged(ran?: Ran, now?: number): void;
	/**
	 * Hear what `bus` says from now on: the session's wants, so a go a
	 * gate asks is known while it stands (go-asked.ts), and each key of
	 * theirs on an approval (approval-key.ts). Answers what stops it.
	 */
	hears(bus: EventBus): () => void;
	/**
	 * Whether a question to them still stands, however long ago it was
	 * asked: each carry-on while it does is told how to keep it standing.
	 * An answer listed as unseen is none, since the session asked nothing.
	 */
	asksStill(): boolean;
	/** A key, a click or focus came in its window. */
	present(): void;
	/** Take up what the session's file says still stands, and holds for `ctx`'s. */
	restore(ctx?: ExtensionContext): void;
}

/** How a run ended, as far as settling a line of theirs asks. */
export interface Ran {
	/** Whether it was stopped before it ended by itself. */
	readonly aborted: boolean;
	/** The last words it said. */
	readonly lastText: string;
	/**
	 * How many of its tool calls may have changed something
	 * (keep-going.ts). Unsaid where nobody counted, which is read as
	 * some.
	 */
	readonly changes?: number;
}

/** A run's last words, with what it may have changed where counted. */
type Weighed = Pick<Ran, "lastText" | "changes">;

/** What `ran` may have changed, where counted, for what is judged in it. */
const changedIn = (ran: Pick<Ran, "changes">): Pick<Ran, "changes"> =>
	ran.changes === undefined ? {} : { changes: ran.changes };

/** The words a run settled on. */
const wordsOf = (ran: Weighed | string): string =>
	typeof ran === "string" ? ran : ran.lastText;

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
export function rests(ctx: ExtensionContext): boolean {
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
	/** The go a gate asks of them now, by the wants heard. */
	const gate = goAsked();
	/** When the run before this one ended: a look raised since is this run's. */
	let ended = Date.now();
	/** When their newest line to the session as it asks now was written. */
	let wroteAt: number | undefined;
	/**
	 * Whether a run since their last line may have changed something:
	 * so, until a line of theirs comes and each run after it is known
	 * to have changed nothing.
	 */
	let moved = true;
	/** Take note of what `ran` may have changed. */
	const ranOn = (ran: Pick<Ran, "changes"> | string | undefined) => {
		if (typeof ran !== "object" || ran.changes !== 0) moved = true;
	};
	/**
	 * How a reply that asks on `asked` asks again the question their
	 * line was written to: on its very line; or as the same ask in
	 * other words, where nothing may have changed since their line.
	 * Neither, it is another ask.
	 */
	const keptBy = (asked: string): "line" | "reworded" | undefined => {
		if (wanting.asksOn(asked)) return "line";
		return !moved && !wanting.another(asked) ? "reworded" : undefined;
	};
	/**
	 * End the ask of `kind` their line was written to, as the reply to
	 * that line settles it: over from when the line came, since they
	 * answered it then. By `reply` the reply asks it again, on the line
	 * `askedAs` where in other words, and saying it after this raises
	 * it anew, once, from when it first stood. Nothing where no line
	 * was written to it.
	 */
	const over = (
		cause: OverCause | "reply",
		now: number,
		kind: KeptKind = "question",
		askedAs?: string,
	) => {
		const written = wanting.standing(kind)?.writtenTo !== undefined;
		if (written) wanting.takeBack(kind, new Date(now), cause, askedAs);
	};
	/** Say the question `asked` from `since`, laid out as the reply `text` does. */
	const sayAsked = (asked: string, text: string, since: Date) => {
		const parts = askPartsIn(text);
		const more = parts === undefined ? undefined : { parts };
		wanting.say("question", asked, since, text, false, false, more);
	};
	/** How a reply that keeps no ask of theirs ended, as its log says it. */
	const overCause = (text: string): OverCause => {
		if (askIn(text) !== undefined) return "other ask";
		const ending = endingOf(text);
		if (ending === "blocked") return "blocked";
		const nothing = ending !== undefined || needsNothing(text);
		return nothing ? "nothing left" : "unmarked";
	};
	/**
	 * Whether the reply `text` rests again on the block their line
	 * was written to: it ends on that very `Blocked:` line, word for
	 * word. One that names nothing does not, since nothing tells two
	 * apart.
	 */
	const keepsBlock = (text: string): boolean => {
		const marked = wanting.standing("blocked")?.writtenTo !== undefined;
		const line = (endingOf(text) === "blocked" && blockedLine(text)) || "";
		return marked && line !== "" && wanting.says("blocked", line);
	};
	/** Whether the last run not judged here rested again on the block so. */
	let blockKept = false;
	// Settle the question and the block their line was written to as a
	// run ends that is not judged here, by the rule a judged reply is
	// held to. A run with no reply settles neither: each stands, read
	// as answered when their line came, until a reply does.
	const unjudged = (ran: Ran | undefined = undefined, now = Date.now()) => {
		gate.passed();
		ranOn(ran);
		blockKept = false;
		const marked = (kind: KeptKind) =>
			wanting.standing(kind)?.writtenTo !== undefined;
		if (!marked("question") && !marked("blocked")) return;
		const when = new Date(now);
		const text = ran === undefined || ran.aborted ? undefined : ran.lastText;
		if (text === undefined) wanting.unreplied("stopped", when);
		else if (lastLineOf(text) === "") wanting.unreplied("no words", when);
		else {
			// Nothing else says an ask here, so one asked again is said.
			blockKept = keepsBlock(text);
			const block = wanting.standing("blocked")?.said;
			over(blockKept ? "reply" : overCause(text), now, "blocked");
			if (blockKept && block) wanting.say("blocked", block, when, text);
			const asked = askIn(text);
			const same = asked !== undefined && wanting.asksOn(asked);
			const again = same && marked("question");
			over(same ? "reply" : overCause(text), now);
			if (again) sayAsked(asked, text, when);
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
		// mark, which stands: the ask reads answered still, and a block.
		if (lastLineOf(text) === "") {
			wanting.unreplied("no words", new Date(now));
			return;
		}
		const at = new Date(now);
		const answers = answersLine(answering, now);
		const ending = endingOf(text);
		const standing = wanting.standing("question");
		// An answer nobody has seen yet: a reply after it is one more.
		const unread = standing?.answered === true;
		// A line of theirs came for it, and this reply is the one that
		// settles it: over as of their line, and asked again, once, where
		// the reply ends on that ask.
		const written = standing?.writtenTo !== undefined;
		// A block is over once a run ends saying nothing is left for them.
		if (ending === "done" || ending === "waiting") wanting.settle("blocked");
		if (ending === "blocked") {
			if (unread) wanting.settle("question");
			over("blocked", now);
			// The block their line was written to, rested on again on its
			// very line, is over as of their line like any other, and said
			// below it is raised anew, once, saying when it first stood.
			over(keepsBlock(text) ? "reply" : "blocked", now, "blocked");
			const line = blockedLine(text) || BLOCKED_UNSAID;
			if (saidAlready("blocked", line, answers)) return;
			// From when its reply ended, as an ask is.
			wanting.say("blocked", line, at, text);
			return;
		}
		// Any other reply to their line rests on that block no more.
		over(overCause(text), now, "blocked");
		const asked = askIn(text);
		if (asked !== undefined) {
			// The ask they wrote to is over as of their line, whatever this
			// reply asks. Another ask is new. The same one, on its line or
			// in other words, is asked again: raised anew, once, with the
			// words this reply gives it, saying when it first stood. The
			// line is the ask's name, so its parts may differ and it is
			// the same.
			const kept = written ? keptBy(asked) : undefined;
			const other = written && kept === undefined;
			const as = kept === "reworded" ? asked : undefined;
			over(other ? "other ask" : "reply", now, "question", as);
			if (kept !== undefined) {
				sayAsked(asked, text, at);
				return;
			}
			// A look they can answer, raised in this run, is the ask the
			// line makes: the question is kept, and said by nothing while
			// that look asks. Never where the reply answers a line of
			// theirs, whose words are what they wait for.
			const stood = other ? undefined : standing;
			const by = answers ? undefined : asker(asked, since, stood, now);
			if (folds(asked, text, by)) return;
			// A gate's go that stood before this reply ended is the ask
			// its line makes, weighed as a look is: its row is the one bell.
			const go = stood === undefined && !answers ? gate.since() : undefined;
			const raise = (since: Date) => {
				// What makes it whole, where the reply said any under its mark.
				const parts = askPartsIn(text);
				const more = parts === undefined ? undefined : { parts };
				// The line it last said, whole as it was: nothing is said anew.
				if (saidAlready("question", asked, answers, more)) return;
				// Its line asks; the launcher shows the whole.
				wanting.say("question", asked, since, text, false, false, more);
				// Said beside a look that asks and folded with none: counted.
				wanting.unfolded(asked, asking().length, beside());
			};
			if (go !== undefined && go <= now) {
				wanting.leftToGo(asked, new Date(go));
				// Held, not dropped: said as the go leaves, a new asking, where
				// nothing of the session is to run and so to close on a line.
				gate.holds(ctx, { said: asked, asked: text }, () => {
					if (rests(ctx)) raise(new Date());
				});
				return;
			}
			// From when its reply ended, which for an earlier reply is
			// before now.
			raise(at);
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
			// Written to an asking that gave way to another ask, or to
			// none: they answer nothing asked now. The frame their words
			// come under tells the session so (mesh-workflow's steer.ts).
			// So they are no line to an ask an earlier reply of the run
			// ended on either: left to the reply to them, which need not
			// end on it, that ask is said to nobody.
			if (to !== undefined && to.asking !== "again") {
				if (awaited) heard(answering, at);
				return [];
			}
			wroteAt = Math.max(wroteAt ?? at, at);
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
				// Their line closes no question of the session's own and no
				// block: each stands, marked, and the reply to the line
				// settles it. An answer they had not read ends at their
				// line, as does a question a look asks.
				const marked = wanting.standing(kind)?.writtenTo !== undefined;
				const stands = wanting.written(new Date(at), kind);
				if (!stands) wanting.endedByWord(kind, new Date(at));
				// The run their line starts is the one weighed from here.
				else if (kind === "question" && !marked) moved = false;
			}
			if (awaited) heard(answering, at);
			return answered;
		},
		settled(ctx, ran, now = Date.now()) {
			const since = ended;
			ended = now;
			resting = () => rests(ctx);
			ranOn(ran);
			// A line held under an earlier reply is let go before this one
			// is judged, which holds its own afresh where it ends on one.
			gate.passed();
			judged(ctx, wordsOf(ran), now, since);
			// A look that left in the run, which neither took its question
			// back nor asked anew: the question asks by itself now.
			unasked();
		},
		ran(run) {
			ranOn(run);
			return run;
		},
		asksAnew(ran) {
			ranOn(ran);
			const standing = wanting.standing("question");
			const asked = askIn(wordsOf(ran));
			// One their line was written to stands only for the reply to
			// settle: another ask than it is said for the first time. So
			// is another ask said over one unwritten, which reaches them
			// as a new ask does (kept-wants.ts).
			const written = standing?.writtenTo !== undefined;
			const other =
				asked !== undefined &&
				(written ? keptBy(asked) === undefined : wanting.another(asked));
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
			const stood = wanting.asksOn(asked);
			return { ...ask, asked, stood, ...changedIn(ran) };
		},
		earlierBlocked(ran) {
			const block = earlierBlockedOf(ran);
			if (block === undefined) return undefined;
			if (wroteAt !== undefined && wroteAt >= block.endedAt) return undefined;
			const line = blockedLine(block.lastText) || BLOCKED_UNSAID;
			const stood = saidAlready("blocked", line, false);
			const asked = lastLineOf(block.lastText);
			return { ...block, asked, stood, ...changedIn(ran) };
		},
		restedBlocked(text, answers) {
			const line = blockedLine(text) || BLOCKED_UNSAID;
			// Kept by this reply to their line: said already, as it was.
			const kept = blockKept && wanting.says("blocked", line);
			blockKept = false;
			if (kept || saidAlready("blocked", line, answers)) return;
			wanting.say("blocked", line, undefined, text);
		},
		passed(now = Date.now(), ran = undefined, stopped = false) {
			ended = now;
			unjudged(stopped && ran ? { ...ran, aborted: true } : ran, now);
			unasked();
			return answersLine(answering, now);
		},
		unjudged,
		hears: (bus) => keysHeardToo(bus, wanting, gate.hears(bus)),
		asksStill() {
			const kept = wanting.standing("question");
			if (kept === undefined || kept.answered === true) return false;
			if (kept.look !== undefined) return asks(kept.look);
			return sessionWants().stands?.("question") ?? false;
		},
		present() {
			if (wanting.standing("question")?.answered) wanting.settle("question");
		},
		restore(ctx) {
			wanting.restore((kind) => sessionWants().stands?.(kind) ?? false);
			if (ctx)
				gate.restored(ctx, (line) =>
					wanting.say("question", line.said, new Date(), line.asked),
				);
			// A start that raised its looks before this file was read: a
			// question whose look is not among them is said now.
			if (looksStood(sessionWants())) unasked();
			// After its own file is read and written again, which keeps it.
			sweepKept(Date.now());
		},
	};
}
