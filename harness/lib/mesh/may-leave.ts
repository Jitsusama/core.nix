/**
 * What a machine's node says of whether a message that bears a line
 * the person typed may leave that machine, as a session reads it.
 *
 * A node asks its one judge of what leaves a machine of every such
 * message it reads, and keeps the answer for its links: a link sends
 * the message on only once it is marked to leave. A cell on the
 * machine itself still reads the message, marked or not, since it
 * crossed nothing to get there. On 17 December a rig's node marked a
 * need as staying and the cell beside its sender kept the line whole
 * in its hypha's record, which travels as that hypha's documents. So
 * a session about to keep such a line asks the node what it answered.
 *
 * The node serves each answer in its daemon interface as a record of
 * the kind `leaves`, keyed by the message's id, saying `message` and
 * whether it `leaves` (mycelium's protocol, The Daemon Interface). It
 * holds them in memory alone, the newest 4,096, and holds none of a
 * message it hasn't judged yet. A record that isn't there is no
 * answer either way, and is never read as leave to go.
 */

import { isRecord } from "../internal/record.ts";
import { getAt, NODE_PATIENCE_MS } from "./node.ts";

/** The kind of the node's records of what its judge answered. */
const LEAVES_KIND = "leaves";

/**
 * What a node says of a message: that it may leave the machine, that
 * it stays, or nothing, where it holds no answer of it.
 */
export type MayLeave = "leaves" | "stays" | "unsaid";

/**
 * What `line`, a node's answer to a `get` of the record of `message`,
 * says of it. Only that message's own record of the kind answers; no
 * answer, a refusal and a record out of shape say nothing.
 */
export function mayLeaveFrom(
	line: string | undefined,
	message: string,
): MayLeave {
	if (line === undefined) return "unsaid";
	let answer: unknown;
	try {
		answer = JSON.parse(line);
	} catch {
		// Not an answer of the daemon interface, so the node said nothing.
		return "unsaid";
	}
	if (!isRecord(answer) || !Array.isArray(answer.records)) return "unsaid";
	for (const record of answer.records) {
		if (!isRecord(record) || record.kind !== LEAVES_KIND) continue;
		if (record.message !== message) continue;
		if (record.leaves === true) return "leaves";
		if (record.leaves === false) return "stays";
	}
	return "unsaid";
}

/**
 * Ask the node serving `socket` what its judge answered of `message`;
 * nothing where none answers within `patience`, and where the socket
 * serves no such kind, as a worker socket doesn't.
 */
export async function askMayLeaveAt(
	socket: string | undefined,
	message: string,
	patience: number = NODE_PATIENCE_MS,
): Promise<MayLeave> {
	const line = await getAt(socket, [`${LEAVES_KIND}:${message}`], patience);
	return mayLeaveFrom(line, message);
}
