/**
 * The messages a send may not answer: one that crossed from another
 * realm, and a question a machine's node signed. Nobody who said
 * either reads what is said back, so an answer is refused with why
 * and what to do in its place, never written where nobody reads it.
 */

import { saidByNode } from "../../../lib/mesh/address.ts";
import { type Message, shortId } from "../../../lib/mesh/message.ts";
import { type Answer, answer, type Local } from "./local.ts";
import type { SendDetails } from "./send.ts";

/**
 * Why a send may not answer `re`, when it names a message that crossed
 * from another realm: nothing said here reaches back there, so an answer
 * would be written where nobody who asked could read it.
 */
export function crossedAnswerRefused(
	at: Local,
	re: string | undefined,
): Answer | undefined {
	const asked = re ? at.transport.read(re) : undefined;
	if (!asked?.fromRealm) return undefined;
	return answer(
		`Not sent: [${shortId(asked)}] crossed from the ${asked.fromRealm} realm, and nothing said on the mesh reaches back there, so it can't be answered. If it needs an answer, tell the person in your reply.`,
		{ sent: false } satisfies SendDetails,
	);
}

/**
 * Why a send may not answer `asked`, a question a machine's node
 * signed, where the send names nowhere a peer hears. The node asks
 * only to start its session's turn and reads nothing said back, and
 * its name can be no address. On 16 December 2026 such an answer,
 * with the node's name left out, went to a group the mesh picked for
 * it: 66 peers on another's work. One that names a peer or a group
 * goes there as its sender chose.
 */
export function nodeAnswerRefused(
	asked: Message | undefined,
	nowhere: boolean,
): Answer | undefined {
	if (!nowhere || asked?.intent !== "question" || !saidByNode(asked.from)) {
		return undefined;
	}
	return answer(
		`Not sent: [${shortId(asked)}] was said by a machine's node, which reads no answer, so none is owed. Act on what it says and carry on; to tell a peer of it, name the peer in to.`,
		{ sent: false } satisfies SendDetails,
	);
}
