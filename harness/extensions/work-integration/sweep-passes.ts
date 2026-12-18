/**
 * The passes the hourly sweeper makes once its sweep of trees has
 * ended, over what no session can age, and the look for a call each
 * takes under.
 *
 * They run at every run but one stood down for a quiet disk. The pass
 * over the engine's folders takes only at a moment that may carry
 * one, and says what it took or why it took none (`sweep-stores.ts`);
 * the strict sandbox's folders of sessions gone go at the same
 * moments (`sweep-sandbox.ts`); the rest reads dates and stamps,
 * removes none, and stops at its half minute. Each line is told as
 * its pass ends, so a run cut short has said the passes it made.
 *
 * The pass over the session folders under a cloud machine's trees is
 * another workflow's (`extensions/quest-workflow/sessions/`), and the
 * sweeper hands it from here what is this one's: the look for a call
 * and the check a node's word is held to before it frees anything.
 */

import { freesNothingFor } from "./node-word-frees.ts";
import { sweepCallWatch } from "./sweep-call.ts";
import { heldNow } from "./sweep-held.ts";
import { sandboxPassLine } from "./sweep-sandbox.ts";
import { enginePassLine, storeLines } from "./sweep-stores.ts";

/** How long the count of what the folders hold may take. */
const STORES_WITHIN_MS = 30_000;

/**
 * Whether the person is on a call now, by a look of its own, and
 * nothing where it couldn't ask: a pass's line then says it took
 * unable to see a call. Each pass looks as it comes to take, since
 * one look for two would let the second remove through a call begun
 * while the first ran.
 */
export async function callLook(): Promise<boolean | undefined> {
	let unasked = false;
	const watch = sweepCallWatch(() => {
		unasked = true;
	});
	const on = await watch.look();
	return unasked ? undefined : on;
}

/**
 * What the pass over session folders is handed of this workflow: the
 * look for a call it takes under, and the tree sweep's check of how
 * a node's word was asked for, without which no word lets a folder go
 * (`node-word-frees.ts`), and the hold on the machine's whole sweep,
 * read from `state` at each ask (`sweep-held.ts`).
 */
export function lanesAsking(
	env: NodeJS.ProcessEnv,
	listOnly: boolean,
	state?: string,
) {
	return {
		env,
		onCall: callLook,
		listOnly,
		frees: freesNothingFor,
		heldFor: () => heldNow(state)?.why,
	};
}

/**
 * Makes the passes of a run whose sweep began at `began`, telling
 * each one's line as it ends. `statuses` gives each hypha's status
 * for the count of scratch folders, or nothing where they can't all
 * be read.
 */
export async function passesAfterSweep(
	began: number,
	env: NodeJS.ProcessEnv,
	tell: (line: string) => void,
	statuses: () => Promise<ReadonlyMap<string, string> | undefined>,
): Promise<void> {
	tell(await enginePassLine({ began, env, onCall: callLook }));
	tell(await sandboxPassLine({ began, env, onCall: callLook }));
	const until = Date.now() + STORES_WITHIN_MS;
	for (const line of await storeLines(until, await statuses())) tell(line);
}
