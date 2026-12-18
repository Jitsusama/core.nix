/**
 * A session can stand parked here with no presence. After a carry back
 * to a room, the node's presence went away as the session parked, but
 * its marker stood and its holder waited. The next sweep took both
 * steer inboxes and a sender found only the record of its going.
 *
 * A marker says which addresses the session answers to. It says
 * nothing of groups it joined or work it holds, so this reading is
 * only for inboxes and direct sends, never published as a presence.
 */

import { type Parked, parkedSessionsRead } from "../internal/session/park.ts";
import {
	markerStandingAt,
	parkedPath,
} from "../internal/session/park-marker.ts";
import { isAddress } from "./address.ts";
import type { Presence } from "./presence.ts";

/**
 * The peers this boot's markers name. Nothing where a listing or a
 * passing fault leaves the set unknown: a sweep then keeps every inbox.
 */
export function markedPeers(folder?: string): Presence[] | undefined {
	const sessions = parkedSessionsRead(folder);
	if (sessions === undefined) return undefined;
	const marked: Presence[] = [];
	for (const session of sessions) {
		let marker: Parked | undefined;
		try {
			marker = markerStandingAt(parkedPath(session, folder));
		} catch {
			// A marker unread this once may name any of the inboxes.
			return undefined;
		}
		if (marker?.session !== session || !Array.isArray(marker.addresses))
			continue;
		const addresses = marker.addresses.filter(
			(address) => typeof address === "string" && isAddress(address),
		);
		if (addresses.length === 0) continue;
		marked.push({
			session,
			addresses,
			state: "parked",
			...(marker.paused === true ? { paused: true } : {}),
			groups: [],
			worksOn: "",
			owns: [],
			busy: false,
			at: marker.parkedAt,
		});
	}
	return marked;
}

/** A presence that arrived as a send was written takes precedence over its marker. */
export function withMarkedPeers(
	everyone: readonly Presence[],
	marked: readonly Presence[] = [],
): readonly Presence[] {
	if (marked.length === 0) return everyone;
	const listed = new Set(everyone.map((one) => one.session));
	return [...everyone, ...marked.filter((one) => !listed.has(one.session))];
}
