/**
 * The road harness code puts words to one cell by, by its address,
 * without a model's tool call.
 *
 * The seal of a hypha puts what it leaves unticked to the cell that
 * asked for it (lib/internal/quest/documents/unticked-at-seal.ts), and
 * a session that seals its hypha often ends in the same turn, so no
 * model's call can be counted on to say it. The mesh extension answers
 * here for whatever asks, over the session's bus, as it does for a
 * need (need-road.ts): the asker imports nothing of the mesh
 * extension, and a session off the mesh has no road, which its asker
 * says rather than sending nowhere.
 */

import type { EventBus } from "@earendil-works/pi-coding-agent";
import type { NeedWent } from "./need-road.ts";

/** What is put: the cell it goes to, by its address, and its text. */
export interface AddressPut {
	readonly to: string;
	readonly text: string;
}

/** Puts words to one cell as this session; answers what became of them. */
export type AddressRoad = (put: AddressPut) => Promise<NeedWent>;

/** The channel a road is asked for on. */
const ADDRESS_ROAD_ASK = "agentic-harness.pi/mesh/address-road";

/** The road, if the session is on the mesh, found now. */
export function findAddressRoad(
	bus: Pick<EventBus, "emit">,
): AddressRoad | undefined {
	let found: AddressRoad | undefined;
	bus.emit(ADDRESS_ROAD_ASK, (road: AddressRoad) => {
		found ??= road;
	});
	return found;
}

/**
 * Answer every asker with the road `open` gives at that moment, which
 * is none while the session is off the mesh. Returns a disposer.
 */
export function announceAddressRoad(
	bus: EventBus,
	open: () => AddressRoad | undefined,
): () => void {
	return bus.on(ADDRESS_ROAD_ASK, (answer) => {
		const road = open();
		if (road !== undefined && typeof answer === "function") answer(road);
	});
}
