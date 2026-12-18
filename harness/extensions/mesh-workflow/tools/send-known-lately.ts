/**
 * The addresses no presence names now that a send writes to all the
 * same, since this mesh heard from each within the hour: what is
 * written to one is read once its peer shows again (send.ts).
 */

import { GONE_FOR_MS } from "../../../lib/mesh/gone-elsewhere.ts";
import { homeOf } from "../../../lib/mesh/group.ts";
import { senderOf, stampedAt } from "../../../lib/mesh/transport.ts";
import type { Local } from "./local.ts";

/** How long ago an address may last have spoken and still be written to with no presence. */
const SPOKE_LATELY_MS = 60 * 60 * 1000;

/**
 * How far ahead of this machine's clock a message may be stamped and
 * still count as speech: one stamped further ahead, by a clock gone
 * wrong or on purpose, would speak for its address for as long as it
 * was ahead.
 */
const SPOKE_AHEAD_MS = 60 * 1000;

/** How many of an address's latest messages are read to find one of its own. */
const MOST_READ_FOR_SPEECH = 8;

/**
 * The homes among `unnamed`, which no presence names now, that are
 * known here all the same: an address that sent one of the latest
 * messages this mesh holds within the hour, unless the node has kept
 * its session as gone since then for {@link GONE_FOR_MS}. One that
 * never spoke, or spoke longer ago, is left to the refusal: a quest
 * above this peer's whose session is gone for good is better said as
 * nobody than waited on.
 *
 * Only a message said in this realm by that address counts: one that
 * crossed in from another realm lies here under its sender's address,
 * and what is written to it here is read by nobody, which is what the
 * refusal is for (2026-11-01). So the few messages whose ids name such
 * an address are read, newest first, and one that doesn't read, names
 * another sender or crossed in is passed over.
 *
 * The node's record that a session went is read with the grace a
 * hearer gives it: a node told that a presence ended keeps it as gone
 * from that moment, and a presence that blinks is told so each time.
 *
 * A presence file can be missing for a moment while its session lives.
 * On 7 December a room's node removed a hub's file and made it again
 * every few seconds (43 of 2,442 reads, 10 ms apart, found none), and
 * each send its seats made in a gap was refused as to an address nobody
 * goes by, the hub's own messages lying beside them. What is written to
 * such an address is read once its peer shows again, as an answer to a
 * sender with no presence is.
 */
export function knownLately(
	at: Pick<Local, "transport" | "goneElsewhere">,
	unnamed: readonly string[],
	now: number,
): string[] {
	if (unnamed.length === 0) return [];
	// The ids that name each of them as sender within the hour.
	const named = new Map<string, [number, string][]>();
	for (const id of at.transport.recentIds()) {
		const from = senderOf(id);
		const when = stampedAt(id);
		if (from === undefined || when === undefined) continue;
		if (when > now + SPOKE_AHEAD_MS || now - when > SPOKE_LATELY_MS) continue;
		const home = homeOf(from);
		if (!unnamed.includes(home)) continue;
		named.set(home, [...(named.get(home) ?? []), [when, id]]);
	}
	return unnamed.filter((home) => {
		const when = (named.get(home) ?? [])
			.sort(([a], [b]) => b - a)
			.slice(0, MOST_READ_FOR_SPEECH)
			.find(([, id]) => {
				const said = at.transport.read(id);
				return (
					said !== undefined &&
					homeOf(said.from) === home &&
					said.fromRealm === undefined
				);
			})?.[0];
		if (when === undefined) return false;
		const gone = at.goneElsewhere?.(home.slice(1));
		return gone === undefined || gone.at <= when || now - gone.at < GONE_FOR_MS;
	});
}
