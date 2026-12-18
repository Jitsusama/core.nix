/**
 * The person's plain yes, typed in a session's window, set against
 * the acts that session holds for their word (wanted.ts): the one
 * act it takes, or what holds the act where it takes none.
 *
 * On 18 December the person typed yes four times to a merge a session
 * held for their word, and nothing took it. The session's harness had
 * begun again under the row, and a row raised again by a start took
 * its answer on its row alone; each refusal after, written from
 * whether a window stood as it was written, still said a typed yes
 * was their word. So one reading says both ({@link yesReads}): the
 * act a yes typed now takes is the first held that takes one
 * (wanted.ts says which do), however its row came to stand, the
 * taking touches that act and no other, and a refusal says a typed
 * yes does an act only where that reading names it ({@link yesSaid},
 * {@link heldTold}).
 *
 * A yes grants what was asked of them there, and no more:
 *
 * - of several acts held it takes the first alone, and they are told
 *   how many still wait, each on a yes of its own;
 * - where the session has asked them another thing since it held the
 *   act, a bare yes answers that and takes no held act. The telling
 *   of the hold is no other thing: an ask laid by the run that was
 *   refused the act, whatever else that run asks, or one whose line
 *   names the change the act is done to. An ask first said in a
 *   later run is another. Where no refusal of the act is known, as
 *   after a start or of an act another tool holds, an ask can't be
 *   told from the telling, and the yes takes the act: on 18 December
 *   the other reading took nothing four times;
 * - one the act can't take, since they left it on its row or it has
 *   waited past its half day, takes nothing.
 *
 * A yes that takes nothing is answered in the reply to it: its
 * session is told, in the run their line begins, what holds the act
 * and the road, to say once. The refusal that follows such a yes
 * ({@link afterTheirYes}) lays no row and asks them nothing again:
 * their yes is asked for once, so the session puts the act to the
 * person's steward. That is said once: a try after it is held as
 * any other. An act they left is no such act: it is said as left,
 * theirs to ask for, since that road would have what they declined
 * put to be done for them. Each yes that met an act held is written in its
 * session's log with what it did ({@link TYPED_YES}), so the yeses
 * no gate took are counted from the record and never guessed from
 * what was said around them.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { sessionSlot } from "../core/session/index.ts";
import type { WantEvent, WantKind } from "../internal/session/wants.ts";
import { heldBehind } from "./held-behind.ts";
import {
	answerWanted,
	type HeldAct,
	heldActs,
	rowRoseAt,
	yesTakes,
} from "./wanted.ts";

/** The log entry of a plain yes typed where its session held an act. */
export const TYPED_YES = "held-act-typed-yes";

/** What a typed yes that met an act held did, as its log entry keeps it. */
export interface YesMet {
	/** Their line, whole. */
	readonly line: string;
	/** When they typed it, as an ISO time. */
	readonly at: string;
	/**
	 * Whether it took the act, answered another ask of the session's
	 * and took none, or was refused by the act, which `why` says.
	 */
	readonly did: "took" | "answered-another-ask" | "refused";
	/** The name the act is held under, and what it is said as. */
	readonly act: string;
	readonly what: string;
	/** When the act was first held on the row it waited on, where it waited on one. */
	readonly held?: string;
	/** How many acts still wait on their word, where it took one. */
	readonly waits?: number;
	/**
	 * How many acts' rows the act it took stood behind, where it stood
	 * behind any: the row they saw was then another act's, one past
	 * its half day (rows-in-order.ts).
	 */
	readonly behind?: number;
	/** The ask it answered, as its session said it, where it answered one. */
	readonly asked?: string;
	/** Why the act could not take it, where it was refused. */
	readonly why?: "left" | "past-twelve-hours";
}

/**
 * An ask of the session's own that stands: the line it says now,
 * and the run each line it has said was first said in. A want says
 * the topmost of what is raised on it, so a line said again once
 * one over it is lowered keeps the run it was first said in.
 */
interface Ask {
	said: string;
	readonly runs: Map<string, number>;
}

/** What a session keeps of its runs, its asks and the yeses that met its acts. */
interface Kept {
	/** How many runs this process has begun in it. */
	run: number;
	/** The run each act held was last refused in. */
	readonly refused: Map<string, number>;
	/** Each ask of its own that stands, by its kind. */
	readonly asks: Map<WantKind, Ask>;
	/** The last yes that met each act, until the act goes or a line ends it. */
	readonly met: Map<string, YesMet>;
}

