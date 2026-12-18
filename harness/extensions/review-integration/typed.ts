/**
 * The person's own typed lines, kept for an act they typed for.
 *
 * Whether a review or a remark may be posted in the person's name is
 * one question, asked elsewhere: whether they are behind the session
 * (posting.ts). An act beyond a change's conversation is another
 * matter: an edit, a merge, a close. On 7 December a session refused
 * the edits Joel had just typed for, as his "to do by hand": "you are
 * NOT allowed to block me from valid work." So his last lines are
 * kept, {@link LINES_MOST} of them for {@link TYPED_FOR_MS}, and a
 * line of his that asks for the act ({@link typedAsk}) lets it go on
 * a change he did not write, as often as the act takes, and he is
 * told in his window which line each went on ({@link toldOfLine}).
 *
 * Only what a person typed into the session's own window is his line.
 * pi marks a mesh message, a steer, a relay and a host's first words
 * as not its own input. What pi's command line started it with, a
 * message or a file's text, comes through the same door as a typed
 * line, so the first input of a pi started with either is never heard,
 * nor a later word of that command line, where no run has yet started
 * in the process: past that the start prompt has had its turn, as when
 * a session takes this code by a reload. Nothing is heard in a session
 * with no window, in a subagent, under the harness's header or in
 * another's steer, whatever pi calls it. A command of his, opening
 * with a slash or a bang, is said to pi and neither opens nor closes
 * anything. What a session writes itself is never read.
 *
 * The same hearing keeps his yes to an act held for it
 * (lib/guardian/wanted.ts), and says what a plain yes did where the
 * session holds one (lib/guardian/typed-yes.ts): to him at once
 * where it took the act, to the session in the run his line begins,
 * and in the session's log.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import {
	type Act,
	actAskedFor,
	speaksOfOne,
} from "../../lib/core/review/posting/asked-acts.ts";
import {
	saysPlainNo,
	saysPlainYes,
	takesItsOwnYes,
	yesKey,
} from "../../lib/core/review/posting/plain-yes.ts";
import { hosted, sessionSlot } from "../../lib/core/session/index.ts";
import { reportGuard } from "../../lib/guardian/report.ts";
import {
	forgetTypedLines,
	keepTypedLine,
} from "../../lib/guardian/typed-lines.ts";
import {
	askHeard,
	forgetTypedYes,
	runBegins,
	TYPED_YES,
	toldSession,
	toldThem,
	yesOver,
	yesTyped,
} from "../../lib/guardian/typed-yes.ts";
import {
	answerWanted,
	forgetWanted,
	theirRunEnded,
	wentOn,
	yesTo,
} from "../../lib/guardian/wanted.ts";
import { isPersonsOwnText } from "../../lib/internal/session/driven.ts";
import { endedOnReply } from "../../lib/internal/session/ended-on-reply.ts";
import { startPrompts } from "../../lib/internal/session/first-prompt.ts";
import { firstPromptSlot } from "../../lib/internal/session/first-prompt-slot.ts";
import {
	forgetStartedAsk,
	takeStartedAsk,
} from "../../lib/internal/session/started-ask.ts";
import { onWants } from "../../lib/internal/session/wants.ts";

/** What tells a session of a plain yes typed where it holds an act. */
const YES_TOLD = `${TYPED_YES}-told`;

/** Whether a window here is a person's: one to show in and type in. */
export function hasPersonsWindow(ctx: ExtensionContext): boolean {
	return ctx.hasUI && !process.env.SUBAGENT_RUN_ID;
}

/** How long a typed line stands for an act: a working day, not a week. */
const TYPED_FOR_MS = 12 * 60 * 60 * 1000;

/** How many of his lines are kept to find an ask for an act among. */
const LINES_MOST = 20;

/** The most of his line said back, so a long one doesn't fill a notice. */
const LINE_MOST = 200;

/** A line the person typed, as it is kept to find an ask for an act in. */
interface Typed {
	readonly text: string;
	readonly at: number;
	/** Set where it is the words of a start they asked, typed in no window. */
	readonly start?: true;
	/**
	 * The change each act went on first, where the line spoke of one
	 * change and named none: it goes on no other.
	 */
	went?: Partial<Record<Act, { key: string; label: string }>>;
}

