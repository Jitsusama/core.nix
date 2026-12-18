/**
 * The parked peer and the message sent to it that the parked-peer
 * tests build on: waking it, pausing it, a presence its host speaks
 * for, and a message carried in from another machine.
 */

import type { Message } from "../../../../lib/mesh/message.ts";
import type { Presence } from "../../../../lib/mesh/presence.ts";

export const parked: Presence = {
	session: "s-parked",
	addresses: ["85PKB2", "8859FF67"],
	groups: ["#quest/wcjqsg"],
	worksOn: "The Harness, Part of the Machine",
	owns: ["agentic-harness.pi"],
	busy: false,
	state: "parked",
	at: "2026-11-06T16:00:00.000Z",
};

/** A question 80ECO2 put to the parked peer, changed by `over`. */
export function message(over: Partial<Message> = {}): Message {
	return {
		v: 1,
		id: "2-80ECO2-1-aaaa",
		at: "2026-11-06T16:05:00.000Z",
		from: "80ECO2",
		to: ["@85PKB2"],
		text: "by when can you land it?",
		intent: "question",
		pid: 7,
		...over,
	};
}

/** A reader that finds nothing. */
export const nothing = () => undefined;
