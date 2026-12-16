/**
 * The counts of a line the person typed: each line judged, and each
 * line that asks beyond its session's mission and whether it went to
 * the mesh as a need.
 *
 * `line-needs-workflow` says what came of a line on the session's bus
 * (`lib/internal/firings/line-need.ts`), and this keeps it, so the
 * workflow that carries a line never waits on the count and a session
 * without this one loaded loses only the count.
 *
 * It hurts nothing: no model is called, no entry is written to the
 * session and no message sent. Each row's keeping is handed back to
 * whoever said it, and a session's end waits on what is still being
 * kept, as the other counts do. It listens as long as the bus lasts:
 * a line still on its road while the session ends says its rows
 * after this workflow's own end has run.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { onLineCounted } from "../../lib/internal/firings/line-need.ts";
import { countAndTell } from "./notice.ts";

/** Count what comes of each line the person typed; see the module comment. */
export function registerLineNeedCount(pi: ExtensionAPI): void {
	if (!pi.events) return;
	let keeping: Promise<void> = Promise.resolve();
	/** The session's context, for the notice a silence raises. */
	let context: ExtensionContext | undefined;
	pi.on("session_start", async (_event, ctx) => {
		context = ctx;
	});
	onLineCounted(pi.events, (row) => {
		const ctx = context;
		if (ctx === undefined) return Promise.resolve();
		keeping = keeping.then(() => countAndTell(row, ctx));
		return keeping;
	});
	pi.on("session_shutdown", async (event) => {
		// The process may be going, so this one is waited on.
		if (event.reason !== "reload") await keeping;
	});
}