/** What a session has heard its person type. */
interface Heard {
	/** The lines the person typed here, oldest first, the newest {@link LINES_MOST}. */
	lines?: Typed[];
	/** What the command line started pi with, until each has passed. */
	start?: { first: boolean; later: string[] };
}

/**
 * What `session` has heard, kept for its life in this process. The
 * name is from when it also kept each draft shown; a record that
 * build left holds more than is read here, and its lines read as
 * these do.
 */
function heard(session: ExtensionContext): Heard {
	return sessionSlot<Heard>("pi:review-shown-and-typed", session, () => ({}));
}

/** The lines `state` keeps. */
function linesOf(state: Heard): Typed[] {
	state.lines ??= [];
	return state.lines;
}

/**
 * Whether this input, which pi calls its own, is what its command line
 * started it with: the first input of a pi started with a message or a
 * file, and each later message once. A host hands a conversation its
 * first words itself, marked as such.
 */
function isStartPrompt(state: Heard, text: string): boolean {
	if (hosted()) return false;
	if (state.start === undefined) {
		// Loaded into a pi whose first prompt has had its run, as a reload
		// onto this is, nothing typed from here on is its command line's.
		const given = firstPromptSlot().ran
			? { first: false, later: [] }
			: startPrompts();
		state.start = { first: given.first, later: [...given.later] };
		if (given.first) return true;
	}
	const at = state.start.later.indexOf(text);
	if (at < 0) return false;
	state.start.later.splice(at, 1);
	return true;
}

/**
 * Keep the last thing the person types to a session, and for how
 * long the run under way is on a line of theirs: until it ends.
 */
export function hearTypedWords(pi: ExtensionAPI): void {
	// The session this load last heard of: the bus hands a want over
	// with no context, and it is the session's own.
	let own: ExtensionContext | undefined;
	// What the session asks of them, and in which run, tells a yes to
	// an act it holds from a yes to another thing it asked since.
	onWants(pi.events, (want) => {
		if (own !== undefined) askHeard(own, want);
	});
	pi.on("agent_start", (_event, ctx) => {
		own = ctx;
		runBegins(ctx);
	});
	// Only a run that ended on a reply has told the person anything, so
	// a yes they type after another ("go ahead") is for something else.
	pi.on("agent_end", (event, ctx) =>
		theirRunEnded(ctx, endedOnReply(event.messages)),
	);
	pi.on("input", (event, ctx) => {
		own = ctx;
		// The first words of a start the person asked are their ask, as
		// the session's node says.
		if (event.source !== "interactive") {
			startedOnAsk(ctx, event.text);
			return;
		}
		const state = heard(ctx);
		// Asked of every input, heard or not, so the first is told from
		// the second.
		// Whoever started pi wrote these, which any session can do: they
		// are no word of the person's to post, and no ask of theirs,
		// unless its node says the person asked this start.
		if (isStartPrompt(state, event.text)) {
			startedOnAsk(ctx, event.text);
			return;
		}
		if (!hasPersonsWindow(ctx) || !isPersonsOwnText(event.text)) return;
		const text = event.text.trim();
		// A command is said to pi, not to the session.
		if (text.startsWith("/") || text.startsWith("!")) return;
		// Kept for the guards that take a typed line as the person's yes,
		// and told to what takes one as it comes: a line typed into a run
		// under way answers nothing that run has yet said.
		keepTypedLine(ctx, text, Date.now(), event.streamingBehavior !== undefined);
		const lines = linesOf(state);
		lines.push({ text, at: Date.now() });
		if (lines.length > LINES_MOST) lines.shift();
		// A yes is their word for what a tool held for it (wanted.ts), and
		// ends no yes before it: on 18 December they typed four. Any other
		// line read into the run a yes began ends it only by a no.
		const into = event.streamingBehavior !== undefined;
		if (saysPlainYes(text)) {
			saidOfYes(pi, ctx, yesTyped(ctx, { text, at: Date.now() }), into);
			return;
		}
		const ends = !into || saysPlainNo(text);
		if (ends) yesOver(ctx);
		answerWanted(ctx, false, { text, at: Date.now() }, ends);
	});
}

