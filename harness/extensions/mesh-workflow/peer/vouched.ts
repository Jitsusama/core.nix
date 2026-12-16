/**
 * What the machine's node vouches for of the messages a peer hears,
 * settled before any is routed. A name is only what its sender wrote,
 * and anything the account writes lands in the folder, so three things
 * a session does for the node alone rest on the node's own say:
 *
 * - A receptor's signal is shown only where the node serves it as
 *   written, and dropped, said in the log, otherwise
 *   (lib/mesh/receptor.ts).
 * - A line under this machine's node's name is the node's own word,
 *   owed no answer, only where the node said it at a socket; one
 *   merely signed so is a peer's (lib/mesh/node-word.ts).
 * - A line saying a session on another machine answers to an address
 *   this peer signs with is another machine's node's, which no node
 *   here vouches for, so it is only the nudge to ask this machine's
 *   own node, and moves the peer's signature where that node lists
 *   the session. A worker's node takes no such ask yet, so there, and
 *   only there, the line is still taken at its name, and the log says
 *   so (`answersElsewhere`).
 */

import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import { heldElsewhereIn, sessionAddress } from "../../../lib/mesh/address.ts";
import type { Message } from "../../../lib/mesh/message.ts";
import {
	nodeSessionsAt,
	nodeSocket,
	servedAt,
} from "../../../lib/mesh/node.ts";
import { readsAsNode, vouchedNow } from "../../../lib/mesh/node-word.ts";
import {
	readsAsReceptor,
	type Unvouched,
	unvouched,
	VOUCH_AGAIN_MS,
	vouchedOnly,
} from "../../../lib/mesh/receptor.ts";
import { HELD_ELSEWHERE, UNVOUCHED } from "../delivery.ts";
import type { MeshState } from "./mesh.ts";

/** The messages to route, and those dropped unshown, each with why. */
export interface Vouched {
	readonly messages: readonly Message[];
	readonly drops: readonly (readonly [Message, Unvouched])[];
}

/**
 * `arrived` as the node vouches for it: less each under a receptor's
 * name it doesn't serve, and with each it said under its own name
 * marked as its own word. A batch holding neither never waits on the
 * node; one that does waits as a whole, so its messages keep their
 * order: the node is asked, then again after each of VOUCH_AGAIN_MS.
 * A catch-up (`starting`) asks again once only, since what it reads
 * was written before this session started, so the node has long had
 * it, and a planted file holds back its first turn no longer than it
 * must.
 */
export async function vouchedArrivals(
	m: MeshState,
	arrived: readonly Message[],
	starting: boolean,
): Promise<Vouched> {
	const again = starting ? VOUCH_AGAIN_MS.slice(0, 1) : VOUCH_AGAIN_MS;
	const served = (ids: readonly string[]) => servedAt(nodeSocket(m.env), ids);
	const drops: [Message, Unvouched][] = [];
	const shown = arrived.some((one) => readsAsReceptor(one.from))
		? await vouchedOnly(
				arrived,
				served,
				(message, why) => drops.push([message, why]),
				again,
			)
		: arrived;
	// A worker's node serves nothing a session can ask for, and tells
	// what it said on the watch its link keeps, so there the wait is for
	// the watch.
	const messages = await vouchedNow(
		shown,
		m.nodeWord,
		served,
		again,
		m.workerLink !== undefined,
	);
	return { messages, drops };
}

/**
 * Says in the session's log each drop of `vouched`, and each question
 * that reads as a node's and that no node vouched for, which is then
 * asked as a peer's: nothing else would show why a node's question was
 * asked again, or a signal never shown.
 */
