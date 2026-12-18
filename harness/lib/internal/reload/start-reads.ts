/**
 * The folder a start made again on a room reads a conversation from.
 *
 * It stands apart from laid.ts because it asks pi where its own files
 * lie, and pi is an optional peer: a script plain node runs, as a
 * carry's arrival that lands a session parked, puts the asks of
 * laid.ts to its node and must reach no import of pi on the way
 * (tests/package/shipping/scripts-load-without-pi.test.ts).
 */

import { join } from "node:path";
import { getAgentDir } from "@earendil-works/pi-coding-agent";

/**
 * The folder a start made again on a room reads a conversation from:
 * pi's sessions folder itself, which a room's launcher names for every
 * start but a carry's arrival.
 */
export function roomStartReads(): string {
	return join(getAgentDir(), "sessions");
}
