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
 *
 * A worker's node is asked nothing here. A session reaches it by its
 * worker socket alone, which serves no `get` and lists no sessions, so
 * whatever answered at the path a node's own socket has at home would
 * be no node: the lanes' own account can bind it. There the node's
 * say is what its watch tells.
 */

import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import { heldElsewhereIn, sessionAddress } from "../../../lib/mesh/address.ts";
import { type Message, programOf } from "../../../lib/mesh/message.ts";
import {
	nodeSessionsAt,
	nodeSocket,
	servedAt,
} from "../../../lib/mesh/node.ts";
import { readsAsNode, vouchedNow } from "../../../lib/mesh/node-word.ts";
import {
	readsAsReceptor,
	type Served,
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

/** A node that serves nothing, as a worker's serves a session nothing. */
const SERVES_NOTHING: Served = async () => undefined;

/**
 * What serves the node's own word to this session: its node's `get`,
 * and on a worker nothing, where the path asked would be no node's.
 */
export function nodeWordServed(m: MeshState): Served {
	return m.workerLink === undefined
		? (ids) => servedAt(nodeSocket(m.env), ids)
		: SERVES_NOTHING;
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
 * must. That holds of what a node serves. On a worker the node's say
 * is its watch's, which this process opens only once its link holds
 * its presence, so a start there waits each of the waits for the watch
 * to tell a question the node woke it with.
 */
export async function vouchedArrivals(
	m: MeshState,
	arrived: readonly Message[],
	starting: boolean,
): Promise<Vouched> {
	const once = starting ? VOUCH_AGAIN_MS.slice(0, 1) : VOUCH_AGAIN_MS;
	const drops: [Message, Unvouched][] = [];
	const shown = arrived.some((one) => readsAsReceptor(one.from))
		? await vouchedOnly(
				arrived,
				(ids) => servedAt(nodeSocket(m.env), ids),
				(message, why) => drops.push([message, why]),
				once,
			)
		: arrived;
	const onWorker = m.workerLink !== undefined;
	const messages = await vouchedNow(
		shown,
		m.nodeWord,
		nodeWordServed(m),
		onWorker ? VOUCH_AGAIN_MS : once,
		onWorker,
	);
	return { messages, drops };
}

/**
 * Asks the node, off this call, for each of `messages` that could be
 * its own word and isn't vouched for yet, so a later read of one it
 * serves is marked: a reader that can't wait, as the session's own
 * reading can't, asks so once a message.
 */
export function askNodeFor(m: MeshState, messages: readonly Message[]): void {
	// What it serves is held by the word; nothing here waits on it.
	void vouchedNow(messages, m.nodeWord, nodeWordServed(m));
}

/**
 * Whether the node has come to vouch for `message` since it was handed
 * over as a peer's, as for one read from its file a moment before the
 * node told it. It is then owed no answer, and is asked again no more.
 */
export function vouchedSince(m: MeshState, message: Message): boolean {
	if (!m.nodeWord.vouches(message)) return false;
	m.owing.withdrawn(message.id);
	return true;
}

/**
 * Says in the session's log each drop of `vouched`, and each question
 * that reads as a node's and that no node vouched for, which is then
 * asked as a peer's: nothing else would show why a node's question was
 * asked again, or a signal never shown. One a node said for a program
 * is told to its session as that program's, so nothing is said of it.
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
		if (!readsAsNode(message.from) || programOf(message)) continue;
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
 * the line is still taken at its name until the node takes the ask,
 * whatever answers at the path a node's own socket would have.
 *
 * A session the node lists as ended bears nothing out: a quest that
 * moved machines leaves one behind, and it holds no address. One it
 * can't reach now still does, as a machine asleep holds its sessions'
 * addresses. This machine is the one the node lists this session on,
 * where it lists it, so both names are the node's own.
 */
async function answersElsewhere(
	m: MeshState,
	address: string,
	from: string,
): Promise<Elsewhere> {
	const said = `a line signed ${from} says a session on another machine answers to ${address}`;
	if (m.workerLink !== undefined) {
		return {
			moves: true,
			on: `${said}, which rests on that name alone, since a worker's node can't be asked who does`,
		};
	}
	const sessions = await nodeSessionsAt(nodeSocket(m.env));
	if (sessions === undefined) {
		return { moves: false, on: `${said}, and no node here says who does` };
	}
	const own = m.peer?.session;
	const here =
		sessions.find((one) => one.id === own)?.machine ?? thisMachine(m.env);
	const other = sessions.find(
		(one) =>
			one.address?.toUpperCase() === address &&
			one.id !== own &&
			one.state !== "ended" &&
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
 * The node is asked once an address for the messages heard together,
 * so a run of such lines costs it one listing, not one each.
 */
export async function heedHeldElsewhere(
	m: MeshState,
	messages: readonly Message[],
): Promise<void> {
	const asked = new Map<string, Elsewhere>();
	for (const message of messages) {
		const peer = m.peer;
		if (!peer) return;
		const held = heldElsewhereIn(message, sessionAddress(peer.session));
		if (held === undefined || peer.signature.toUpperCase() !== held) continue;
		const elsewhere =
			asked.get(held) ?? (await answersElsewhere(m, held, message.from));
		asked.set(held, elsewhere);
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
