/**
 * A release's move steer, laid by this machine's node.
 *
 * A session with no screen of pi's takes a move to plain pi only where
 * its node says it laid that steer for the person
 * (lib/mesh/steer-vouch.ts), and a node lays its mark only on a steer
 * it delivered itself, asked by a process it saw was the person's own
 * login. A release that wrote each inbox itself bore no mark: where a
 * node knew the word, such a session read its move as an act not taken
 * and stayed in its host until the release's deadline called it off.
 *
 * So the release asks the node to steer, as a window does. A node
 * refuses the person's name from an agent's process, and a machine may
 * run none, so where the node doesn't say it steered, the release
 * writes the inbox itself, as it did before: a session with pi's screen
 * takes that by its name, and the release says which were told so and
 * why, since one with no screen may not take it.
 */

import { type Hear, steeredFrom } from "../../lib/mesh/cell-steer.ts";
import { hearAt, NODE_PATIENCE_MS } from "../../lib/mesh/node.ts";
import { giveSteer } from "../../lib/mesh/steer.ts";

/**
 * How long the node may take to say it steered: it reads which process
 * asks, and wakes a parked session, before it answers.
 */
export const NODE_TELL_PATIENCE_MS = 10 * NODE_PATIENCE_MS;

/**
 * Tells the conversation going by an address to move to plain pi.
 * Answers nothing where this machine's node steered it, or why it was
 * told by its inbox alone.
 */
export type ReleaseTell = (address: string) => Promise<string | undefined>;

/** The steer that moves a conversation to plain pi, as the person's. */
function moveToPi(at: Date) {
	return {
		text: "",
		act: "move",
		to: "pi",
		at: at.toISOString(),
		from: "joel",
	} as const;
}

/**
 * A release's tell: each move asked of the node at `socket` first, and
 * written into the inboxes under `root` where the node didn't say it
 * steered. A node that answered nothing once is asked nothing more, so
 * a release of many waits for it once; one that refused is asked again
 * for the next, since it may refuse one address and steer another.
 */
export function releaseTell(
	root: string,
	socket: string | undefined,
	hear: Hear = hearAt,
	now: () => Date = () => new Date(),
): ReleaseTell {
	let unheard: Unsteered | undefined;
	return async (address) => {
		const steer = moveToPi(now());
		const left = unheard ?? (await unsteered(socket, address, steer, hear));
		if (left === undefined) return undefined;
		if (!left.heard) unheard = left;
		giveSteer(root, address, steer);
		return left.why;
	};
}

/** Why a node didn't say it steered, and whether it was heard to refuse. */
interface Unsteered {
	readonly why: string;
	readonly heard: boolean;
}

/**
 * Why the node at `socket` didn't say it steered `address`, or nothing
 * where it did: its refusal, or that no node answered.
 */
async function unsteered(
	socket: string | undefined,
	address: string,
	steer: ReturnType<typeof moveToPi>,
	hear: Hear,
): Promise<Unsteered | undefined> {
	const unheard = (why: string): Unsteered => ({ why, heard: false });
	if (socket === undefined)
		return unheard("no mycelium node runs here to lay it");
	const heard = await hear(
		socket,
		{ Steer: { address, steer } },
		NODE_TELL_PATIENCE_MS,
	);
	if (heard.kind === "unreached")
		return unheard(`no mycelium node answered at ${socket}`);
	if (heard.kind === "silent")
		return unheard(
			`this machine's node took the steer and said nothing within ${NODE_TELL_PATIENCE_MS / 1000} s`,
		);
	const steered = steeredFrom(heard.line);
	return steered.ok
		? undefined
		: {
				why: `this machine's node didn't steer it: ${steered.reason}`,
				heard: true,
			};
}
