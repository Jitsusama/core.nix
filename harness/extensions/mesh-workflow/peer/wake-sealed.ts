/**
 * The mesh's answer to a sealer asking it to wake what is parked on a
 * sealed hypha (lib/internal/session/sealed-parks.ts): each session
 * whose presence says it is parked on one of the hyphae sealed is sent
 * the ask an ending session is sent, as a question at the address only
 * it has.
 *
 * A question, since it is the one word every sealer may say and every
 * waker takes. A session on a worker machine may say no pivot, which
 * its node refuses after the send returned; a pivot carried in from a
 * worker machine wakes nobody at home; and a pivot gives a woken
 * session a turn only where its orchestrator sent it. A question to a
 * session's own address wakes it on a worker machine and at home, from
 * either, and gives it a turn. The ask is the one a session whose
 * hypha ended puts to itself (quest-workflow's ends-with-quest.ts),
 * so the turn the wake costs is the one its necromass
 * line would have cost anyway: woken, the session writes its line,
 * finds its hypha ended at its next look and ends itself at the one
 * after. Its words say to disregard it where the hypha reads open
 * again, since nothing else takes the ask back.
 *
 * It reads presences, not this machine's markers alone, so a session
 * parked on another machine is asked where this one holds its whole
 * presence; one known here only as passed on by a third machine says
 * no hypha and is not. Of this machine's own it asks only one a marker
 * of this boot still says is parked, as every other waker does: a park
 * lasts as long as its boot, and its presence says parked long after.
 * One whose marker names a wake file the sealer already woke by it.
 */

import { ownWordsAsk } from "../../../lib/internal/quest/sessions/necromass.ts";
import type {
	FarPark,
	SealedParksAsk,
} from "../../../lib/internal/session/sealed-parks.ts";
import { sessionAddress } from "../../../lib/mesh/address.ts";
import { homeOf } from "../../../lib/mesh/group.ts";
import { senderIdentity } from "../../../lib/mesh/message.ts";
import { saysParked } from "../../../lib/mesh/parked.ts";
import type { Peer } from "../../../lib/mesh/peer.ts";
import type { Presence } from "../../../lib/mesh/presence.ts";
import type { Transport } from "../../../lib/mesh/transport.ts";

/** What this machine's markers say of a session parked here. */
export type ParkedHere = "by-file" | "by-message" | undefined;

/** The words its ending's ask is sent with, for the session that sealed. */
function askOf(sealer: string, how: string, hypha: string): string {
	return [
		ownWordsAsk(
			`${sealer}, which ${how} its hypha ${hypha}; where that hypha reads open again as you read this, disregard this and carry on`,
		),
		"Put as a question only so that it wakes you: the line is its answer, and nothing more is owed.",
	].join("\n");
}

/**
 * Whether `one` is a session to send its ending's ask: parked on a
 * hypha `ask` names, not ended, not the sealer, listing the address
 * only it has, and, where it is this machine's, still parked by a
 * marker that names no wake file.
 */
function isFarPark(
	one: Presence,
	ask: SealedParksAsk,
	sealer: string,
	parkedHere: (session: string) => ParkedHere,
): one is Presence & { quest: string } {
	if (one.quest === undefined || !ask.ids.includes(one.quest)) return false;
	if (!saysParked(one) || one.ended !== undefined) return false;
	if (one.session === sealer) return false;
	// The address is worked out from its id, so a presence that doesn't
	// list it may be another session's under a borrowed id.
	const own = sessionAddress(one.session).toLowerCase();
	if (!one.addresses.some((address) => address.toLowerCase() === own))
		return false;
	return one.machine !== undefined || parkedHere(one.session) === "by-message";
}

/**
 * Send each session parked on a hypha `ask` names its ending's ask,
 * and fill `ask` with whom it was sent to and whom it could not be.
 * `parkedHere` says what this machine's markers say of one of its own.
 * With no peer the ask is left unfilled, so its asker reads that
 * nobody answered. It never throws: a send the mesh refuses is said,
 * and the rest are still asked.
 */
export function wakeSealed(
	peer: Pick<Peer, "signature" | "session"> | undefined,
	transport: Pick<Transport, "send">,
	ask: SealedParksAsk,
	everyone: readonly Presence[],
	parkedHere: (session: string) => ParkedHere = () => undefined,
): void {
	if (!peer) return;
	const asked: FarPark[] = [];
	const refused: FarPark[] = [];
	for (const one of everyone) {
		if (!isFarPark(one, ask, peer.session, parkedHere)) continue;
		const far: FarPark = {
			session: one.session,
			name: one.addresses[0] ?? sessionAddress(one.session),
			hypha: one.quest,
		};
		try {
			transport.send({
				from: peer.signature,
				// Its own address, never one its hypha may hand to another.
				to: [homeOf(sessionAddress(one.session))],
				intent: "question",
				text: askOf(peer.signature, ask.how, one.quest),
				...senderIdentity(),
			});
			asked.push(far);
		} catch {
			// A mesh that can't be written to now: said, so the sealer
			// names the session that sleeps on.
			refused.push(far);
		}
	}
	ask.asked = asked;
	ask.refused = refused;
}
