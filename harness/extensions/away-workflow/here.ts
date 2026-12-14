/**
 * What a run that settled with its person not away says it needs them
 * for, and what takes that back.
 *
 * Three things are said, each a want the launcher lists: a reply that
 * asks (asking.ts), as a question; a reply that ends `Blocked:`, which
 * said a want only while away, though the machine's word of an absence
 * can be wrong for a day; and a reply that answered a line they wrote
 * while no window showed it (answered.ts). The question and the
 * `Blocked:` are kept on disk (kept-wants.ts).
 *
 * A line the person writes settles them, typed here or sent from the
 * launcher: before this their words from the launcher answered a
 * question and left it listed. Words written before a want first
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
 * An ask whose line changed is said, and so is the same line once
 * they have written, since their words ended the one before. So is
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
 * can answer was said in the run that ends asking, the look is the
 * ask, and its line says no question beside it: on 14 December a
 * session's look and its closing line rang its person twice, 29
 * seconds apart, for one thing. The line rides that look from one
 * run's end to the next: a run that ends on it again while the look
 * stands rides on, and any other end, or a line of theirs, ends the
 * riding. It is asked as a question once they have answered the look
 * and a run ends on it again, and at once where the look leaves
 * unanswered while the session rests, since no run is then left to
 * ask it.
 *
 * Nothing tells whether the line and the look ask one thing, so the
 * riding is held to where taking them for one costs least. A look
 * said in an earlier run carries no later line. A question that
 * already stands was asked before the look was, and is said as it
 * was before looks were weighed; so is a reply that answers a line
 * of theirs. A look is this run's by when this machine said it, not
 * by its record's date, which another session may have written. What
 * a load kept of the line goes with the load: a run ending on it
 * after a reload says its question. What is left: a run that lays a
 * look and ends on a line asking something else, with no question
 * standing, says that line only once the look is answered or gone.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { hosted } from "../../lib/core/session/index.ts";
import {
	blockedLine,
	endingOf,
	lastLineOf,
} from "../../lib/internal/session/ending.ts";
import type { KeptKind } from "../../lib/internal/session/kept-wants.ts";
import { sessionWants } from "../../lib/internal/session/wants.ts";
import {
	type Asking,
	looksAsking,
	onLookLeft,
} from "../../lib/mesh/looks/raised.ts";
import {
	type Answering,
	answeredLine,
	answersLine,
	freshAnswering,
	heard,
} from "./answered.ts";
import { askIn, needsNothing } from "./asking.ts";
import { type KeptWants, sweepKept } from "./kept-wants.ts";

/** What a `Blocked:` line that names nothing is listed as. */
const BLOCKED_UNSAID = "Blocked, and it didn't say on what";

