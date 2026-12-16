/**
 * What this harness refuses a session because its machine is a cloud
 * room, said to the room's node so it is counted there, split from
 * worker-link.ts, which holds the link.
 *
 * A node counts each refusal it makes a worker's session that a
 * session on the person's own machine would be given, by its kind's
 * name, in its machine's record (mycelium's `src/unlike/kinds.rs`),
 * and past a bar that count becomes a need the network takes. The
 * harness refuses such things too, where no node stands: a spawn, a
 * git outside the sandbox, a carry's git, a reload. So where it makes
 * one it says its kind, on the connection that holds the session's
 * presence: `{"Unlike": {"kind": "harness:git"}}`, answered
 * `{"Ok": {"Counted": {"kind": ...}}}`, or, past the two a day the
 * node counts of one kind from one session,
 * `{"Ok": {"Uncounted": {"kind": ..., "most": 2}}}`.
 *
 * The ask carries the kind's name and nothing else, and the names are
 * the fixed list here, so no word a session wrote rides a count. It
 * is written and never waited on: a refusal said with no link, or
 * while the link holds no presence, is not counted, and nothing here
 * throws, since a refusal must still be said when its count can't be.
 * Who carries a kind is kept for each session, so in a host of many
 * conversations each says its own on its own link, and one made where
 * the host names no conversation is not counted.
 * A node from before the ask answers that it is no ask of the worker
 * socket, and the link says no more to it; one that answers a kind is
 * past its count is said no more of that kind that day
 * ({@link unlikeAnswered}).
 */

import { sessionSlot } from "../core/session/slot.ts";
import { isRecord } from "../internal/record.ts";

/** The kinds of refusal a harness says, as the node names them. */
export const UNLIKE_KINDS = [
	"harness:spawn",
	"harness:git",
	"harness:carry-git",
	"harness:reload",
] as const;

/** One kind of refusal a harness says. */
export type UnlikeKind = (typeof UNLIKE_KINDS)[number];

/** Who says a kind to the node, where a link is open: one a session. */
interface Sayer {
	say?: (kind: UnlikeKind) => void;
}

/** The running session's sayer, which throws where a host names none. */
const sayer = (): Sayer =>
	sessionSlot<Sayer>(
		"agentic-harness.mesh.worker-unlike.v1",
		undefined,
		() => ({}),
	);

/**
 * Say that this harness refused the session something of `kind`
 * because its machine is a cloud room, for the room's node to count.
 * It returns at once and never throws; where no link to a node is
 * open, as on any machine but a cloud room, it does nothing.
 */
export function countUnlike(kind: UnlikeKind): void {
	try {
		sayer().say?.(kind);
	} catch {
		// A refusal is still said where its count can't be.
	}
}

/**
 * Have `say` carry each kind the running session says from now on,
 * as its link does while it is open, or nothing carry it, given none.
 * One given `only` clears the sayer only where it is still that one,
 * so a link that closes leaves a later link's in place. Where a host
 * names no session it does nothing, and never throws: a link opens
 * and closes all the same.
 */
export function unlikeSaidBy(
	say: ((kind: UnlikeKind) => void) | undefined,
	only?: (kind: UnlikeKind) => void,
): void {
	try {
		const held = sayer();
		if (say === undefined && only !== undefined && held.say !== only) return;
		held.say = say;
	} catch {
		// No session to keep it for: its refusals go uncounted.
	}
}

/** How a node from before the ask begins its answer to it. */
const NO_SUCH_ASK = "not an ask of the worker socket";

/** What a node's answer to a kind said means for what is said next. */
export type UnlikeAnswer =
	/** It was counted, or the answer says nothing to act on. */
	| "counted"
	/** The node counts no more of this kind from this session today. */
	| "uncounted"
	/** The node is from before the ask, and counts none. */
	| "untaken";

/** Reads a node's answer to a kind said. */
export function unlikeAnswered(line: string): UnlikeAnswer {
	let reply: unknown;
	try {
		reply = JSON.parse(line);
	} catch {
		return "counted";
	}
	if (!isRecord(reply)) return "counted";
	if (typeof reply.Err === "string") {
		return reply.Err.startsWith(NO_SUCH_ASK) ? "untaken" : "counted";
	}
	return isRecord(reply.Ok) && isRecord(reply.Ok.Uncounted)
		? "uncounted"
		: "counted";
}

/** The UTC day `at` falls in, as a count of days. */
const dayOf = (at: number) => Math.floor(at / 86_400_000);

/** What a link keeps of the kinds it says, for one connection after another. */
export interface UnlikeSayer {
	/** Whether `kind` is still to be written to the node now. */
	says(kind: UnlikeKind): boolean;
	/** Take the node's answer to `kind`, said last. */
	answered(kind: UnlikeKind, line: string): void;
	/** The connection dropped: the node that answers next may be another. */
	dropped(): void;
}

/** Keeps which kinds a node no longer counts, by the clock `now` reads. */
export function createUnlikeSayer(now: () => number = Date.now): UnlikeSayer {
	let untaken = false;
	const past = new Map<UnlikeKind, number>();
	return {
		says(kind) {
			return !untaken && past.get(kind) !== dayOf(now());
		},
		answered(kind, line) {
			const answer = unlikeAnswered(line);
			if (answer === "untaken") untaken = true;
			if (answer === "uncounted") past.set(kind, dayOf(now()));
		},
		dropped() {
			untaken = false;
		},
	};
}
