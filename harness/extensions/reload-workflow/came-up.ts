/**
 * A pi that comes up on a log whose session asked to be started again
 * says so in that log, and tells the session where it was long down.
 *
 * The session that asks quits as its node starts it again (room.ts),
 * so it can never say whether a pi came after it. The one that comes
 * does, as it starts: which harness was asked for and which it runs.
 * `scripts/restarts-came-up.ts` counts a machine's logs by it.
 *
 * A start takes seconds. Where minutes or hours lie between the quit
 * and this pi, the session is told so in one message
 * (lib/internal/reload/long-down.ts), since what peers sent meanwhile
 * waited as long and nothing else says why.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { processBegan } from "../../lib/internal/reload/begin-again.ts";
import { CAME_UP, cameUpOn } from "../../lib/internal/reload/came-up.ts";
import {
	LONG_DOWN,
	longDownSaid,
} from "../../lib/internal/reload/long-down.ts";

/**
 * Write the mark for the start this session asked for, where this pi,
 * begun at `began` and running the harness at `runs`, is that start
 * and nothing has answered it yet; and where the mark keeps a time
 * down, tell the session of it. The mark is written first, so a pi
 * that ends between the two leaves the telling unsaid, never said
 * twice.
 */
export function sayCameUp(
	pi: ExtensionAPI,
	ctx: ExtensionContext,
	runs: string,
	began: number = processBegan(),
	now: number = Date.now(),
): void {
	try {
		const mark = cameUpOn(ctx.sessionManager.getBranch(), runs, began, now);
		if (mark === undefined) return;
		pi.appendEntry(CAME_UP, mark);
		const said = longDownSaid(mark);
		if (said === undefined) return;
		// It starts no turn. Sent bare, pi stores it at once where the
		// session is at rest, ahead of whatever its first turn opens on,
		// and puts it into a turn already under way rather than after it.
		pi.sendMessage({ customType: LONG_DOWN, content: said, display: true });
	} catch {
		// A stale runtime has no log to read or write: its start is unsaid.
	}
}
