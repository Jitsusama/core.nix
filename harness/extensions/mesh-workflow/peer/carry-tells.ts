/**
 * How what a carry says reaches the session, in its own conversation
 * before that is carried; and what a carry reads and leaves of the
 * session's background jobs, with which of them its presence says a
 * carry loses nothing of.
 */

import type { EventBus, ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { findJobHost } from "../../../lib/jobs/host.ts";
import { leaveEnds } from "../../../lib/jobs/leaving.ts";
import { type JobWait, waitsOf } from "../../../lib/jobs/waits.ts";
import type { Peer } from "../../../lib/mesh/peer.ts";
import { claimedJob } from "../leases/heavy-calls.ts";
import type { OrderedCarryHost } from "../ordered-carry.ts";
import type { MeshState } from "./mesh.ts";

/** What a note a carry writes into its conversation is typed as. */
export const CARRY_NOTE = "mesh-carry-note";

/**
 * Writes a carry's note where `pi` talks: idle, pi logs it at once; in
 * a run it is written only once that run's turn ends, so nothing that
 * must be kept whatever the run does goes by it. It starts no turn
 * but where `asks`: a refusal only its session can end, which an idle
 * one would else read when its next turn came by itself
 * (refusal-kept.ts).
 */
export const carryNoteBy =
	(pi: Pick<ExtensionAPI, "sendMessage">) =>
	(text: string, asks = false): void =>
		pi.sendMessage(
			{ customType: CARRY_NOTE, content: text, display: true },
			{ triggerTurn: asks },
		);

/**
 * A carry's side of the session's background jobs. `stopping` is every
 * job still running: the carry names only those that read as waits,
 * since a fleet or a round is carried rather than stopped, so only a
 * shell job's label is read when its command wasn't kept among
 * `waiting`, the calls judged waits as they were handed off. A job its
 * keeper runs again where the session lands, as a timer is, is no
 * wait the carry stops for good, so it is named as none, and said
 * `again` for a carry that finds nothing was left of it. One among
 * `asking`, the claims of the calls judged as they were handed off to
 * only wait and ask the session's own carry, is said to ask. `leave`
 * asks the jobs' keeper to write the ends of those it stops; a session
 * that can't be named is asked of nobody.
 */
export function carryJobs(
	bus: EventBus,
	waiting: ReadonlyMap<string, string>,
	session: () => string | undefined,
	asking: ReadonlyMap<string, string> = new Map(),
): Required<Pick<OrderedCarryHost, "stopping" | "leave">> {
	return {
		stopping: () => {
			const waits = new Set(waiting.values());
			const asks = new Set([...asking.values()].map(claimedJob));
			return (findJobHost(bus)?.running?.() ?? []).map((job) => {
				const command = job.kind === "shell" && job.again !== true;
				return {
					id: job.id,
					label: job.label,
					waits: command ? waits.has(job.id) || undefined : false,
					...(job.again === true ? { again: true } : {}),
					...(command && asks.has(job.id) ? { asks: true } : {}),
				};
			});
		},
		leave: (ends) => {
			const id = session();
			return id === undefined ? undefined : leaveEnds(bus, id, ends);
		},
	};
}

/**
 * Says in `peer`'s presence the jobs its session waits on: `waits`, or
 * else those its job host holds now. `laidAgain` stays only on a job
 * among the calls judged waits whole as they were handed off, which
 * claim no lease (leases/heavy-calls.ts): any other command may hold a
 * lease by its kind, which refuses a carry whatever its label reads
 * as. A job is noted before its hand-off is answered, so its waits are
 * said again once its call is judged. It stays too on a job its job
 * host runs under a wait for word's kind, which claims no lease. And
 * on a job its host says is run again where the session lands, which
 * is a timer, such a wait for word or a watch's word: none claims a
 * lease, however a timer's call came to this runtime.
 */
export function waitsInPresence(
	m: Pick<MeshState, "pi" | "waitingCalls">,
	peer: Pick<Peer, "session" | "setWaits">,
	waits?: readonly JobWait[],
): void {
	const said =
		waits ?? (m.pi.events ? waitsOf(m.pi.events, peer.session) : undefined);
	if (!said) return;
	const claimsNone = new Set(m.waitingCalls.values());
	const running = m.pi.events ? findJobHost(m.pi.events)?.running?.() : [];
	for (const { id, kind, again } of running ?? [])
		if (kind === "sense" || again === true) claimsNone.add(id);
	peer.setWaits(
		said.map(({ laidAgain, ...wait }) =>
			laidAgain === true && claimsNone.has(wait.job)
				? { ...wait, laidAgain }
				: wait,
		),
	);
}