/** What the session's events tell of its person being here. */
export interface HereWants {
	/**
	 * Their line arrived, written at `at`: what asked for them is
	 * answered. Answers with the kinds it ended, which leaves out one
	 * that first stood after their words were written. `awaited` is
	 * whether they wait on the reply as on a typed line's: a pick's
	 * reply answers no line of theirs, and is listed as none.
	 */
	wrote(at: number, awaited?: boolean): readonly KeptKind[];
	/** A run settled on `text` with them not away, in a session they can read. */
	settled(ctx: ExtensionContext, text: string, now?: number): void;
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
	 * before `now`, is answered.
	 */
	passed(now?: number): boolean;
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

/** The line a look carries: the raising it rides, and the reply it closed. */
interface Riding {
	readonly line: string;
	readonly text: string;
	/** What lowers the look's raising, which names it. */
	readonly lower: () => void;
	/** Whether the session rests, with no run under way. */
	readonly rests: () => boolean;
}

/**
 * The wants of a session whose person is not away, over `wanting`;
 * `stands` says whether a kind is being said now, `asking` gives the
 * looks of its own they can answer that stand as wants, and `left`
 * has it told of each such look that leaves unanswered.
 */
export function hereWants(
	wanting: KeptWants,
	stands: Stands = (kind) => sessionWants().stands?.(kind) ?? false,
	asking: () => readonly Asking[] = () => looksAsking(sessionWants()),
	left: typeof onLookLeft = onLookLeft,
): HereWants {
	const answering: Answering = freshAnswering();
	/** When the run before this one ended: a look said since is this run's. */
	let ended = Date.now();
	/**
	 * The line the run before ended on that a look carries, from that
	 * run's end to the next one's or to their own words.
	 */
	let riding: Riding | undefined;
	/**
	 * The look they can answer that is the ask `line` makes, where one
	 * is: one said since `since`, or the one `was` rode on this very
	 * line, still standing.
	 */
	const ridden = (
		line: string,
		since: number,
		was: Riding | undefined,
	): (() => void) | undefined => {
		const looks = asking();
		const laid = looks.find((one) => one.at !== undefined && one.at > since);
		if (laid !== undefined) return laid.lower;
		const still =
			was?.line === line && looks.some((one) => one.lower === was.lower);
		return still ? was.lower : undefined;
	};
	// A look that left unanswered asks nothing more, so the line it
	// carried asks by itself: only while the session rests, since a run
	// under way ends on a line of its own, which is then judged.
	left(sessionWants(), (lower) => {
		const was = riding;
		if (was?.lower !== lower) return;
		riding = undefined;
		if (was.rests()) wanting.say("question", was.line, undefined, was.text);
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
	): boolean =>
		!answers &&
		line !== BLOCKED_UNSAID &&
		stands(kind) &&
		wanting.says(kind, line);
	return {
		wrote(at, awaited = true) {
			// Words written before it stood answer nothing it asks: before
			// it first did, or for an ask taken back and asked again,
			// before it was asked again, when nothing stood.
			const answers = (kind: KeptKind) => {
				const raised = wanting.raised(kind);
				return raised === undefined || raised <= at;
			};
			const ended = KEPT_KINDS.filter(answers);
			for (const kind of ended) wanting.settle(kind);
			// Their words are to the session: what it next ends on is said.
			riding = undefined;
			if (awaited) heard(answering, at);
			return ended;
		},
		settled(ctx, text, now = Date.now()) {
			const since = ended;
			ended = now;
			// No words: it answers no line of theirs, and ends nothing.
			if (lastLineOf(text) === "") return;
			const was = riding;
			riding = undefined;
			const answers = answersLine(answering, now);
			const ending = endingOf(text);
			const standing = wanting.standing("question");
			// An answer nobody has seen yet: a reply after it is one more.
			const unread = standing?.answered === true;
			// A block is over once a run ends saying nothing is left for them.
			if (ending === "done" || ending === "waiting") wanting.settle("blocked");
			if (ending === "blocked") {
				if (unread) wanting.settle("question");
				const line = blockedLine(text) || BLOCKED_UNSAID;
				if (saidAlready("blocked", line, answers)) return;
				wanting.say("blocked", line, undefined, text);
				return;
			}
			const asked = askIn(text);
			if (asked !== undefined) {
				// A look they can answer, said in this run, is the ask the
				// line makes, and the line rides it. Never where the reply
				// answers a line of theirs, whose words are what they wait
				// for, nor where a question stands: that one was asked
				// before the look was, so the look is not it said twice.
				const lower =
					answers || standing !== undefined
						? undefined
						: ridden(asked, since, was);
				if (lower !== undefined) {
					riding = { line: asked, text, lower, rests: () => rests(ctx) };
					return;
				}
				// The line it last said: nothing is said anew.
				if (saidAlready("question", asked, answers)) return;
				// Its line asks; the launcher shows the whole.
				wanting.say("question", asked, undefined, text);
				return;
			}
			// What the session itself asked stands, whatever this reply answers.
			if (standing !== undefined && !unread) return;
			if (ending === undefined && (answers || unread) && unseen(ctx)) {
				// A reply to no line of theirs that closes on the mark tells
				// them nothing: the answer listed before it stays as it is.
				if (answers || !needsNothing(text))
					wanting.sayAnswered(answeredLine(text), text);
				return;
			}
			// Shown in a window now, or with nothing left for them.
			if (unread) wanting.settle("question");
		},
		restedBlocked(text, answers) {
			const line = blockedLine(text) || BLOCKED_UNSAID;
			if (saidAlready("blocked", line, answers)) return;
			wanting.say("blocked", line, undefined, text);
		},
		passed(now = Date.now()) {
			ended = now;
			riding = undefined;
			return answersLine(answering, now);
		},
		asksStill() {
			return (
				(sessionWants().stands?.("question") ?? false) &&
				wanting.standing("question")?.answered !== true
			);
		},
		present() {
			if (wanting.standing("question")?.answered) wanting.settle("question");
		},
		restore() {
			wanting.restore((kind) => sessionWants().stands?.(kind) ?? false);
			// After its own file is read and written again, which keeps it.
			sweepKept(Date.now());
		},
	};
}
