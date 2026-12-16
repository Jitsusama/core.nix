/**
 * How a merge asks which of the person's machines it has not reached:
 * of this machine's node, what each machine is built from, and of the
 * change's host, through `pi`, whether that build holds the
 * repository (lib/mesh/looks/runs-yet.ts). Both are waited on for a
 * bounded time, since the change has merged by then and its answer
 * waits on this.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { builtFromAt } from "../../lib/mesh/built-from.ts";
import {
	type Awaiting,
	machinesAwaiting,
} from "../../lib/mesh/looks/runs-yet.ts";
import { type Trunk, trunkHeldDir } from "../../lib/mesh/looks/trunk-held.ts";

/** How long the node is waited on for what the machines are built from. */
const NODE_PATIENCE_MS = 3_000;

/** How long the change's host is waited on for what one build holds. */
const HOST_PATIENCE_MS = 5_000;

/** Asks which machines a merge onto a trunk made now has not reached. */
export type AwaitingAsk = (trunk: Trunk) => Promise<Awaiting>;

/** The ask a merge makes through `pi`, which never fails it. */
export function awaitingAsk(pi: Pick<ExtensionAPI, "exec">): AwaitingAsk {
	return async (trunk) => {
		try {
			return await machinesAwaiting(trunk, {
				trunkHeld: trunkHeldDir(),
				built: () => builtFromAt(undefined, NODE_PATIENCE_MS),
				gh: async (args) =>
					(await pi.exec("gh", [...args], { timeout: HOST_PATIENCE_MS }))
						.stdout,
				now: Date.now(),
			});
		} catch {
			// The change has merged: what couldn't be read is said as not known.
			return "unanswered";
		}
	};
}
