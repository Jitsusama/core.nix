/**
 * What a message landing is to the peers here other than the one
 * hearing it: whether its file's name says it is nobody's here, so it
 * is passed by unread, and the parked peer it wakes when a node carried
 * it in.
 *
 * Every session hears every file land, so what it does for a file
 * that is another's is done once a session for each. Both answers
 * here start from what is kept of the parked peers' hearing
 * (lib/mesh/parked-here.ts), so a landing that is no parked peer's
 * walks nothing; nor does news that answers nothing, which wakes
 * nobody whoever hears it.
 */

import { hosted } from "../../../lib/core/session/index.ts";
import {
	askWakeForMessage,
	isParked,
	parkedSessions,
} from "../../../lib/internal/session/park.ts";
import { homeOf } from "../../../lib/mesh/group.ts";
import { hearersOf, namesOneOf } from "../../../lib/mesh/hearers.ts";
import type { Message } from "../../../lib/mesh/message.ts";
import {
	couldWake,
	parkedAmong,
	wakeForCarriedIn,
} from "../../../lib/mesh/parked.ts";
import { parkedHere } from "../../../lib/mesh/parked-here.ts";
import type { MeshState } from "./mesh.ts";

/** Wakes kept to tell a later ask from a first, before they are let go. */
const MOST_ASKED = 1000;

/**
 * The parked peers each message carried in was asked to wake, by any
 * hearing in this process: every running peer judges every arrival, and
 * a host runs many, whose holder would otherwise be asked the same wake
 * once a conversation.
 */
const askedWakes = new Set<string>();

/** Ask `session`'s holder to wake it for `messageId`, once a process. */
function askWakeOnce(session: string, messageId: string): void {
	const asked = `${session} ${messageId}`;
	if (askedWakes.has(asked)) return;
	askWakeForMessage(session, messageId);
	if (askedWakes.size >= MOST_ASKED) askedWakes.clear();
	askedWakes.add(asked);
}

/** What a landing is to the other peers here, for the peer `m` is. */
export function createElsewhere(
	m: Pick<MeshState, "peer" | "presences" | "transport">,
) {
	const parked = parkedHere(m.presences);

	/**
	 * Whether the file of the message `id` is nobody's here by its name
	 * alone: the id names the only peers its message concerns
	 * (lib/mesh/hearers.ts), and neither this peer nor one parked here
	 * is among them. Never so for an id that names nobody, as a session
	 * on an older harness mints, or where the parked can't be told.
	 */
	const isNobodysHere = (id: string): boolean => {
		const named = hearersOf(id);
		const own = m.peer?.listener;
		if (named === undefined || own === undefined) return false;
		if (namesOneOf(named, [...own.groups, ...own.addresses.map(homeOf)])) {
			return false;
		}
		return !parked.mayHear(named.map(homeOf));
	};

	/**
	 * Wakes the parked peers here that a message carried in gives a turn.
	 * It takes a peer running here to hear it land. On a machine whose
	 * every session is parked nothing here hears it: that waits on the
	 * node writing the wake as it carries the message in (KP0L6A's
	 * mycelium change), and until then on the machine's next start.
	 */
	const wakeFor = (message: Message): void => {
		try {
			// News that answers nothing wakes nobody, so nothing is read
			// for it. What is kept says only that a message reaches no
			// parked peer; one it may reach is judged afresh.
			if (!couldWake(message) || !parked.mayHear(message.to)) return;
			wakeForCarriedIn(
				message,
				// A plain pi lists the markers and stats each parked peer's
				// file; a host answers every presence from memory.
				parkedAmong(
					m.presences,
					hosted() === undefined ? () => parkedSessions() : undefined,
				),
				// Kept parses, a stat a file (a host's mirror on a host).
				() => m.presences.all(),
				(id) => m.transport.read(id),
				isParked,
				askWakeOnce,
				(addresses) => m.transport.lastRead(addresses),
			);
		} catch {
			// Every running peer judges this arrival, so another may wake for
			// it; unwoken, it is read at the parked peer's next start.
		}
	};

	return {
		isNobodysHere,
		wakeFor,
		/**
		 * The minute's look: what is kept of the parked is read afresh, for
		 * a presence rewritten under markers that stand as they were, and
		 * a parked session still without one is from now heard by its marker.
		 */
		lookedAround: () => parked.forget(),
	};
}
