/**
 * A plain yes the person types in a session's window, taken as their
 * «done» on the row that session's own end laid for their say
 * (end-self.ts); which line is one is lib/mesh/typed-say.ts's.
 *
 * Their yes is written where their press of the row writes it
 * (../wait.ts's `answerToDo`): the mark their say is read from is kept,
 * and the row leaves the folder and the session's presence at once.
 * They are told in their window what it takes, and the session, in
 * the run their line begins, to call mesh_end again, which goes on.
 *
 * Any other line they type while the row stands ends nothing and
 * changes nothing of the row, with its since and its saying, and
 * rings nothing. It is their word on the hold: the session does not
 * end, takes the line as work, and tells them in one plain line to
 * type yes after it next says it means to end.
 *
 * Each is written in the session's log with their line whole, so the
 * judge of a yes is widened from what they typed and it did not
 * read, on a count and never on a guess:
 *
 * - {@link TYPED_YES}, a hold ended on their typed yes;
 * - {@link TYPED_UNREAD}, a line typed to a session whose hold
 *   stands that was not read as their yes, and why.
 *
 * The lines are those the one hearing of typed lines keeps
 * (review-integration's typed.ts, lib/guardian/typed-lines.ts): typed
 * in the session's own window, the same at home as on a worker
 * machine.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import type { SessionRef } from "../../../lib/core/session/identity.ts";
import { sessionSlot } from "../../../lib/core/session/index.ts";
import {
	type TypedLine,
	tellTypedLines,
} from "../../../lib/guardian/typed-lines.ts";
import { endedOnReply } from "../../../lib/internal/session/ended-on-reply.ts";
import { FROM_PERSON } from "../../../lib/mesh/address.ts";
import { flowFolder } from "../../../lib/mesh/own-flow.ts";
import { rowLaid, rowName } from "../../../lib/mesh/remains.ts";
import { TO_DO_WANT } from "../../../lib/mesh/steer.ts";
import {
	askTold,
	endsOnAsk,
	holdTold,
	lineTyped,
	runEnded,
	type TypedSay,
	type Unread,
} from "../../../lib/mesh/typed-say.ts";
import {
	type WaitingItem,
	waitingKnown,
	waitingOf,
} from "../../../lib/mesh/waiting.ts";
import { isLaid } from "../../../lib/mesh/waiting-laid.ts";
import { workerSocket } from "../../../lib/mesh/worker-socket.ts";
import { NOTED } from "../delivery.ts";
import type { MeshState } from "../peer/mesh.ts";
import { assistantText } from "../talks.ts";
import { answerToDo, sayToDos, type Waiting } from "../wait.ts";

/** What of a session's mesh its person's typed word reads and writes. */
type On = Pick<MeshState, "waiting" | "peer" | "env"> & {
	readonly pi: Pick<ExtensionAPI, "appendEntry" | "sendMessage">;
};

/** The log entry of a hold ended on the person's typed yes. */
export const TYPED_YES = "mesh-end-hold-typed-yes";

/**
 * The log entry of a line the person typed to a session whose hold
 * stands that was not read as their yes.
 */
export const TYPED_UNREAD = "mesh-end-hold-typed-unread";

/** Such a line as the log keeps it, the same in both entries. */
interface TypedEntry {
	/** Their line, whole. */
	readonly line: string;
	/** The row's name within its hypha, and the hypha. */
	readonly row: string;
	readonly quest: string;
	/** When the row first rose, which no line of theirs moves. */
	readonly since: string;
	/** When they typed the line. */
	readonly at: string;
}

/**
 * Why a line was not read as their yes, as {@link TYPED_UNREAD} keeps
 * it: {@link Unread}'s, or that it was their yes and could not be
 * written down, so nothing took it.
 */
type Read = Unread | "unwritten";

/** What `session` keeps of the person's typed word on its hold. */
export function typedSayOf(session: SessionRef): TypedSay {
	return sessionSlot<TypedSay>(
		"pi:mesh-end-hold-typed-say",
		session,
		() => ({}),
	);
}

/** Forget what `session` keeps of it, as it becomes another session. */
export function forgetTypedSay(session: SessionRef): void {
	const state = typedSayOf(session);
	delete state.since;
	delete state.awaits;
}

