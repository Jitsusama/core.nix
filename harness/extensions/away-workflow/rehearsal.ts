/**
 * A session learns as it starts whether it was started as a
 * rehearsal, says so in its log and is told so.
 *
 * The asking goes to the session's node
 * (lib/internal/session/rehearsal.ts) as the session starts and the
 * start waits for the answer, as it waits to learn whether it has no
 * person (no-person.ts): what a start says from before, as its kept
 * wants are, is then said marked. Each run waits for it too, which
 * costs nothing once the node has answered and asks again where it
 * had not.
 *
 * Once learnt, the log says it in an entry of its own
 * (`session-rehearsal`), written once a session and before anything
 * the session asks: a count of asks read from logs then tells a
 * rehearsal's apart from its first. The session is told with the run
 * that follows, once too, in a message of the same name: that
 * nothing it asks reaches a person, what is refused it, and that a
 * real need goes to the cell that asked for its work.
 *
 * A session with no node to ask, and one under a host, asks nothing
 * and is never a rehearsal.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import {
	learnRehearsal,
	REHEARSAL_ENTRY,
	REHEARSAL_TOLD,
	rehearsalHere,
} from "../../lib/internal/session/rehearsal.ts";
import { getLastEntry } from "../../lib/internal/session/state.ts";
import { startRehearsal } from "../../lib/mesh/started-own.ts";
import { learnsNoPerson } from "./no-person.ts";

/** Whether the log of `ctx`'s session says already that it is a rehearsal. */
function logged(ctx: ExtensionContext): boolean {
	return getLastEntry(ctx, REHEARSAL_ENTRY) !== undefined;
}

/**
 * Learn all a session's node says of its start that changes how it
 * asks, before all else of its start: that it has no person, then
 * that it is a rehearsal.
 */
export function learnsStart(pi: ExtensionAPI): void {
	learnsNoPerson(pi);
	learnsRehearsal(pi);
}

/**
 * Ask as the session starts, and have each run wait for the answer;
 * where the node says the start is a rehearsal, say so in the log
 * once, and tell the session with the run that follows.
 */
export function learnsRehearsal(
	pi: Pick<ExtensionAPI, "on" | "appendEntry">,
	env: NodeJS.ProcessEnv = process.env,
	ask: (socket: string) => Promise<boolean | undefined> = startRehearsal,
): void {
	// Whether the session is still to be told: it is once its log is.
	let untold = false;
	const learn = async (ctx: ExtensionContext) => {
		await learnRehearsal(env, ask);
		// Read after the asking: a start with no person is no rehearsal.
		if (!rehearsalHere() || logged(ctx)) return;
		pi.appendEntry(REHEARSAL_ENTRY, { rehearsal: true });
		untold = true;
	};
	pi.on("session_start", async (_event, ctx) => {
		await learn(ctx);
	});
	pi.on("before_agent_start", async (_event, ctx) => {
		await learn(ctx);
		if (!untold) return undefined;
		untold = false;
		return {
			message: {
				customType: REHEARSAL_ENTRY,
				content: REHEARSAL_TOLD,
				display: true,
			},
		};
	});
}
