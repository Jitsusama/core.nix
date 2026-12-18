/**
 * This peer's road for words the harness itself puts to one cell by
 * its address (lib/mesh/address-road.ts): the road mesh_send takes to
 * a peer's address, with no model's call between.
 *
 * It goes as a finding. The one sender so far is the seal of a hypha,
 * which puts what it leaves unticked to the cell that asked for it,
 * and a session that seals its hypha may end in the same turn: a
 * question would wait on a cell that has gone, and a finding owes its
 * sender no answer. It answers no question this peer took up either,
 * whoever it reaches. Whatever the send answers, sent or refused, is
 * handed back as it was said, so the asker can keep where the words
 * went or why they went nowhere.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { isAddress } from "../../../lib/mesh/address.ts";
import { announceAddressRoad } from "../../../lib/mesh/address-road.ts";
import type { Local } from "../tools/local.ts";
import { send } from "../tools/send.ts";
import { wentAs } from "./need-road.ts";

/**
 * Answer the session's askers with this peer's road, while it is a
 * peer. It listens as long as the bus lasts, as the mesh's other
 * answers on it do: once the session is no peer it has no road to
 * give, and answers nobody.
 */
export function openAddressRoad(
	pi: ExtensionAPI,
	local: () => Local | undefined,
): void {
	if (!pi.events) return;
	announceAddressRoad(pi.events, () => {
		const at = local();
		if (at === undefined) return undefined;
		return async (put) => {
			// One cell by its address, and nothing else `to` can name: a
			// group, a list, the person or a need has a road of its own.
			if (!isAddress(put.to)) {
				return {
					sent: false,
					reached: [],
					said: `Not sent: «${put.to}» is no cell's address, and this road goes to one cell by its address.`,
				};
			}
			return wentAs(
				await send(at, {
					to: put.to,
					intent: "finding",
					text: put.text,
					answersNothing: true,
				}),
			);
		};
	});
}
