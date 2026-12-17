/**
 * The sessions a node holds only a relayed record of. Such a session
 * runs on another machine, as a cloud machine's does where a laptop's
 * node lists it: the node keeps its record whole, and the record's
 * presence says the machine it was relayed from, `relayedFrom`, which
 * no machine's own word of its session says. The node's row of the
 * session's cell bears no such mark, so an ask is known as one of
 * these by its session's id.
 *
 * This machine's node takes no answer to such an ask: it is answered
 * on the machine the session runs on. So it is drawn as answered
 * there, and offers no answer here.
 */

import { isRecord } from "../internal/record.ts";
import type { Need } from "./needs.ts";
import { oneLine } from "./one-line.ts";
import { sessionsOf } from "./sessions-listed.ts";

/**
 * The sessions of the node's `listing` it holds only a relayed record
 * of, each by its id with the machine it was relayed from; nothing
 * where the listing is no list of the node's sessions.
 */
export function relayedSessions(
	listing: string,
): ReadonlyMap<string, string> | undefined {
	const sessions = sessionsOf(listing);
	if (sessions === undefined) return undefined;
	const relayed = new Map<string, string>();
	for (const session of sessions) {
		if (!isRecord(session) || !isRecord(session.presence)) continue;
		const { id, presence } = session;
		const from = presence.relayedFrom;
		if (typeof id !== "string" || id === "") continue;
		if (typeof from !== "string" || from.trim() === "") continue;
		// Another machine wrote it, so it is held to a line.
		relayed.set(id, oneLine(from));
	}
	return relayed;
}

/**
 * `needs`, each ask of a session among `relayed` said as answered on
 * that session's machine, with the answers it offers left out: none of
 * them can be given here. Its wait and its words stand as they were.
 */
export function answeredElsewhere(
	needs: readonly Need[],
	relayed: ReadonlyMap<string, string>,
): Need[] {
	return needs.map((need) => {
		const on =
			need.session === undefined ? undefined : relayed.get(need.session);
		if (on === undefined) return need;
		const { choices: _offered, ...rest } = need;
		return { ...rest, answeredOn: on };
	});
}
