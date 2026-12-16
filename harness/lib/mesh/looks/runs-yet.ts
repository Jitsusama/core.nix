/**
 * Whether a machine the person works at runs a change yet, worked out
 * as the change merges, so the merge says it and no session has to.
 *
 * A session can't know what the person's machines are built from, so
 * its line for them guessed: "Merged only, not on your laptop yet:
 * once an update carries it..." is how 20 of the 52 lines that opened
 * with "Merged" went on in the three days to 16 December 2026
 * (lib/internal/session/landing-line.ts). The harness does know: a
 * node says the commit each machine is built from (built-from.ts),
 * and the change's host says whether that commit holds the
 * repository's trunk (trunk-held.ts). A merge made now is after every
 * point a build holds, so each machine built from the repository is
 * one the merge has not reached, and is named.
 *
 * What is not known is said as not known, never as reached or not: no
 * node answering, no machine built from the repository, or a
 * repository on a host that is never asked.
 */

import { heldAskOf, type Trunk, trunkHeldBy } from "./trunk-held.ts";
import type { ReachAsks } from "./undelivered.ts";

/**
 * The machines a merge is not on yet, by name; `unanswered` where no
 * node says what the machines are built from; `unasked` where the
 * repository's host is one that is never asked.
 */
export type Awaiting = readonly string[] | "unanswered" | "unasked";

/** A commit shaped as one, to learn whether a trunk's host is ever asked. */
const ANY_COMMIT = "0".repeat(40);

/**
 * The machines whose build holds `trunk`, which a merge onto it made
 * now has not reached: none where no machine says a build that holds
 * it.
 */
export async function machinesAwaiting(
	trunk: Trunk,
	asks: ReachAsks,
): Promise<Awaiting> {
	if (heldAskOf(trunk, ANY_COMMIT) === undefined) return "unasked";
	const built = await asks.built().catch(() => undefined);
	if (built === undefined) return "unanswered";
	const holding = await Promise.all(
		built.map(async ({ machine, commit }) => {
			const held = await trunkHeldBy(
				asks.trunkHeld,
				commit,
				[trunk],
				asks.gh,
				asks.now,
			);
			return held.some((one) => one.repository === trunk.repository)
				? [machine]
				: [];
		}),
	);
	return holding.flat();
}

/** Names said as one phrase: one, one and another, or a list. */
const SAID_TOGETHER = new Intl.ListFormat("en-GB", { type: "conjunction" });

/**
 * What a merge into `repo` says of whether the person's machine runs
 * it yet, as the end of a sentence that asks it.
 */
export function runsYetSaid(repo: string, awaiting: Awaiting): string {
	if (awaiting === "unasked") {
		return `not known here, since ${repo} is on a host that is never asked what their machines hold of it.`;
	}
	if (awaiting === "unanswered") {
		return "not known here, since nothing answered what their machines are built from.";
	}
	if (awaiting.length === 0) {
		return `not known here, since no machine of theirs says it is built from ${repo}.`;
	}
	const one = awaiting.length === 1;
	return `not yet, since ${SAID_TOGETHER.format(awaiting)} ${one ? "is" : "are"} built from before this merge and ${one ? "runs" : "run"} it after ${one ? "its" : "their"} next update.`;
}
