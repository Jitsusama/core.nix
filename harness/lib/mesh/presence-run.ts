/**
 * What a presence says of its session's run: when it began, that it
 * ended, and whether the process that holds it now is the one that
 * said the presence it starts from.
 *
 * A run is one stretch of a session in one process: from its peer
 * being made as pi takes the session up, to that process letting it
 * go by a park, an end or its own death. A reload makes the peer anew
 * inside a run and is no start of one.
 *
 * When a run began is one instant, read as the run's first peer is
 * made and said in every presence of the run after, so a reader far
 * off tells a session it has met in this run from one that has begun
 * again by whether the word changed, and by no clock. It is a word to
 * compare and not a time to do sums on: a session's log may be older
 * by months. It never moves within a run, since a node weighs each
 * word of a presence that changes.
 */

import { type Owner, sameProcess } from "../core/process/process.ts";
import { zonedTimeOf } from "./zoned-time.ts";

/** What a presence says of its session's run. */
export interface Run {
	/**
	 * When the run it is said in began, as an ISO time in UTC to the
	 * millisecond: the same through a reload, and another once the
	 * session begins again, as by a resume, a host taking it up or a
	 * hold starting it. Missing from a peer whose harness says none.
	 */
	readonly began?: string;
	/**
	 * When its session ended for good, as an ISO time: put down, or
	 * switched away from, rather than parked, reloaded or killed. Its
	 * presence stays a day so senders hear it ended, and this tells that
	 * from a crash, which leaves none (health's agents that died).
	 */
	readonly ended?: string;
	/**
	 * Set where the end its session is making was chosen, by the
	 * session or its person (asks-ended.ts), and absent at every other:
	 * a signal, a stop, a carry, a begin-again, a park and a reload say
	 * `ended` too, or carry on. Said from the presence that no longer
	 * names the acts it held for its person's word, so what keeps their
	 * list lets those go on this word and on no other.
	 */
	readonly endChosen?: true;
}

/** What a presence read from disk says of its run, held to its shape. */
export function runSaid(one: Record<string, unknown>): Run {
	const began = zonedTimeOf(one.began);
	return {
		...(began === undefined ? {} : { began }),
		...(typeof one.ended === "string" && one.ended !== ""
			? { ended: one.ended }
			: {}),
		...(one.endChosen === true ? { endChosen: true as const } : {}),
	};
}

/** What of the presence a start finds says which run it was said in. */
interface Before extends Run {
	readonly session?: string;
	readonly state?: string;
	readonly owner?: Pick<Owner, "pid" | "startedAt">;
}

/** The session a peer is made for, and the process making it. */
interface Starting {
	readonly session: string;
	readonly owner?: Pick<Owner, "pid" | "startedAt">;
}

/**
 * When the run began that a peer made at `now` for `at` is part of:
 * what `before`, the presence it starts from, said, where that is the
 * session's own, said in this run and of no session that ended; and
 * `now` otherwise, the run beginning with this peer. A presence a log
 * rolled over from is another session's, and where the machine names
 * no process nothing tells a reload from a start, so each begins anew.
 */
export function beganKept(
	before: Before | undefined,
	at: Starting,
	now: number,
): string {
	const carriesOn =
		before?.session === at.session &&
		before.ended === undefined &&
		sameRun(before, at.owner);
	const kept = carriesOn ? zonedTimeOf(before?.began) : undefined;
	return kept ?? new Date(now).toISOString();
}

/**
 * Whether `owner`, the process making a peer, carries on the run the
 * presence `before` was said in: its own process, which a reload
 * leaves as it was, and not one a park ended. A process killed leaves
 * its presence as it stood, and a later one given its pid is told
 * apart by when it started.
 */
export function sameRun(
	before: Before | undefined,
	owner: Pick<Owner, "pid" | "startedAt"> | undefined,
): boolean {
	return (
		before?.state !== "parked" &&
		before?.owner !== undefined &&
		owner !== undefined &&
		before.owner.pid === owner.pid &&
		sameProcess(before.owner.startedAt, owner.startedAt)
	);
}
