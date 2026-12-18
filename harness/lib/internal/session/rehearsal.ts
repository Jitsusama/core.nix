/**
 * A session started as a rehearsal.
 *
 * How an ask reaches the person is proved by a session that runs the
 * true road, and until this only timing kept such a session's row off
 * their list: one stood there 58 seconds on 17 December 2026. So a
 * node may say of a start that it is a rehearsal (`rehearsal` in what
 * it answers of the start, lib/mesh/started-own.ts), and a session so
 * started asks as any session does, with two differences:
 *
 * - Each question and each run ended blocked is said as a rehearsal's
 *   want: the want says `rehearsal: true`, which the person's machine
 *   reads to keep it off every list, bell and count of theirs
 *   ({@link saidOfStart}). The mark is on those two kinds and no
 *   other, since they are words only.
 * - What releases something is refused as it is laid, never marked
 *   ({@link rehearsalGate}): an approval, a secret's ask, and an act
 *   or a close held for their word. Every other road to the person, a look, a to-do, a question
 *   parked for their return, a landing's place on their list, a
 *   notice on their desktop and the bell, is refused or left out
 *   ({@link reachesNoPerson}, {@link unreachedRefusal}), so one road
 *   is rehearsed and nothing comes by another. An approval said all
 *   the same is said to nobody.
 *
 * Read from the node and from nothing else, as no-person.ts reads its
 * word and for its reason: no variable, flag, tool or word of the
 * session's own sets it, since a session that could say so would keep
 * its own asks from its person. Where the word can't be learnt the
 * session is no rehearsal, and its asks reach the person: a fault
 * shows a row and loses nothing. A session with no node to ask is
 * none, nor is one under a host, whose hold is the host's.
 *
 * Learnt as no-person.ts learns its word and kept apart from it, each
 * in a slot of its own, so a copy loaded over an older one keeps what
 * that one learnt. A start its node says has no person is no
 * rehearsal, whatever its node says of one: it is refused everything
 * there and nothing here changes it.
 *
 * One thing ends a rehearsal: a line its person types in its window
 * ({@link rehearsalLiftedAs}). They are in it then, so from that line
 * it is a session like any other, for good: the lift is kept beside
 * the node's word and wins over it, read by the one reader every road
 * asks ({@link rehearsalHere}), so nothing is refused it after, and
 * no want or log entry bears the mark. Nothing proves whose hand
 * typed, and nothing asks: a lift that is wrong shows a row.
 */

import { hosted, sessionSlot } from "../../core/session/index.ts";
import { workerSocket } from "../../mesh/worker-socket.ts";
import { isRecord } from "../record.ts";
import { noPersonHere, noPersonRefusal } from "./no-person.ts";
import type { WantEvent } from "./wants.ts";

/** What a road to the person answers in a rehearsal, in a few words. */
export const REHEARSAL = "a rehearsal's asks reach no person";

/** What a want says where its session was started as a rehearsal. */
export interface Rehearsed {
	/**
	 * Set where its session's node says the session was started as a
	 * rehearsal, on a question and a blocked run alone: the person's
	 * machine keeps such a want off every list, bell and count of
	 * theirs. Never said as false.
	 */
	readonly rehearsal?: true;
}

/**
 * The log entry that says a session was started as a rehearsal, once
 * a session and before its first ask, its data `{ rehearsal: true }`;
 * the message that tells the session so goes by the same name.
 */
export const REHEARSAL_ENTRY = "session-rehearsal";

/**
 * The log entry that says the person typed a line in a rehearsal's
 * window, which lifted the word: once a log and before anything else
 * is done with the line, its data `{ lifted: true }`. Every later
 * start of that log reads it and is no rehearsal, whatever its node
 * says; the message that tells the session goes by the same name.
 */
export const REHEARSAL_LIFTED_ENTRY = "session-rehearsal-lifted";

/** What a rehearsal is told once a line typed in its window has lifted the word. */
export const REHEARSAL_LIFTED_TOLD =
	"The person typed a line in this session's window, so it is a rehearsal no longer, whatever its node says of its start: its log says so, and every later start of this log reads it there. What it asks reaches the person from this line on as any session's does, each ask that stands is said to the person again, and nothing is refused it as a rehearsal's. Ask as you would: an approval, a secret's ask and an act or a close held for the person's word are asked as any session asks them.";

/** What a rehearsal is told as it starts. */
export const REHEARSAL_TOLD =
	"This session's node says it was started as a rehearsal: it runs the road an ask takes to the person, and nothing it asks reaches one. Ask as you would: a question, a `Needs you:` line and a run ended `Blocked:` are each said as a rehearsal's want, which no list, bell or count of the person's shows, and whoever started the rehearsal answers. An approval, a secret's ask and an act or a close held for the person's word are refused, since each releases something; so are a look and a to-do, and a question nobody answers is taken down, never kept for the person. What this work truly needs, send as a finding to the cell that asked for it, or with none to need (mesh_send to: need, about: what it is about).";

/** What a refused `what` says: that it reaches nobody, and where a need goes. */
export function rehearsalSaid(what: string): string {
	return `Not ${what}: ${REHEARSAL}. This session's node says it was started as a rehearsal, so only a question or a run ended blocked is said, as a rehearsal's want, and nothing it shows, keeps waiting or rings reaches a person. What it truly needs, send as a finding to the cell that asked for this work, or with none to need (mesh_send to: need, about: what it is about).`;
}

/**
 * What an approval gate over `title`, or a secret's ask, answers in a
 * rehearsal. A sentence of its own, as no-person.ts has one: a yes
 * releases something, which no rehearsal's hand may give, so the call
 * is refused rather than said as a rehearsal's want.
 */
