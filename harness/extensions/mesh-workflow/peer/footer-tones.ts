/**
 * A session's footer on its way to its presence, its tones said only
 * as a try read back from its own node (lib/mesh/footer-tone.ts says
 * why and what a try costs), and who draws its line told only by
 * what that node is read to hold (lib/mesh/footer-laid.ts).
 *
 * The node is read where this session can reach it: at the door a
 * worker machine names for its sessions, which can't open the node's
 * own socket there, and at the node's own socket anywhere else. A
 * door reads only for a hold its node keeps: one it refuses is a
 * read nobody answered, so pi draws and no tone is said.
 */

import {
	type SaidFooter,
	sayFooterLaid,
} from "../../../lib/internal/session/footer.ts";
import { sessionAddress } from "../../../lib/mesh/address.ts";
import { laidWatcher, windowsDrawAt } from "../../../lib/mesh/footer-laid.ts";
import {
	cellFooterAt,
	socketMade,
	tonePasses,
	toneTrier,
} from "../../../lib/mesh/footer-tone.ts";
import { nodeSocket } from "../../../lib/mesh/node.ts";
import type { Peer } from "../../../lib/mesh/peer.ts";
import { workerSocket } from "../../../lib/mesh/worker-socket.ts";
import type { MeshState } from "./mesh.ts";

/**
 * The socket this session reads its own cell at: the door its machine
 * names for its sessions, where it names one, else its node's own.
 */
function cellSocket(env: NodeJS.ProcessEnv): string | undefined {
	return workerSocket(env) ?? nodeSocket(env);
}

/**
 * Say `footer` for `peer`: with its tones only once a try at the node
 * behind this session's socket passed, and with none before, where a
 * try failed, or where no socket is there. One trier serves a peer,
 * so a session started next in this process, or the same one started
 * again, tries for itself and says through the peer that stands.
 * Who draws the line is said on the bus, which is the word the status
 * line stands its own line down on: that pi does as the peer takes
 * such a footer, and that its windows do only once the node is read
 * to hold one. A try's footer is one a node may drop whole, so pi
 * is said to draw until the try is over.
 */
export function offerFooter(
	m: MeshState,
	peer: Peer,
	footer: SaidFooter,
): void {
	if (m.tones?.peer !== peer) {
		m.tones?.trier.stop();
		m.tones?.laid.stop();
		// Its addresses are read at each ask: a quest loaded later adds one.
		const addresses = () => [...peer.addresses, sessionAddress(peer.session)];
		const node = () => socketMade(cellSocket(m.env));
		const later = (afterMs: number, run: () => void) => {
			const timer = setTimeout(run, afterMs);
			timer.unref?.();
			return () => clearTimeout(timer);
		};
		const laid = laidWatcher({
			read: () => windowsDrawAt(cellSocket(m.env), addresses(), peer.session),
			node,
			later,
			tell: (drawn) => sayFooterLaid(m.pi.events, peer.session, drawn),
		});
		m.tones = {
			peer,
			laid,
			trier: toneTrier({
				say: (said, trying) => {
					if (m.peer !== peer) return;
					peer.setFooter(said);
					laid.said(trying === true || said.drawn);
				},
				read: () => cellFooterAt(cellSocket(m.env), addresses(), peer.session),
				node,
				later,
				passes: tonePasses,
			}),
		};
	}
	m.tones.trier.offer(footer);
}
