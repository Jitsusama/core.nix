/**
 * A peer's link to its node's worker socket, on a machine that keeps no
 * mesh of its own: what the link is given of the session, and how what
 * the node refuses or says of it is shown. It stands apart from the
 * peer's state, which only holds the link, since it changes with what a
 * worker's node says and never with what a peer keeps.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import type { Transport } from "../../../../lib/mesh/transport.ts";
import { heldAwayIn } from "../../../../lib/mesh/worker-given-up.ts";
import {
	createWorkerLink,
	keptIn,
	REACHED_AGAIN,
	refusalText,
	type WorkerLink,
	type WorkerLinkOptions,
} from "../../../../lib/mesh/worker-link.ts";
import type { WorkerSends } from "../../../../lib/mesh/worker-sends.ts";
import { workerSocket } from "../../../../lib/mesh/worker-socket.ts";
import type { TidyKind } from "../../../../lib/mesh/worker-tidies.ts";
import { WORKER_REFUSED } from "../../delivery.ts";
import { uncountedTelling } from "../../uncounted-told.ts";

/**
 * The link to the node's worker socket where the machine names one, each
 * message it hears said to `told` and kept in the folder at `messages`, and
 * each refusal shown without starting a turn, a presence refused for an
 * address another holds told to `heldAway`; none where it names none.
 */
export function workerLinkFor(
	pi: ExtensionAPI,
	env: NodeJS.ProcessEnv,
	messages: string,
	told: WorkerLinkOptions["told"],
	local: Transport,
	sends: WorkerSends,
	leases: () => readonly unknown[] | undefined,
	leasesUntaken: () => void,
	tidies: (kinds: readonly TidyKind[]) => void,
	// Gives the address up, true where the refusal was already told.
	heldAway: (address: string) => boolean,
): WorkerLink | undefined {
	const socket = workerSocket(env);
	if (socket === undefined) return undefined;
	return createWorkerLink({
		socket,
		keep: keptIn(messages),
		told,
		went: sends.went,
		leases,
		leasesUntaken,
		tidies,
		lastRead: (address) => local.lastRead([address]),
		refused: (refusal) => {
			// Told once a give-up, not again at each offer the node refuses
			// (1OGSE7's round 000015 on #2740, D).
			const held = heldAwayIn(refusal);
			if (held !== undefined && heldAway(held)) return;
			pi.sendMessage(
				{
					customType: WORKER_REFUSED,
					content: refusalText(refusal),
					display: true,
				},
				{ triggerTurn: false },
			);
		},
		// Shown as a refusal is, without a turn: a group the node doesn't
		// count is one this session hears nothing from.
		uncounted: (words) =>
			pi.sendMessage(uncountedTelling(words), { triggerTurn: false }),
		reachedAgain: () =>
			pi.sendMessage(
				{
					customType: WORKER_REFUSED,
					content: REACHED_AGAIN,
					display: true,
				},
				{ triggerTurn: false },
			),
	});
}
