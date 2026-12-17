/**
 * Asks a machine's node, at its own socket, whether it laid a steer:
 * the request `WasSteered` (steer-vouch.ts has what it answers and
 * why a session asks). Apart from node.ts, which asks the node for
 * what it holds of sessions and machines, since this word changes with
 * what a steer may claim.
 */

import { hearAt, NODE_PATIENCE_MS } from "./node.ts";
import {
	type AskedOfNode,
	type Vouching,
	vouchingFrom,
} from "./steer-vouch.ts";

/**
 * What the node serving `socket` says of the steer `asked` names,
 * within `patience`: its vouch, nothing, or that it is from before the
 * word. No node answering there is said apart, and a machine that
 * names no node's socket has none newer than the word to ask, so it
 * reads as a node from before it.
 */
export async function wasSteeredAt(
	socket: string | undefined,
	asked: AskedOfNode,
	patience: number = NODE_PATIENCE_MS,
): Promise<Vouching> {
	if (socket === undefined) return { kind: "older" };
	const heard = await hearAt(socket, { WasSteered: asked }, patience);
	return heard.kind === "answered"
		? vouchingFrom(heard.line)
		: { kind: "unreached" };
}
