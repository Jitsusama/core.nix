/**
 * What a presence says of its session's run: that it ended, and
 * whether the process that holds it now is the one that said the
 * presence it starts from.
 *
 * A run is one stretch of a session in one process: from its peer
 * being made as pi takes the session up, to that process letting it
 * go by a park, an end or its own death. A reload makes the peer anew
 * inside a run and is no start of one.
 */

import { type Owner, sameProcess } from "../core/process/process.ts";

/** What a presence says of its session's run. */
export interface Run {
	/**
	 * When its session ended for good, as an ISO time: put down, or
	 * switched away from, rather than parked, reloaded or killed. Its
	 * presence stays a day so senders hear it ended, and this tells that
	 * from a crash, which leaves none (health's agents that died).
	 */
	readonly ended?: string;
}

/** What a presence read from disk says of its run, held to its shape. */
export function runSaid(one: Record<string, unknown>): Run {
	return typeof one.ended === "string" && one.ended !== ""
		? { ended: one.ended }
		: {};
}

/** What of the presence a start finds says which run it was said in. */
interface Before {
	readonly state?: string;
	readonly owner?: Pick<Owner, "pid" | "startedAt">;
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