function kept(session: ExtensionContext): Kept {
	return sessionSlot<Kept>("pi:typed-yes-met-held-acts", session, () => ({
		run: 0,
		refused: new Map(),
		asks: new Map(),
		met: new Map(),
	}));
}

/** A run begins in `session`: what it asks from here is asked since the last. */
export function runBegins(session: ExtensionContext): void {
	kept(session).run += 1;
}

/** The kinds of want that are an ask of a session's own to its person. */
const ASKS: ReadonlySet<WantKind> = new Set(["question", "blocked"]);

/**
 * `session` said `want` on its bus: an ask of its own, where it is a
 * question or a block and no reply kept only to be read, is kept
 * with the run its line was first said in, and forgotten as it ends.
 */
export function askHeard(session: ExtensionContext, want: WantEvent): void {
	if (!ASKS.has(want.kind)) return;
	const { asks, run } = kept(session);
	if (want.said === null || want.answer === true) {
		asks.delete(want.kind);
		return;
	}
	const ask = asks.get(want.kind) ?? { said: want.said, runs: new Map() };
	ask.said = want.said;
	if (!ask.runs.has(want.said)) ask.runs.set(want.said, run);
	asks.set(want.kind, ask);
}

/** The act `key` was refused in `session`'s run under way, as held for their word. */
export function heldRefused(session: ExtensionContext, key: string): void {
	const state = kept(session);
	state.refused.set(key, state.run);
}

/**
 * The act a plain yes typed in `session`'s window at `now` is read
 * for: the first held that takes one, inside its half day and not
 * left. What takes a yes ({@link answerWanted}) and what a refusal
 * says of one both read the same mark ({@link yesTakes}).
 */
function yesReads(session: ExtensionContext, now: number): HeldAct | undefined {
	const first = yesTakes(session, now);
	return heldActs(session).find((act) => act.key === first);
}

/**
 * The acts held before `key` in `session` that wait on a yes ahead
 * of it: from the one a yes typed now takes, each they have not
 * left. None where a yes typed now takes `key` itself.
 */
function ahead(session: ExtensionContext, key: string): HeldAct[] {
	const acts = heldActs(session);
	const first = yesTakes(session, Date.now());
	const from = acts.findIndex((act) => act.key === first);
	const to = acts.findIndex((act) => act.key === key);
	return from < 0 || from >= to
		? []
		: acts.slice(from, to).filter((act) => !act.left);
}

/**
 * What a refusal's sentence of a typed yes ends on, whichever act a
 * yes takes. The line is to name the change: an ask of a later run
 * is read as the telling of the hold by that ({@link namesIt}).
 */
const SAY_ONCE =
	"Say to them once, in a line that names the change by its number, what is held, and carry on with what doesn't wait on it.";

/**
 * What the refusal that holds the act `key` for their word says of
 * a typed yes, where `session` has a window of theirs: that one
 * typed now is their word for this act, and for it alone; or, where
 * another is held before it, that a yes takes that one first.
 */
export function yesSaid(session: ExtensionContext, key: string): string {
	const [first, ...rest] = ahead(session, key);
	if (first === undefined) {
		return `A plain yes typed in this session's window is their word for it, and for this act alone: where others are held after it, each waits on a yes of its own. ${SAY_ONCE}`;
	}
	const behind =
		rest.length === 0 ? "it" : `the ${rest.length + 1} held before it`;
	return `A plain yes typed in this session's window takes one act, the one held first, which is ${first.what}: this one waits behind ${behind}, on a yes of its own. ${SAY_ONCE}`;
}

/**
 * What the person is told in `session`'s window as the act `key`,
 * said as `what`, is newly held for their word: that a yes there
 * does it, `more` saying what else that yes covers, or that a yes
 * does first the act held before it.
 */
export function heldTold(
	session: ExtensionContext,
	key: string,
	what: string,
	more: string,
): string {
	const [first, ...rest] = ahead(session, key);
	if (first === undefined) {
		return `Held for your word: ${what}. A yes as your next line here does it${more}.`;
	}
	const turn =
		rest.length === 0
			? "the next yes does this"
			: `the yes after the ${rest.length + 1} held before it does this`;
	return `Held for your word: ${what}. A yes here does first what is held before it, ${first.what}; ${turn}${more}.`;
}