export function rehearsalGate(title: string): string {
	return `Not done: ${title} waits on a person's yes, and a rehearsal asks for none: this session's node says it was started as a rehearsal, whose asks reach no person. It is refused and kept for no return, and no other way of doing it is this session's to take. Send what was left undone as a finding to the cell that asked for this work, or with none to need (mesh_send to: need, about: what it is about), then carry on with what needs no yes, or end.`;
}

/**
 * How many askings may end with no answer before a session stops
 * asking, as no-person.ts counts them.
 */
const ASKINGS = 3;

/** What a session has learnt of its start. */
interface Learnt {
	/** The asking, once begun and until it ends with no answer. */
	asking?: Promise<boolean>;
	/** How many askings ended with no answer. */
	unanswered: number;
	/** Whether the node said the start is a rehearsal. */
	rehearsal: boolean;
	/** Set once a line typed in the session's window lifted the word. */
	lifted?: true;
}

/** The process's own, since only a session that is its process asks. */
function learnt(): Learnt {
	return sessionSlot<Learnt>("pi:rehearsal", undefined, () => ({
		rehearsal: false,
		unanswered: 0,
	}));
}

/**
 * Ask this session's node whether its start is a rehearsal: at the
 * worker socket `env` names, and of nobody where it names none.
 * Answers what the node said, which {@link rehearsalHere} reads from
 * then on, and asks no more once it has said. An asking that fails,
 * or that `ask` answers nothing to, is a start like any other for
 * now, and the next to ask asks again, a few times and no more.
 */
export function learnRehearsal(
	env: NodeJS.ProcessEnv,
	ask: (socket: string) => Promise<boolean | undefined>,
): Promise<boolean> {
	if (hosted()) return Promise.resolve(false);
	const kept = learnt();
	if (kept.asking) return kept.asking;
	const socket = workerSocket(env);
	if (!socket) return Promise.resolve(false);
	const asking = Promise.resolve()
		.then(() => ask(socket))
		.catch(() => undefined)
		.then((said) => {
			kept.rehearsal = said === true;
			if (said === undefined) {
				kept.unanswered += 1;
				if (kept.unanswered < ASKINGS && kept.asking === asking) {
					delete kept.asking;
				}
			}
			return kept.rehearsal;
		});
	kept.asking = asking;
	return asking;
}

/** Whether this session's node said its start is a rehearsal, and has a person. */
function startedAsOne(): boolean {
	return !hosted() && learnt().rehearsal && !noPersonHere();
}

/**
 * Whether this session is a rehearsal: started as one, once learnt,
 * and its word not lifted. Never where its start has no person, which
 * is that and nothing more.
 */
export function rehearsalHere(): boolean {
	return startedAsOne() && learnt().lifted !== true;
}

/**
 * Have the word lifted, or not, from now: lifted as the person types
 * a line in the session's window, and as a log is opened that says
 * one did; not, as a log is opened that says none. Kept whether or
 * not the node has said the start is a rehearsal, so a line typed
 * before its answer lifts the word it then says.
 */
export function rehearsalLiftedAs(lifted: boolean): void {
	if (hosted()) return;
	const kept = learnt();
	if (lifted) kept.lifted = true;
	else delete kept.lifted;
}

/**
 * Whether this session was started as a rehearsal and the word is
 * lifted: what its log says once, in {@link REHEARSAL_LIFTED_ENTRY}.
 */
export function rehearsalLifted(): boolean {
	return startedAsOne() && learnt().lifted === true;
}

/** Forget what was learnt, and any lift, for a test. */
export function forgetRehearsal(): void {
	if (hosted()) return;
	const kept = learnt();
	delete kept.asking;
	delete kept.lifted;
	kept.rehearsal = false;
	kept.unanswered = 0;
}

/**
 * Whether nothing this session lays for the person beside an ask may
 * reach one: it was started with no person, or as a rehearsal. Read
 * by each road that is left out the same in both.
 */
export function reachesNoPerson(): boolean {
	return noPersonHere() || rehearsalHere();
}

/**
 * What a road that does `what` answers where it reaches nobody, or
 * nothing: a start with no person's words (no-person.ts) or a
 * rehearsal's. Nothing too where what was `asked` only takes back
 * what stands, as there.
 */
export function unreachedRefusal(
	what: string,
	asked?: unknown,
): string | undefined {
	const none = noPersonRefusal(what, asked);
	if (none !== undefined || !rehearsalHere()) return none;
	const takesBack =
		isRecord(asked) && (asked.done === true || asked.withdraw === true);
	return takesBack ? undefined : rehearsalSaid(what);
}

/** The kinds of want a rehearsal says, marked: words only, which release nothing. */
const SAID_MARKED: ReadonlySet<string> = new Set(["question", "blocked"]);

/**
 * A want as its session's start has it said, or nothing where it is
 * said to nobody. One ending is always said, for a want from before
 * the node's word was learnt. A start with no person says no want,
 * since none reads it. A rehearsal says a question and a blocked run
 * marked, and any other kind to nobody: each of those releases
 * something, and is refused where it is laid.
 */
export function saidOfStart(event: WantEvent): WantEvent | undefined {
	if (event.said === null) return event;
	if (noPersonHere()) return undefined;
	if (!rehearsalHere()) return event;
	return SAID_MARKED.has(event.kind)
		? { ...event, rehearsal: true }
		: undefined;
}

/**
 * `data` as a log entry says it: with `rehearsal: true` where the
 * session was started as a rehearsal, so a count of asks read from
 * logs tells a rehearsal's apart, and as it was everywhere else.
 */
export function rehearsed<T extends object>(data: T): T & Rehearsed {
	return rehearsalHere() ? { ...data, rehearsal: true } : data;
}
