/**
 * What the mesh tells a quest's own web by itself when the quest has
 * spent past a bar with nothing of it on a machine the person works
 * at: the one line, as lib/mesh/past-the-bar.ts words it.
 *
 * A quest's web is the group its work puts its sessions in,
 * `#quest/<id>` (lib/mesh/scope.ts), which reaches every session on
 * the quest and on the quests under it, on any machine, and nobody
 * wider. The line goes there and nowhere else: never to the person,
 * who reads each quest's row where they already look, and never up to
 * an orchestrator, since a quest's row is its own cell's and its
 * web's to act on (FZ9MFJ's "A Web, Not a Funnel"). A session on no
 * quest has no web and tells nobody.
 *
 * It is an fyi, so it starts no turn, and it says who did not write
 * it: a peer reads it as a count the mesh read, not as its sender's
 * judgement.
 */

import type { PastBar } from "../../lib/internal/session/past-bar.ts";
import type { Message } from "../../lib/mesh/message.ts";
import { senderIdentity } from "../../lib/mesh/message.ts";
import type { Peer } from "../../lib/mesh/peer.ts";
import type { Transport } from "../../lib/mesh/transport.ts";

/** What every quest's group opens with (lib/mesh/scope.ts). */
const QUEST_GROUP = "#quest/";

/**
 * Tell the web of `peer`'s own quest the line `past` carries, as an
 * fyi signed by `peer`: nothing where `past` is another session's, or
 * where the peer's work puts it in no quest's group.
 */
export function tellQuestWeb(
	peer: Pick<Peer, "signature" | "session" | "scopes">,
	transport: Pick<Transport, "send">,
	past: PastBar,
): Message | undefined {
	if (past.session !== peer.session) return undefined;
	const group = peer.scopes.find((scope) => scope.startsWith(QUEST_GROUP));
	if (!group) return undefined;
	return transport.send({
		from: peer.signature,
		to: [group],
		intent: "fyi",
		text: `${past.said} Read by the mesh from the ledger and the node, not written by ${peer.signature}; it asks nothing.`,
		...senderIdentity(),
	});
}