/**
 * Whether the person's plain yes is awaited from the end of the run
 * under way in `session`, which is told outside mesh_end that the
 * hold its own end laid stands, as at the bound its row stands
 * unconfirmed (peer/waits.ts): only where a window of theirs stands
 * to type in, it laid a row, and no line of theirs typed while the
 * row stood is in that run.
 */
export function yesAwaitedOn(
	session:
		| Partial<Pick<ExtensionContext, "hasUI" | "sessionManager">>
		| undefined,
): boolean {
	const manager = session?.sessionManager;
	if (session?.hasUI !== true || manager === undefined) return false;
	const laid = rowLaid(flowFolder(), manager.getSessionId());
	if (laid === undefined) return false;
	holdTold(typedSayOf({ sessionManager: manager }), laid);
	return true;
}

/** The hold of a session's own end that stands, and its row. */
interface Hold {
	/** When the session laid the row, as it keeps it. */
	readonly laid: string;
	readonly row: WaitingItem;
	readonly quest: string;
	readonly waiting: Waiting;
	readonly peer: NonNullable<On["peer"]>;
}

/**
 * The hold the session on the mesh `m` laid for the person's say,
 * where its row still stands as its own; nothing where it is on no
 * mesh, laid none, the row is gone, or what waits can't be read.
 */
function holdOf(m: Pick<On, "waiting" | "peer">): Hold | undefined {
	const { waiting, peer } = m;
	const quest = waiting?.quest();
	if (!waiting || !peer || quest === undefined) return undefined;
	const laid = rowLaid(flowFolder(), peer.session);
	if (laid === undefined) return undefined;
	const id = rowName(peer.signature);
	const row = waitingKnown(waiting.folder, quest)?.find(
		(one) => one.id === id && one.owner?.session === peer.session,
	);
	return row === undefined ? undefined : { laid, row, quest, waiting, peer };
}

/**
 * Write the person's done on the row of `hold` where their press
 * writes it, and say what waits now in the session's presence.
 * Whether it was written.
 */
function took(hold: Hold): boolean {
	const { waiting, quest, row, peer } = hold;
	try {
		const taken = answerToDo(
			// The session is told in the run their line begins, so the watch
			// of what it raised is not left to tell it a second time: a
			// telling that came as it ended would keep it from closing.
			{ ...waiting, heard: () => undefined },
			{
				want: `${TO_DO_WANT}${quest}:${row.id}`,
				given: { value: "done" },
				...(typeof row.said === "number" ? { raised: row.said } : {}),
				from: FROM_PERSON,
			},
		);
		if (taken) waiting.heard?.(waitingOf(waiting.folder, quest));
		sayToDos(waiting, peer);
		return taken;
	} catch {
		// A lock not had in time, or a disk that refused: nothing took it.
		return false;
	}
}

/** The most of what is undelivered said back, so it doesn't fill a notice. */
const WHY_MOST = 200;

/** What the person is told their yes takes. */
function takesSaid(row: WaitingItem): string {
	const why = row.why.replace(/\s+/gu, " ").trim();
	const short = why.length > WHY_MOST ? `${why.slice(0, WHY_MOST - 1)}…` : why;
	return `Your yes takes: the end of this session with your ask unfinished (${short}).`;
}

/** What the person is told of a yes that could not be written down. */
const UNWRITTEN =
	"Your yes took nothing: it could not be written down, so the entry for this session's end still waits for your press.";

/** What a session is told in the run the person's yes begins. */
const YES_TAKEN =
	"The person typed a plain yes in this session's window as their first line after its reply, and the harness read it as their done on the row laid for their say on this session's end: it is written where their press writes it, and the row is gone from their list. Call mesh_end on its own address again, with what it learnt and leaves undone: it goes on past their say.";

/** Why a line was not read as their yes, as its session is told. */
const WHY_UNREAD: Record<Exclude<Read, "into-a-run">, string> = {
	"no-yes": "the harness did not read it as a plain yes",
	"not-awaited":
		"it was not their first line after a reply of this session's that told them the row stands, so the harness takes it as a yes to nothing",
	unwritten:
		"the harness read it as their yes, which could not be written down, and they are told so",
};