/** What a refusal adds where `session` has no window of theirs: typing is no road. */
export const NO_YES_READ =
	"A yes typed to this session is not read, since it has no window of theirs: only the row's answer is their word.";

/**
 * Whether `line`, the one line an ask says, names what the act said
 * as `what` is done to: a word of `what` that holds a digit, as a
 * change's label or a link does, whole or from its `#` on, with no
 * letter or digit after it. A bare number is no name: a time or a
 * count in an ask of another thing would let a yes to it take the
 * act.
 */
function namesIt(line: string, what: string): boolean {
	const said = line.toLowerCase();
	return what
		.toLowerCase()
		.split(/\s+/u)
		.filter((word) => word.length > 1 && /\d/u.test(word))
		.map((word) => (word.includes("#") ? word.slice(word.indexOf("#")) : word))
		.some((name) =>
			said
				.split(name)
				.slice(1)
				.some((after) => !/^[\p{L}\p{N}]/u.test(after)),
		);
}

/**
 * The line of the ask `session` has put to them since it held
 * `act`, which stands over it: one first said in a later run than
 * the act was last refused in, that doesn't name what the act is
 * done to. None where no refusal of the act is known to this
 * process.
 */
function askedSince(
	session: ExtensionContext,
	act: HeldAct,
): string | undefined {
	const state = kept(session);
	const refused = state.refused.get(act.key);
	if (refused === undefined) return undefined;
	return [...state.asks.values()].find(
		(ask) =>
			(ask.runs.get(ask.said) ?? 0) > refused && !namesIt(ask.said, act.what),
	)?.said;
}

/**
 * The person typed the plain yes `line` in `session`'s window. It
 * takes the act {@link yesReads} names, and that alone; or none,
 * where the session asked them another thing since or the act can't
 * take it. Answers what it did, kept for the refusal that may
 * follow, or nothing where the session holds no act.
 */
export function yesTyped(
	session: ExtensionContext,
	line: { readonly text: string; readonly at: number },
): YesMet | undefined {
	const before = heldActs(session);
	const first = yesReads(session, line.at);
	const one = first ?? before.find((act) => !act.left) ?? before[0];
	const waits = (acts: HeldAct[]) => acts.filter((act) => !act.left).length;
	if (one === undefined) {
		answerWanted(session, true, line, false);
		return undefined;
	}
	const rose = rowRoseAt(session, one.key);
	const behind = first === undefined ? 0 : heldBehind(session, first.key);
	const asked = first === undefined ? undefined : askedSince(session, first);
	const took = answerWanted(session, true, line, false, asked !== undefined);
	const taken = took.length > 0 ? first : undefined;
	const act = taken ?? one;
	const met: YesMet = {
		line: line.text,
		at: new Date(line.at).toISOString(),
		did:
			taken !== undefined
				? "took"
				: asked !== undefined
					? "answered-another-ask"
					: "refused",
		act: act.key,
		what: act.what,
		...(rose === undefined || act.key !== one.key
			? {}
			: { held: new Date(rose).toISOString() }),
		...(taken === undefined ? {} : { waits: waits(heldActs(session)) }),
		...(taken === undefined || behind === 0 ? {} : { behind }),
		...(taken !== undefined || asked === undefined ? {} : { asked }),
		...(taken !== undefined || asked !== undefined
			? {}
			: { why: one.left ? "left" : "past-twelve-hours" }),
	};
	kept(session).met.set(met.act, met);
	return met;
}

/**
 * The act `key` went through in `session`, or with no `key` a line
 * of theirs ended each yes before it: no refusal after speaks of a
 * yes that was spent or taken back.
 */
export function yesOver(session: ExtensionContext, key?: string): void {
	const { met } = kept(session);
	if (key === undefined) met.clear();
	else met.delete(key);
}

/** Forget what `session` kept of it, as it becomes another session. */
export function forgetTypedYes(session: ExtensionContext): void {
	const state = kept(session);
	state.run = 0;
	state.refused.clear();
	state.asks.clear();
	state.met.clear();
}

/** How many more acts wait, as the person is told it. */
const moreWait = (waits: number) =>
	waits === 1
		? "1 more act still waits on your word."
		: `${waits} more acts still wait on your word.`;

