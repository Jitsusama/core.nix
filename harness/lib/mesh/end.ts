/**
 * Who may end whom.
 *
 * Joel, 4 November: "make sure we are closing any pi processes and/or
 * kitty windows that are no longer needed". A session ends itself once
 * its quest has ended (quest-workflow's ends-with-quest.ts); this is
 * for the rest, a session its orchestrator knows is done with, as the
 * 19 it ended by hand that day. Like a pivot, ending keeps its
 * authority only on the way down: the session playing an
 * orchestrator's role ends a session whose quest it orchestrates, on
 * this machine, and nobody else ends one at all. The process is the one
 * the session's presence names, judged by its start, so a pid the
 * kernel has since handed to something else is never signalled.
 */

import type { TickedOwner } from "../internal/process-ticks.ts";
import type { Presence } from "./presence.ts";

/** The session to end and the process holding it, or why it may not be. */
export type EndTarget =
	| {
			readonly address: string;
			readonly session: string;
			readonly owner: TickedOwner;
	  }
	| { readonly refused: string };

/**
 * What a refused own end ends on: the ways that still work. KP0L6A,
 * 14 December [ceaaa4bb]: a session refused its own end was left at
 * the refusal, and one whose hypha must stay open had no call to run.
 * A session a hold runs ends that hold by a command it runs itself,
 * though it holds no presence (mycelium's protocol, The Worker
 * Socket); the call is the last thing said and the one thing in
 * backticks, since a reader takes the first such for the call to run.
 * It is said of a pi of its own alone: a host's process is no one
 * conversation's to end.
 */
export const OWN_END_OTHERWISE =
	"its window or its holder ends it, or it ends itself once its hypha is autolysed or regressed, and, its hypha left open and what it holds put to its web first, a pi of its own that a hold runs ends by `mycelium holds self end`";

/**
 * The conversation the session running as `self`, by `address`, may
 * end of its own, among those `present`. WCJQSG, 1 December
 * [babe4600]: the missing door for a session with no orchestrator, and
 * a hub may tell a copy forked from it, in words, to end itself. One a
 * pi host holds is named with its host, which closes it. A pi of its
 * own is named by its process alone (no `session` in its owner), and
 * it is never signalled: it quits as it does once its quest has ended
 * (extensions/quest-workflow/ends-with-quest.ts). Until 16 December
 * 2026 that one was refused, so no cell on a cloud machine could end
 * itself unfinished and each waited on a lead's order or a hand.
 */
export function selfEndTarget(
	self: string,
	address: string,
	present: readonly Pick<
		Presence,
		"addresses" | "session" | "owner" | "machine" | "hosted"
	>[],
): EndTarget {
	const one = present.find((each) => each.session === self);
	// One whose presence doesn't read here may be in a host, so it is not
	// told it runs as a pi of its own (round 000014 on #2803, F1).
	if (!one) {
		return {
			refused: `this session's presence doesn't read here, so whether it runs in a pi host is not known and there is nothing to close; ${OWN_END_OTHERWISE}`,
		};
	}
	if (!one.owner) {
		return {
			refused: `this session's presence names no process, so there is nothing to close; ${OWN_END_OTHERWISE}`,
		};
	}
	if (!one.hosted) {
		// Named by its process alone, whatever host or conversation its
		// owner's file may carry: only `hosted` says it is in a host, so
		// its own end can never ask a host to close another conversation.
		const { host: _host, session: _session, ...process } = one.owner;
		return { address, session: one.session, owner: process };
	}
	return {
		address,
		session: one.session,
		owner: {
			...one.owner,
			host: one.hosted.host,
			session: one.hosted.conversation,
		},
	};
}

/**
 * The session the orchestrator heading `orchestrates`, running as
 * `self`, may end by `address`, among those `present`.
 */
export function endTarget(
	orchestrates: string | undefined,
	self: string,
	address: string,
	present: readonly Pick<
		Presence,
		"addresses" | "session" | "orchestratedBy" | "owner" | "machine" | "hosted"
	>[],
): EndTarget {
	if (orchestrates === undefined) {
		return {
			refused:
				"only an orchestrator ends a session, and this session plays no orchestrator's role. A session ends itself once its hypha is autolysed or regressed",
		};
	}
	const one = present.find((each) => each.addresses.includes(address));
	if (!one) {
		return {
			refused: `no session on the mesh goes by ${address}; mesh_groups lists who does`,
		};
	}
	if (one.session === self) {
		return {
			refused:
				"that is this session; autolyse its hypha and it ends itself once nothing is left in it",
		};
	}
	if (one.orchestratedBy !== orchestrates) {
		return {
			refused: `${address} is not in this orchestration, ${orchestrates}, so it is its own orchestrator's to end`,
		};
	}
	if (one.machine !== undefined) {
		return {
			refused: `${address} runs on ${one.machine}, and only its own machine can judge and end its process`,
		};
	}
	if (!one.owner) {
		return {
			refused: `${address}'s presence names no process, so there is nothing here to end`,
		};
	}
	return {
		address,
		session: one.session,
		owner: one.hosted
			? {
					...one.owner,
					host: one.hosted.host,
					session: one.hosted.conversation,
				}
			: one.owner,
	};
}
