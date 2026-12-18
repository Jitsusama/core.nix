/**
 * The messages a send may not answer: one that crossed from another
 * realm, and a question signed with a name no cell goes by, as a
 * machine's node's. Nobody who said either reads what is said back, so
 * an answer is refused with why and what to do in its place, never
 * written where nobody reads it. And the one line under a node's name
 * that is answered: one the node said for a program, which reads what
 * answers it.
 */

import { namesNoCell } from "../../../lib/mesh/address.ts";
import { homeOf } from "../../../lib/mesh/group.ts";
import { type Message, programOf, shortId } from "../../../lib/mesh/message.ts";
import { saidByNode } from "../../../lib/mesh/node-word.ts";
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
 * Why a send may not answer `asked`, a question signed as a machine's
 * node, where the send names nowhere a peer hears. The node asks
 * only to start its session's turn and reads nothing said back, and
 * its name can be no address. On 16 December 2026 such an answer,
 * with the node's name left out, went to a group the mesh picked for
 * it: 66 peers on another's work. One that names a peer or a group
 * goes there as its sender chose.
 *
 * The refusal goes by the name, since it is the name an answer can't
 * reach, whoever wrote it. Only its words go by the node's vouch
 * (node-word.ts): that the node said it, and so that none is owed, is
 * said of a question the node vouched for, and of one only signed so
 * just that its name is no address.
 *
 * A question the node said for a program is not refused: its answer
 * is read by the id it answers ({@link answerHome}).
 */
export function nodeAnswerRefused(
	asked: Message | undefined,
	nowhere: boolean,
): Answer | undefined {
	if (!nowhere || asked?.intent !== "question" || !namesNoCell(asked.from)) {
		return undefined;
	}
	if (programOf(asked) !== undefined) return undefined;
	// One only signed so may have asked nothing at all, so its refusal
	// ends on both ways on: a peer named, or nothing said (KP0L6A,
	// 16 December 2026).
	const why = saidByNode(asked)
		? "was said by a machine's node, which reads no answer, so none is owed. Act on what it says and carry on; to tell a peer of it, name the peer in to."
		: "is signed with a machine's own name, which no cell goes by, so an answer that names nobody else reaches nobody; name the peer it is for in to, or say nothing if it asked nothing of you.";
	return answer(`Not sent: [${shortId(asked)}] ${why}`, {
		sent: false,
	} satisfies SendDetails);
}

/**
 * Where an answer to `asked` that names nowhere goes: back to whoever
 * asked, by its address. A line a machine's node said for a program
 * has no address to go back to, and its program reads what answers it
 * by the id it answers, wherever that is sent: mycelium carries such
 * an answer to the machine whose node said the line, whatever peer it
 * names. A message names somebody, so this one names its own sender,
 * at `own`, the address it signs with, where no other cell reads it;
 * `notes` is told so, for the sender to read where it went and why.
 */
export function answerHome(
	asked: Message,
	own: string,
	notes: string[],
): string {
	const program = programOf(asked);
	if (program === undefined) return homeOf(asked.from);
	const { label, machine } = program;
	notes.push(
		`It answers a line ${machine}'s node said for its program ${label}, which no address reaches, so it went to your own address alone: it is carried to ${machine} by the id it answers, where the program can read it.`,
	);
	return homeOf(own);
}