/** What their one plain line says of why this session is not ending. */
const NOT_ENDING: Record<Exclude<Read, "into-a-run">, string> = {
	"no-yes": "your line was not a plain yes",
	"not-awaited": "no yes was awaited when you typed that",
	unwritten: "your yes could not be written down",
};

/**
 * What a session is told in the run such a line begins; `laid` where
 * its row is confirmed at their side, which alone can be pressed.
 */
function unreadSaid(read: Exclude<Read, "into-a-run">, laid: boolean): string {
	const press = laid ? ", or press its row" : "";
	return `The person typed a line in this session's window while the row laid for their say on its end stands, and ${WHY_UNREAD[read]}: it ends nothing, and the row is as it was, raised and rung no second time. Their line is their word on the hold: this session does not end, and takes the line as work. Do what it asks, where it asks anything, and tell them in one plain line: «Not ending: ${NOT_ENDING[read]}. Type yes after I next say I mean to end${press}.» Raise nothing anew for it, and call mesh_end again only after doing what they typed, which asks them again. If their line tells this session to carry on, call mesh_end with carryOn: true, which takes its own row back.`;
}

/**
 * The person typed `line` in `session`'s window: where the hold of
 * its own end stands, take it as their done on the row or leave the
 * row as it was, and write which in the session's log.
 */
function typed(m: On, session: ExtensionContext, line: TypedLine): void {
	const { pi } = m;
	const hold = holdOf(m);
	// Confirmed at their side: at home, or once their machine says so.
	const confirmed =
		hold !== undefined &&
		(workerSocket(m.env) === undefined || isLaid(hold.row));
	const judged = lineTyped(typedSayOf(session), line, hold?.laid, confirmed);
	if (hold === undefined || judged === undefined) return;
	const entry: TypedEntry = {
		line: line.text,
		row: hold.row.id,
		quest: hold.quest,
		since: hold.row.raisedAt ?? hold.laid,
		at: new Date(line.at).toISOString(),
	};
	const tell = (content: string) =>
		pi.sendMessage(
			{ customType: NOTED, content, display: true },
			{ deliverAs: "nextTurn" },
		);
	let read: Read;
	if (judged !== "takes") read = judged;
	else if (took(hold)) {
		session.ui.notify(takesSaid(hold.row), "info");
		pi.appendEntry(TYPED_YES, entry);
		tell(YES_TAKEN);
		return;
	} else {
		read = "unwritten";
		session.ui.notify(UNWRITTEN, "warning");
	}
	pi.appendEntry(TYPED_UNREAD, { ...entry, read });
	// A run under way is told nothing more: the line reached it as it is.
	if (read !== "into-a-run") tell(unreadSaid(read, confirmed));
}

/** The name the hearing of typed lines tells this under. */
const HEARER = "mesh-end-hold";

/**
 * Hear, from the start of `session` on the mesh `m`, what the person
 * types in its window for their word on the hold its own end laid. A
 * start that is no reload is another session's, which keeps nothing
 * of the one before.
 */
export function hearTypedSay(
	m: On,
	session: ExtensionContext,
	reload: boolean,
): void {
	if (!reload) forgetTypedSay(session);
	tellTypedLines(session, HEARER, (typedIn, line) => typed(m, typedIn, line));
}

/**
 * The run under way in `session`, on the mesh `m`, ended on the
 * `messages` pi gives: only one that ended on a reply told the
 * person its hold stands. A reply that ends on the ask to end, where
 * the hold stands and a window is there to type in, told them a yes
 * ends this whichever run wrote it, so theirs is awaited after it:
 * an ask read with none awaited would not do what it says.
 */
export function typedRunEnded(
	m: Pick<On, "waiting" | "peer">,
	session: SessionRef & Pick<ExtensionContext, "hasUI">,
	messages: readonly unknown[] | undefined,
): void {
	const state = typedSayOf(session);
	const told = endedOnReply(messages ?? []);
	runEnded(state, told);
	if (!(told && session.hasUI)) return;
	if (!endsOnAsk(assistantText(messages?.at(-1)))) return;
	const hold = holdOf(m);
	if (hold !== undefined) askTold(state, hold.laid);
}
