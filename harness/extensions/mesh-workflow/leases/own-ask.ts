/**
 * The claim a carry the session asked of itself sets aside: that of
 * the background command that asked it.
 *
 * A command handed to the background claims heavy work, and a claim
 * refuses an ordered carry (heavy-calls.ts). A session that asks its
 * own carry from the background, as `sleep 75; mycelium carry QUEST
 * --to MACHINE --itself --why WORDS` does so that it rests when its
 * node tells it, held that claim as its carry looked, so the command
 * that asked the carry was the heavy work that refused it: three of
 * six such carries on 18 December 2026, among them sessions leaving
 * machines that must seat none.
 *
 * So the claim of each job judged, by its whole command as it was
 * handed off, to only wait and ask the session's own carry
 * (lib/internal/priority/asks-carry.ts) is kept by call, and a carry
 * the session asked of itself counts none of them. The claim itself
 * stands, on every peer's board and against a carry its node chose,
 * which would stop an asking the session has yet to make. Any other
 * command's claim holds the session's own carry as before, a later
 * command's under the same job's name included, and so does a claim
 * one of its hands holds, whose jobs are named apart from its own.
 *
 * The carry's close stops the command, as it stops a wait, and its
 * end is left for the session to read where it lands
 * (peer/carry-stops.ts).
 *
 * Known wrongs: a command known only by a label cut short, as one
 * taken up after a host's restart is, can't be read as an asking, so
 * its claim refuses as before; and which command asked the carry
 * that came is not told apart from another that only waits and asks
 * one, so each is set aside, and each is stopped and named.
 */

import { sessionAddress } from "../../../lib/mesh/address.ts";
import type { Lease } from "../../../lib/mesh/lease.ts";
import type { OrderedCarry } from "../../../lib/mesh/steer-who.ts";

/**
 * Whether the carry `going` is `session`'s own asking: marked so by
 * its inbox, or stamped with the address the session always has
 * (ordered-carry.ts's `wordsOf`).
 */
function askedOfItself(
	going: Partial<Pick<OrderedCarry, "by" | "itself">> | undefined,
	session: string,
): boolean {
	if (going?.itself === true) return true;
	return going?.by?.toUpperCase() === sessionAddress(session);
}

/**
 * What tells the claims the carry `going` sets aside among those
 * `session` itself holds: each of `asking`, the claims of the jobs
 * judged to only wait and ask its own carry, where the session asked
 * the carry of itself; nothing where it didn't, or where no such job
 * is out.
 */
export function ownAskAside(
	going: Partial<Pick<OrderedCarry, "by" | "itself">> | undefined,
	session: string,
	asking: Iterable<string> | undefined,
): ((lease: Lease) => boolean) | undefined {
	if (asking === undefined || !askedOfItself(going, session)) return undefined;
	const claims = new Set(asking);
	if (claims.size === 0) return undefined;
	return (lease) => lease.kind === "heavy" && claims.has(lease.subject);
}