/**
 * What the person is told at once, in their window, of a yes that
 * took an act; nothing of one that took none, which the reply to
 * their line says.
 */
export function toldThem(met: YesMet): string | undefined {
	if (met.did !== "took") return undefined;
	const more = met.waits ? ` ${moreWait(met.waits)}` : "";
	return `Your yes takes: ${met.what}.${more}`;
}

/** How a session is told that a plain yes was typed in its window. */
const TYPED = "The person typed a plain yes in this session's window";

/** What holds an act that could not take a yes, and the road, as its session is told. */
const HOLDS: Record<NonNullable<YesMet["why"]>, [string, string]> = {
	left: [
		"they had left it undone on its row, and a typed yes does not take that answer back",
		"a line of theirs that asks for it",
	],
	"past-twelve-hours": [
		"it has waited more than twelve hours, past which only the answer on its row takes it",
		"the answer on its row in their launcher",
	],
};

/**
 * What `met`'s session is told in the run their line begins, or the
 * one it came into: the one act their yes is for, or what to say of
 * the act it took nothing of, once, in the reply to it.
 */
export function toldSession(session: ExtensionContext, met: YesMet): string {
	const { what } = met;
	if (met.did === "took") {
		const more = !met.waits
			? ""
			: met.waits === 1
				? " 1 more act held for their word still waits, on a yes of its own: try none on this one."
				: ` ${met.waits} more acts held for their word still wait, each on a yes of its own: try none on this one.`;
		// An ask read as the telling of the hold may have asked more.
		const asked =
			kept(session).asks.size === 0
				? ""
				: " It answers nothing else this session asked them: what else it asked still waits on an answer of its own.";
		return `${TYPED}, and the harness read it as their word for ${what}, for that one act and nothing else: do it now, by the same call as before.${more}${asked}`;
	}
	if (met.did === "answered-another-ask") {
		return `${TYPED}. The harness read it as their answer to what this session asked them after it held ${what} ("${met.asked}"), and as their word for no held act. Say in one sentence of this reply that ${what} still waits on their word, and that its answer is on its row in their launcher. Don't try it on this yes.`;
	}
	const [holds, road] = HOLDS[met.why ?? "left"];
	return `${TYPED} while ${what} was held for their word, and it takes nothing: ${holds}. Tell them so once, in this reply: what holds it, and that ${road} is the road. Don't try it on this yes.`;
}

/**
 * Where a refusal that follows a typed yes sends its session: their
 * yes is asked for once, so nothing is asked of them again.
 */
const TO_THE_STEWARD =
	"Don't try it again against this refusal, ask the person nothing more and lay no row for it: put the act, the change, its head and the time of their line to the person's steward as a question (mesh_send to person), and carry on with what doesn't wait on it.";

/**
 * What the refusal of the act `key` adds where a plain yes they
 * typed in `session`'s window met it and it is refused still: what
 * became of the yes, and the one road from here, with nothing held
 * anew on it. Said once: the yes is kept no longer, so a try after
 * this one is held as any other, and nothing where the act it
 * could not take is held no more, or is one they left on its row:
 * that one is said as left, by the refusal that says so of any.
 */
export function afterTheirYes(
	session: ExtensionContext,
	key: string,
): string | undefined {
	const state = kept(session);
	const met = state.met.get(key);
	if (met === undefined) return undefined;
	state.met.delete(key);
	const held = heldActs(session).some((act) => act.key === key);
	if (met.did !== "took" && !held) return undefined;
	// What they declined is not put to their steward to be done.
	if (met.why === "left") return undefined;
	const typed = `a plain yes the person typed at ${met.at}`;
	if (met.did === "answered-another-ask") {
		return `It waits on its row still: ${typed} was read as their answer to what this session asked them after it held this ("${met.asked}"), and took no held act. Say so to them once where the reply to that line did not; the answer on its row is the road, so don't try it again on that yes and ask them nothing more.`;
	}
	if (met.did === "took") {
		return `It was taken by ${typed}, and it stands no longer: their yes stands for half an hour. ${TO_THE_STEWARD}`;
	}
	const [holds] = HOLDS[met.why ?? "left"];
	return `It could not be taken by ${typed}: ${holds}. ${TO_THE_STEWARD}`;
}
