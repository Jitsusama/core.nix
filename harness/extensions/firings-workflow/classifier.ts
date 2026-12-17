/**
 * The compaction classifier's count: each compaction the selection
 * was asked to quote for, and whether it had a classifier to choose
 * with.
 *
 * pi says a compaction was applied with its `session_compact` event,
 * which carries the entry the compaction wrote. The entry's details
 * hold what the selection said it did, and
 * `lib/internal/firings/selection.ts` reads from that whether the
 * compaction holds and whether the classifier fired; nothing is asked
 * of the selection itself, which need not be loaded.
 *
 * Where it did not fire, the line keeps the selection's own reason
 * where it gave one, so a silence names its cause: on a machine with
 * no credentials for a classifier that reads "no Jev classifier has
 * credentials".
 *
 * It hurts nothing: the event is answered at once and with nothing,
 * so the compaction and whatever follows it wait on no file and no
 * desktop; no model is called, no entry is written to the session and
 * no message sent. Whatever fails is dropped. Only a session's end
 * waits on what is still being kept, as the warmer's count does, so a
 * process that goes just after a compaction leaves its line, and no
 * silence marked with nobody told.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import type { Held } from "../../lib/internal/firings/kept.ts";
import {
	CLASSIFIER,
	selectionFiring,
} from "../../lib/internal/firings/selection.ts";
import { countAndTell } from "./notice.ts";

/** The count, as far as anything outside follows it. */
export interface ClassifierCount {
	/** Settles once every compaction judged so far is kept; for a test. */
	counted(): Promise<void>;
}

/**
 * What the compaction whose entry carries `details` comes to, read
 * while its context still answers: nothing where it holds nothing, or
 * where the session can no longer say who it is.
 */
function judged(details: unknown, ctx: ExtensionContext): Held | undefined {
	try {
		const firing = selectionFiring(details, process.env);
		if (!firing) return undefined;
		return {
			at: new Date().toISOString(),
			mechanism: CLASSIFIER,
			fired: firing.fired,
			session: ctx.sessionManager.getSessionId(),
			...(firing.why !== undefined && { why: firing.why }),
		};
	} catch {
		// A context the session replaced throws on use: its compaction
		// is not counted, since nothing says whose it was.
		return undefined;
	}
}

/** Count the compaction classifier's firings; see the module comment. */
export function registerClassifierCount(pi: ExtensionAPI): ClassifierCount {
	let keeping: Promise<void> = Promise.resolve();

	pi.on("session_compact", async (event, ctx) => {
		const row = judged(event.compactionEntry?.details, ctx);
		if (row) keeping = keeping.then(() => countAndTell(row, ctx));
		return undefined;
	});
	pi.on("session_shutdown", async (event) => {
		// The process may be going, so this one is waited on. A reload
		// leaves it running, and what is being kept lands all the same.
		if (event.reason !== "reload") await keeping;
	});

	return { counted: () => keeping };
}