export function sayUnvouched(m: MeshState, vouched: Vouched): void {
	for (const [message, why] of vouched.drops) {
		m.pi.appendEntry(UNVOUCHED, {
			id: message.id,
			from: message.from,
			why: unvouched(message.from, message.id, why),
		});
	}
	for (const message of vouched.messages) {
		if (message.intent !== "question" || message.saidByNode) continue;
		if (!readsAsNode(message.from)) continue;
		m.pi.appendEntry(UNVOUCHED, {
			id: message.id,
			from: message.from,
			why: `Read mesh message ${message.id} from ${message.from} as a peer's question: its sender reads as a machine's node, and ${
				m.nodeWord.claims(message)
					? "this machine's node didn't say it to this session at a socket"
					: "it names another machine's node, which no node here vouches for"
			}, so it is owed an answer as any peer's is.`,
		});
	}
}

/** Whether a session elsewhere is taken to answer to an address, and on what. */
interface Elsewhere {
	/** Whether the peer gives up signing with the address. */
	readonly moves: boolean;
	/** What that rests on, as the session's log says it. */
	readonly on: string;
}

/**
 * Whether a session on another machine is taken to answer to `address`,
 * as a line signed `from` said. The one place the node is asked who
 * goes by an address: this machine's node's sessions say, where it
 * answers. A worker's node takes no such ask at its worker socket yet
 * (VTE40Q, 16 December 2026) and holds no session of another machine
 * to answer it from, and a lane whose quest's cell runs elsewhere
 * would be heard by nobody if the line moved nothing, so on a worker
 * the line is still taken at its name until the node takes the ask.
 */
async function answersElsewhere(
	m: MeshState,
	address: string,
	from: string,
): Promise<Elsewhere> {
	const said = `a line signed ${from} says a session on another machine answers to ${address}`;
	const sessions = await nodeSessionsAt(nodeSocket(m.env));
	if (sessions === undefined) {
		return m.workerLink === undefined
			? { moves: false, on: `${said}, and no node here says who does` }
			: {
					moves: true,
					on: `${said}, which rests on that name alone, since a worker's node can't be asked who does`,
				};
	}
	const here = thisMachine(m.env);
	const other = sessions.find(
		(one) =>
			one.address?.toUpperCase() === address &&
			one.id !== m.peer?.session &&
			one.machine !== undefined &&
			one.machine !== here,
	);
	return other?.machine === undefined
		? {
				moves: false,
				on: `${said}, and this machine's node lists none that does`,
			}
		: {
				moves: true,
				on: `this machine's node lists a session on ${other.machine} that answers to ${address}, as a line signed ${from} said`,
			};
}

/**
 * Heeds each of `messages` that says a session on another machine
 * answers to the address this peer signs with: where such a session
 * is taken to (`answersElsewhere`), the peer signs as itself before
 * it says more, so its words are taken, and goes on answering to the
 * address. A stale word cost eight live seats their names on 5
 * December, and a session this machine does see holding the address
 * takes it by the rules that need no word (lib/mesh/address.ts, and a
 * node's refusal of a presence, state.ts). Either way the session's
 * log says so, once an address: nothing else would show why it no
 * longer signs with it, or why its words signed so reach nobody.
 */
export async function heedHeldElsewhere(
	m: MeshState,
	messages: readonly Message[],
): Promise<void> {
	for (const message of messages) {
		const peer = m.peer;
		if (!peer) return;
		const held = heldElsewhereIn(message, sessionAddress(peer.session));
		if (held === undefined || peer.signature.toUpperCase() !== held) continue;
		const elsewhere = await answersElsewhere(m, held, message.from);
		if (m.peer !== peer) return;
		if (!elsewhere.moves) {
			if (!m.unmovedSaid.has(held)) {
				m.unmovedSaid.add(held);
				m.pi.appendEntry(UNVOUCHED, {
					id: message.id,
					from: message.from,
					why: `Left signing as ${held}: ${elsewhere.on}. If the line is true, what this session signs so reaches nobody past this machine until it starts or reloads again.`,
				});
			}
			continue;
		}
		if (!peer.signAsItself(held)) continue;
		m.pi.appendEntry(HELD_ELSEWHERE, {
			address: held,
			id: message.id,
			from: message.from,
			why: `${elsewhere.on}, so this session signs as ${peer.signature} until it starts or reloads again; it still answers to ${held}, so what is put to it there still arrives`,
		});
	}
}