/**
 * Say what `met`, a plain yes typed where the session holds an act,
 * did: to the person at once where it took the act, in the session's
 * log, and to the session, with their line where it begins a run or
 * `into` the run under way. Nothing of a yes that met no act held.
 */
function saidOfYes(
	pi: ExtensionAPI,
	ctx: ExtensionContext,
	met: ReturnType<typeof yesTyped>,
	into: boolean,
): void {
	if (met === undefined) return;
	const took = toldThem(met);
	if (took !== undefined) ctx.ui.notify(took, "info");
	pi.appendEntry(TYPED_YES, met);
	pi.sendMessage(
		{ customType: YES_TOLD, content: toldSession(ctx, met), display: true },
		{ deliverAs: into ? "steer" : "nextTurn" },
	);
}

/**
 * Hear `text` as the first words of a start the person asked, where
 * its node says so: the words they asked it with are then a line of
 * theirs, read for an act as one typed here is. Answers whether it
 * was those first words.
 */
function startedOnAsk(ctx: ExtensionContext, text: string): boolean {
	const started = takeStartedAsk(ctx, text);
	if (started === undefined) return false;
	linesOf(heard(ctx)).push({
		text: started.text.trim(),
		at: started.at,
		start: true,
	});
	return true;
}

/** Forget what `session` heard and showed, as it becomes another session. */
export function forgetTypedWords(session: ExtensionContext): void {
	const state = heard(session);
	delete state.lines;
	forgetStartedAsk(session);
	forgetTypedLines(session);
	forgetWanted(session);
	forgetTypedYes(session);
}

/**
 * The line the person typed in `ctx`'s session that asks for `act` on
 * `change`, while it stands; their newest line on it as `not` where
 * that says not to; nothing where no line of theirs speaks of it.
 * Nothing of a line is used up: an act may take several calls. But a
 * line that says a merge or a close of one change and names none is
 * held to the first change it is asked of here, and of any other it
 * is said as `spent`, with the change it went `on`: "merge it", typed
 * of one change at ten, lands no other at noon. A read asks with
 * `peek`, which holds the line to nothing: on 8 December a read of
 * one change would have spent a comment's line there, and the comment
 * the person asked for, on another, been refused.
 */
export function typedAsk(
	ctx: ExtensionContext,
	change: { label: string; url?: string },
	act: Act,
	peek = false,
):
	| { line: string }
	| { not: string }
	| { spent: string; on: string }
	| undefined {
	const since = Date.now() - TYPED_FOR_MS;
	// A start's words are theirs on a node's word: they land or post nothing.
	const lines = linesOf(heard(ctx)).filter(
		(line) => line.at > since && !(line.start && takesItsOwnYes(act)),
	);
	const ask = actAskedFor(
		lines.map((line) => line.text),
		act,
		change,
	);
	const key = (change.url ?? change.label).toLowerCase();
	// Their yes to this act, held here for want of a line (wanted.ts).
	const yes = yesTo(ctx, yesKey(act, key), Date.now());
	if (yes !== undefined) return { line: yes };
	if (ask === undefined || !("line" in ask) || !speaksOfOne(ask.line, act)) {
		return ask;
	}
	// The newest line of those words is the one that asked.
	const asked = [...lines].reverse().find((line) => line.text === ask.line);
	if (asked === undefined) return ask;
	const first = asked.went?.[act] ?? { key, label: change.label };
	if (!peek) asked.went = { ...asked.went, [act]: first };
	return first.key === key ? ask : { spent: ask.line, on: first.label };
}

/**
 * Tell the person that `what`, an act on a change they did not write,
 * goes ahead on `line`, which they typed, and count it under `guard`
 * as let through.
 */
export function toldOfLine(
	ctx: ExtensionContext,
	guard: string,
	what: string,
	line: string,
): void {
	if (hasPersonsWindow(ctx)) {
		ctx.ui.notify(
			`Going ahead with ${what} ${wentOn(line, LINE_MOST)}`,
			"info",
		);
	}
	reportGuard({
		guard,
		kind: "waved",
		title: `${what} on the person's typed line`,
		body: line,
	});
}
