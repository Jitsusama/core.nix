/**
 * A bearing heard is kept on this peer's machine, for a peer joining
 * its group here later to be handed whole (lib/mesh/bearing.ts).
 *
 * Every message a peer takes is asked whether it lays one, and nearly
 * none does. Whether another's keeper still stands is read from the
 * peers on the mesh, and listing them stats each presence on the
 * machine and parses each laid anew: on 18 December, on a machine
 * holding 511, that listing was 1.3 of the 1.7 processor seconds an
 * hour a resting session's hearing took, made for every message that
 * reached it. So they are listed only once a laying asks whether the
 * keeper of the bearing kept stands, which one that lays none, a
 * group's first and its own keeper's next never do.
 */

import {
	bearingsIn,
	keeperStands,
	keepHeard,
} from "../../../lib/mesh/bearing.ts";
import { hears } from "../../../lib/mesh/group.ts";
import type { Message } from "../../../lib/mesh/message.ts";
import { hasStopped, type MeshState } from "./mesh.ts";

/**
 * Keep the bearing `message` lays in a group this peer hears, never
 * one from a peer it stopped. Its keeper stands while its session is
 * counted live, as the tool that lays one counts it: a presence file
 * alone outlasts its session.
 */
export function keepBearingHeard(m: MeshState, message: Message): void {
	if (!m.peer || hasStopped(m, message)) return;
	const groups = m.peer.groups;
	keepHeard(
		bearingsIn(m.paths.mesh),
		message,
		(kept, next) =>
			keeperStands(
				m.presences.all().filter((one) => m.live?.has(one.session) ?? true),
			)(kept, next),
		(group) => hears(groups, group),
	);
}
