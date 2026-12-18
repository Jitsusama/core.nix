/**
 * The messages a send may not answer: one that crossed from another
 * realm, and a question signed with a name no cell goes by, as a
 * machine's node's. Nobody who said either reads what is said back, so
 * an answer is refused with why and what to do in its place, never
 * written where nobody reads it. One the node said for a program is
 * answered, by naming the cell that keeps the program. And no answer
 * goes to its own sender's address alone, where no other cell reads it.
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
 * A question the node said for a program is refused so too, with its
 * own way on: its node carries to the program any answer that names
 * the line in `re`, wherever it goes, so the answer goes to the cell
 * that keeps the program, as the program's line says. Sent with `to`
 * left out, on 18 December such answers went to their senders' own
 * addresses, and the person's machine's node kept each an hour as
 * reaching nobody.
 */
export function nodeAnswerRefused(
	asked: Message | undefined,
	nowhere: boolean,
): Answer | undefined {
	if (!nowhere || asked?.intent !== "question" || !namesNoCell(asked.from)) {
		return undefined;
	}
	const program = programOf(asked);
	if (program !== undefined) {
		return answer(
			`Not sent: ${program.machine}'s node said [${shortId(asked)}] for its program ${program.label}, which no address reaches, so an answer that names nobody reaches no cell. Name in to the cell that keeps the program, as its line says, and its node carries the answer to the program by that id too; where its line names none, or names you, send nothing.`,
			{ sent: false } satisfies SendDetails,
		);
	}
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
 * Why a send may not answer `asked` where it goes to `wanted`, when
 * each of those is a home of `own`, the addresses its sender answers
 * to: no other cell reads it there, and a node that holds no session
 * by that address keeps it as reaching nobody, as the person's
 * machine's did seven times on 18 December.
 */
export function ownAnswerRefused(
	asked: Message | undefined,
	wanted: readonly string[],
	own: readonly string[],
): Answer | undefined {
	const homes = own.map(homeOf);
	if (!asked || wanted.length === 0) return undefined;
	if (!wanted.every((group) => homes.includes(group))) return undefined;
	return answer(
		`Not sent: it answers [${shortId(asked)}] and goes to your own address alone, which no other cell reads, so it would reach nobody. Name in to the peer it is for, or send nothing.`,
		{ sent: false } satisfies SendDetails,
	);
}
