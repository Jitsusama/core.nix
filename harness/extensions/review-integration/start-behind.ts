/**
 * Keeping, in a session's log, who its node says is behind its start.
 *
 * A post in the person's name on a change their list doesn't cover
 * goes only where they are behind the session (posting.ts), and a
 * session they started from their launcher is theirs by its node's
 * word alone: its log holds no line of theirs. That word is of the
 * hold the session runs in. Carried to another machine, the session
 * runs in a hold nobody asked, and the review they asked it for is
 * refused as nobody's. So each start asks its node once, off the
 * start's own path, and writes a yes to the log, where the gate
 * reads it before it asks a node
 * (lib/internal/session/start-behind.ts). A no is written nowhere:
 * the next start asks again.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { thisMachine } from "../../lib/internal/machine/machine.ts";
import { nodeToAsk } from "../../lib/internal/session/person-behind.ts";
import {
	START_BEHIND,
	type StartReads,
	startBehindFor,
} from "../../lib/internal/session/start-behind.ts";

/** The part of pi's context a start is read by: which session, and its log. */
interface Started {
	readonly sessionManager: {
		getSessionId(): string;
		getEntries(): readonly unknown[];
	};
}

/**
 * Ask `started`'s node who is behind its start and keep a yes in its
 * log, unless the log keeps one already. Nothing here throws, and no
 * start waits on it: a node that says nothing, and a log that can't
 * be written, leave the session as it was, asked again at its next
 * start. A session switched away from while its node answered is
 * written nothing, since the entry would go to the log it became.
 */
export async function keepStartBehind(
	pi: Pick<ExtensionAPI, "appendEntry">,
	started: Started,
	reads: Pick<StartReads, "env" | "ask"> = {},
): Promise<void> {
	try {
		const sessions = started.sessionManager;
		const session = sessions.getSessionId();
		const said = await startBehindFor({
			...reads,
			branch: sessions.getEntries(),
			socket: nodeToAsk(reads.env ?? process.env),
			machine: thisMachine(reads.env),
		});
		if (said === undefined || sessions.getSessionId() !== session) return;
		pi.appendEntry(START_BEHIND, said);
	} catch (error) {
		const why = error instanceof Error ? error.message : String(error);
		process.stderr.write(
			`[review-integration] who is behind a start couldn't be kept in its log: ${why}\n`,
		);
	}
}
