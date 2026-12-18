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
 * The two words are asked for side by side ({@link learnsStart}):
 * each gives a start whose line its node has not kept yet the same
 * few seconds, and a start waits them once.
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
import { startRehearsal, startUnattended } from "../../lib/mesh/started-own.ts";
import { learnsNoPerson } from "./no-person.ts";

/** Whether the log of `ctx`'s session says already that it is a rehearsal. */
function logged(ctx: ExtensionContext): boolean {
	return getLastEntry(ctx, REHEARSAL_ENTRY) !== undefined;
}

/** One asking of a node about this session's start. */
type Ask = (socket: string) => Promise<boolean | undefined>;

/**
 * Learn all a session's node says of its start that changes how it
 * asks, before all else of its start: that it has no person, and
 * that it is a rehearsal. The rehearsal's word is asked for first
 * and waited on last: a node keeps a start's line a moment after the
 * start's program runs, each asking gives a start with no line yet
 * its few seconds, and asked one after the other a start with none
 * for good would wait them twice.
 */
export function learnsStart(
	pi: ExtensionAPI,
	env: NodeJS.ProcessEnv = process.env,
	noPerson: Ask = startUnattended,
	rehearsal: Ask = startRehearsal,
): void {
	// Bound once the rehearsal's learner is loaded, after no-person's.
	let begin = (): void => {};
	pi.on("session_start", () => begin());
	pi.on("before_agent_start", () => begin());
	learnsNoPerson(pi, env, noPerson);
	begin = learnsRehearsal(pi, env, rehearsal);
}

/**
 * Ask as the session starts, and have each run wait for the answer;
 * where the node says the start is a rehearsal, say so in the log
 * once, and tell the session with the run that follows. Answers a
 * way to begin the asking ahead of this learner's turn, which the
 * turn then waits on and asks no second time.
 */
export function learnsRehearsal(
	pi: Pick<ExtensionAPI, "on" | "appendEntry">,
	env: NodeJS.ProcessEnv = process.env,
	ask: Ask = startRehearsal,
): () => void {
	// Whether the session is still to be told: it is once its log is.
	let untold = false;
	// An asking begun ahead of this learner's turn.
	let begun: Promise<boolean> | undefined;
	const learn = async (ctx: ExtensionContext) => {
		await (begun ?? learnRehearsal(env, ask));
		begun = undefined;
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
	return () => {
		begun = learnRehearsal(env, ask);
	};
}
