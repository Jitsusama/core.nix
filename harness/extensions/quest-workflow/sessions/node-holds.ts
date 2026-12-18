/**
 * Which of the sessions restore is about to reopen this machine's node
 * already holds, so none is started beside one that runs.
 *
 * The records say only what a pi here wrote of itself. Where the
 * machine has a node, the node knows more: a session it began again
 * itself after the boot, one parked in a hold of its own that a wake
 * starts, and one carried to another machine, where it runs. Reopening
 * any of those in a terminal puts a second writer on one log. So the
 * node is asked how each stands (`lanes-node.ts`), and one it says
 * runs, is parked or was carried is left alone and named, in the
 * listing as in the act. The act settles each window besides
 * (`lib/internal/quest/reopening/reopen-in-place.ts`), by what the
 * node holds on this machine.
 *
 * The word here only ever holds a session back, so it is taken however
 * it was asked: nothing is let go or removed by it. Where no node
 * answers, or it answers what isn't read, none is held and the records
 * decide, as they did before the node was asked.
 */

import type { Standing } from "../../../lib/core/work/node-stands.ts";
import type { SessionRecord } from "../../../lib/internal/quest/sessions/session-registry.ts";
import { isSessionId, nodeSays } from "./lanes-node.ts";

/** How a node says each session asked of stands, or why it didn't say. */
export type AskedNode = (
	ids: readonly string[],
) => Promise<Map<string, Standing> | string>;

/** The standings that mean a session is held where a reopen would double it. */
const HELD: readonly Standing[] = ["runs", "parked", "carried"];

/** Each standing as the line says it. */
const SAID: Readonly<Record<Standing, string>> = {
	runs: "it runs",
	parked: "parked in a hold that a wake starts",
	carried: "carried to another machine",
	ended: "ended",
	unknown: "not known",
};

/** This machine's nodes, asked with a check that withholds nothing. */
const nodesHere: AskedNode = (ids) =>
	nodeSays({ env: process.env, frees: () => undefined }, ids);

/**
 * Those of `records` a node here holds, each with the word it said. A
 * session whose id is no session's id is asked of nobody, and is not
 * held.
 */
export async function nodeHolds(
	records: readonly SessionRecord[],
	asked: AskedNode = nodesHere,
): Promise<Map<string, Standing>> {
	const held = new Map<string, Standing>();
	const ids = records
		.map((record) => record.sessionId)
		.filter((id) => isSessionId(id));
	if (ids.length === 0) return held;
	let said: Map<string, Standing> | string;
	try {
		said = await asked(ids);
	} catch {
		// A node that can't be asked says nothing: the records decide.
		return held;
	}
	if (typeof said === "string") return held;
	for (const [id, standing] of said) {
		if (HELD.includes(standing)) held.set(id, standing);
	}
	return held;
}

/** The lines saying which sessions a node holds, so they were left alone. */
export function heldSaid(held: ReadonlyMap<string, Standing>): string[] {
	if (held.size === 0) return [];
	return [
		"",
		"Left alone, since this machine's node holds them:",
		...[...held].map(([id, standing]) => `- ${id} (${SAID[standing]})`),
	];
}
