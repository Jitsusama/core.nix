/**
 * The mesh's answer to a sealer asking it to wake what is parked on a
 * sealed hypha (lib/internal/session/sealed-parks.ts): each session
 * whose presence says it is parked on one of the hyphae sealed is sent
 * the ask an ending session is sent, as a pivot at the address only it
 * has.
 *
 * A pivot reaching a parked session gives it a turn, so its node wakes
 * it, on a worker machine and at home alike (mycelium's `gives_turn`).
 * The ask is the one mesh_end sends (tools/end.ts), so the turn the
 * wake costs is the one its necromass line would have cost anyway:
 * woken, the session writes its line, finds its hypha ended at its
 * next look and ends itself at the one after.
 *
 * It reads presences, not this machine's markers, so a session parked
 * on any machine of the realm is asked. One the sealer already woke by
 * its wake file is left to that wake, which ends it by its own looks.
 */

import { ownWordsAsk } from "../../../lib/internal/quest/sessions/necromass.ts";
import type { SealedParksAsk } from "../../../lib/internal/session/sealed-parks.ts";
import { sessionAddress } from "../../../lib/mesh/address.ts";
import { homeOf } from "../../../lib/mesh/group.ts";
import { senderIdentity } from "../../../lib/mesh/message.ts";
import { saysParked } from "../../../lib/mesh/parked.ts";
import type { Peer } from "../../../lib/mesh/peer.ts";
import type { Presence } from "../../../lib/mesh/presence.ts";
import type { Transport } from "../../../lib/mesh/transport.ts";

/**
 * Send each session parked on a hypha `ask` names its ending's ask,
 * and fill `ask` with whom it was sent to and whom it could not be, as
 * each signs. `wokenByFile` says which the sealer woke by a wake file
 * here, which are left be. With no peer the ask is left unfilled, so
 * its asker reads that nobody answered. It never throws: a send the
 * mesh refuses is said, and the rest are still asked.
 */
export function wakeSealed(
	peer: Pick<Peer, "signature" | "session"> | undefined,
	transport: Pick<Transport, "send">,
	ask: SealedParksAsk,
	everyone: readonly Presence[],
	wokenByFile: (session: string) => boolean = () => false,
): void {
	if (!peer) return;
	const asked: string[] = [];
	const refused: string[] = [];
	for (const one of everyone) {
		const hypha = one.quest;
		if (hypha === undefined || !ask.ids.includes(hypha)) continue;
		if (!saysParked(one) || one.ended !== undefined) continue;
		if (one.session === peer.session || wokenByFile(one.session)) continue;
		const name = one.addresses[0] ?? sessionAddress(one.session);
		try {
			transport.send({
				from: peer.signature,
				// Its own address, never one its hypha may hand to another.
				to: [homeOf(sessionAddress(one.session))],
				intent: "pivot",
				text: ownWordsAsk(
					`${peer.signature}, which ${ask.how} its hypha ${hypha}`,
				),
				...senderIdentity(),
			});
			asked.push(name);
		} catch {
			// A mesh that can't be written to now: said, so the sealer
			// names the session that sleeps on.
			refused.push(name);
		}
	}
	ask.asked = asked;
	ask.refused = refused;
}
