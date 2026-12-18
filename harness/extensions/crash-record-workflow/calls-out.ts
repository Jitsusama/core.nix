/**
 * A pi that ends for want of work with a tool call still out says so.
 *
 * Whoever started a pi with no window reads its stderr and its status,
 * so the line goes to stderr and the status is `CALLS_OUT_EXIT`, never
 * 0; whoever reads its record later finds the calls in an entry of the
 * session's log. What it watches for and why is in
 * `lib/internal/session/calls-out.ts`.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import {
	CALLS_OUT_EXIT,
	type CallOut,
	type CallsOut,
	callsOutLine,
	watchCallsOut,
} from "../../lib/internal/session/calls-out.ts";

/** The session entry an end with tool calls out is kept as. */
export const CALLS_OUT_ENTRY = "ended-with-calls-out";

/**
 * Watches each session's tool calls from its start to its end, and
 * says the ones still out as the process ends for want of work.
 */
export function saysCallsOut(pi: ExtensionAPI): void {
	let watch: CallsOut | undefined;
	pi.on("session_start", () => {
		watch?.stop();
		watch = watchCallsOut({
			events: process,
			now: () => performance.now(),
			ending: (calls) => sayCallsOut(pi, calls),
		});
	});
	pi.on("tool_execution_start", (event) => {
		watch?.started(event.toolCallId, event.toolName);
	});
	pi.on("tool_execution_end", (event) => {
		watch?.ended(event.toolCallId);
	});
	pi.on("session_shutdown", () => {
		// A listener left across a reload would speak for a session gone.
		watch?.stop();
		watch = undefined;
	});
}

/**
 * Says the calls out on stderr and in the session's log, and sets the
 * status unless one was set already, so the run can't pass for one
 * that finished.
 */
function sayCallsOut(pi: ExtensionAPI, calls: readonly CallOut[]): void {
	process.stderr.write(`${callsOutLine(calls)}\n`);
	try {
		pi.appendEntry(CALLS_OUT_ENTRY, { calls });
	} catch {
		// A session that can't take the entry still said it on stderr.
	}
	if (!process.exitCode) process.exitCode = CALLS_OUT_EXIT;
}
