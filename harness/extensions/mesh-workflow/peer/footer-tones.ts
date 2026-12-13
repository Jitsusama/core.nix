/**
 * A session's footer on its way to its presence, its tones said only
 * as a try read back from its own node (lib/mesh/footer-tone.ts says
 * why and what a try costs).
 */

import {
	type SaidFooter,
	sayFooterLaid,
} from "../../../lib/internal/session/footer.ts";
import { sessionAddress } from "../../../lib/mesh/address.ts";
import {
	cellFooterAt,
	socketMade,
	toneTrier,
} from "../../../lib/mesh/footer-tone.ts";
import { nodeSocket } from "../../../lib/mesh/node.ts";
import type { Peer } from "../../../lib/mesh/peer.ts";
import type { MeshState } from "./mesh.ts";

/**
 * Say `footer` for `peer`: with its tones only once a try at the node
 * behind this session's socket passed, and with none before, where a
 * try failed, or where no socket is there. One trier serves a peer,
 * so a session started next in this process, or the same one started
 * again, tries for itself and says through the peer that stands.
 * Each footer the peer took is said on the bus in turn, which is the
 * word the status line stands its own line down on.
 */
export function offerFooter(
	m: MeshState,
	peer: Peer,
	footer: SaidFooter,
): void {
	if (m.tones?.peer !== peer) {
		m.tones?.trier.stop();
		m.tones = {
			peer,
			trier: toneTrier({
				say: (said) => {
					if (m.peer !== peer) return;
					peer.setFooter(said);
					sayFooterLaid(m.pi.events, peer.session, said.drawn);
				},
				// Its addresses are read at each ask: a quest loaded later adds one.
				read: () =>
					cellFooterAt(
						nodeSocket(m.env),
						[...peer.addresses, sessionAddress(peer.session)],
						peer.session,
					),
				node: () => socketMade(nodeSocket(m.env)),
				later: (afterMs, run) => {
					const timer = setTimeout(run, afterMs);
					timer.unref?.();
					return () => clearTimeout(timer);
				},
			}),
		};
	}
	m.tones.trier.offer(footer);
}
