/**
 * Whether a presence on disk is the one this process wrote: a peer
 * that finds another's in its place writes its own again.
 */

import type { Presence } from "./presence.ts";

/**
 * Whether a presence names the process and host this peer runs in: the
 * same owner pid, and the same host and conversation or none.
 */
export function heldAsSaid(
	presence: Presence,
	at: Pick<Presence, "owner" | "hosted">,
): boolean {
	return (
		presence.owner?.pid === at.owner?.pid &&
		presence.hosted?.host === at.hosted?.host &&
		presence.hosted?.conversation === at.hosted?.conversation
	);
}
