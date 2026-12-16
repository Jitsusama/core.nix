/**
 * What a session ends: itself, and no other.
 *
 * Joel, 4 November: "make sure we are closing any pi processes and/or
 * kitty windows that are no longer needed". A session ends itself once
 * its quest has ended (quest-workflow's ends-with-quest.ts), and with
 * its work unfinished by mesh_end on its own address. Until 16
 * December a session marked an orchestrator also ended the sessions
 * under its mark on its machine; no session orders another's end now,
 * so nothing here finds a target for one. The process is the one the
 * session's presence names, judged by its start, so a pid the kernel
 * has since handed to something else is never signalled.
 */

import type { TickedOwner } from "../internal/process-ticks.ts";
import type { Presence } from "./presence.ts";

/** The session ending itself and the process holding it, or why it can't. */
export type EndTarget =
	| {
			readonly address: string;
			readonly session: string;
			readonly owner: TickedOwner;
	  }
	| { readonly refused: string };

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
			refused:
				"this session's presence doesn't read here, so whether it runs in a pi host is not known and there is nothing to close; its window or its holder ends it, or it ends itself once its quest is concluded or retired",
		};
	}
	if (!one.owner) {
		return {
			refused:
				"this session's presence names no process, so there is nothing to close",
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
