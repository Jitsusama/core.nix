/**
 * A pi that comes up on a log whose session asked to be started again
 * says so in that log.
 *
 * The session that asks quits as its node starts it again (room.ts),
 * so it can never say whether a pi came after it. The one that comes
 * does, as it starts: which harness was asked for and which it runs.
 * `scripts/restarts-came-up.ts` counts a machine's logs by it.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { processBegan } from "../../lib/internal/reload/begin-again.ts";
import { CAME_UP, cameUpOn } from "../../lib/internal/reload/came-up.ts";

/**
 * Write the mark for the start this session asked for, where this pi,
 * begun at `began` and running the harness at `runs`, is that start
 * and nothing has answered it yet.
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
		if (mark !== undefined) pi.appendEntry(CAME_UP, mark);
	} catch {
		// A stale runtime has no log to read or write: its start is unsaid.
	}
}
