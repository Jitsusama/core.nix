/**
 * The hold on a machine's whole sweep (`lib/core/work/sweep-held.ts`),
 * as the passes of this machine read it: from the work state folder,
 * afresh at each ask, so a file laid under a run stops its next take.
 *
 * Every pass that removes, moves aside or releases reads it here or
 * is handed it from here: the tree sweep in a host and outside every
 * host (ended, idle and other providers' trees, those set aside for a
 * repository gone or a git that won't run, stopped removals, settled
 * branches and dev-shell roots), the takes of trees set aside whole,
 * the work kept for ended sessions, the engine's folders and the
 * strict sandbox's, the session folders under a cloud machine's
 * trees, the trees of ended hyphae and those a carry brought, and
 * the temporary folders of sealed hyphae.
 * Left out, each removing no tree and no work: the end of an owner
 * row whose process is gone (`sweep-rows.ts`), which lets a fenced
 * session have a tree and takes none, and the bounded passes that age
 * review rounds, fleet runs, tool results, page captures and compiled
 * code, which whichever pi starts next runs and no sweep does.
 */

import { armedAct } from "../../lib/core/work/sweep-armed.ts";
import { type Held, sweepHeld } from "../../lib/core/work/sweep-held.ts";
import { stateDir } from "../../lib/internal/paths.ts";

/** The hold on this machine's whole sweep now, or nothing where none stands. */
export function heldNow(state: string = stateDir("work")): Held | undefined {
	return sweepHeld(state);
}

/** The hold named, as what a run stands down for, or nothing. */
export function heldFor(state?: string): string | undefined {
	return heldNow(state)?.laid;
}

/**
 * What a pass stands down for, the hold asked first: then `other`,
 * or the act the machine has armed where a pass names nothing.
 */
export function heldOr(
	other: () => string | undefined = () => armedAct(process.env, Date.now()),
	state?: string,
): () => string | undefined {
	return () => heldFor(state) ?? other();
}

/** Why a pass over stores takes none under `held`, as its line's reason. */
export function heldReason(held: Held): string {
	return `this machine's sweep is held to listing ${held.why}`;
}

/**
 * Says the hold once for a run of the sweeper, in its journal by
 * `tell` and in the sweep's log by `log`, and nothing where none
 * stands: each pass after it says in its own line that it took none.
 */
export function sayHeld(
	tell: (line: string) => void,
	log: (line: Record<string, unknown>) => void,
	state?: string,
): void {
	const held = heldNow(state);
	if (held === undefined) return;
	log({ heldToListing: held.why });
	tell(
		`held to listing: every pass of this run takes nothing, ${held.why}; it still says it starts here and leaves its stamp, so no session sweeps in its place, and a run once ${held.once} takes as before`,
	);
}
