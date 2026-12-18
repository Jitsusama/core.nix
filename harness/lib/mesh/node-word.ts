/**
 * The node's own word: what a machine's mycelium node says to a session
 * under its own name, `mycelium@<machine>`, and how a session knows a
 * line is one.
 *
 * A node asks a cell a question under its own name only to start the
 * cell's turn, and reads no answer (J181AW, 6 December 2026), so such a
 * question is owed none. But a `from` is only what its sender wrote:
 * any process of the account can lay a file in the messages folder under
 * that name, and a session elsewhere can sign so over a link (HBZALA,
 * 16 December 2026). So nothing is done for the node's word on the
 * strength of a name. A line is the node's own only where the node
 * vouches for it, and one merely signed so is any peer's.
 *
 * The carrier is the node's own (VTE40Q, 16 December 2026). A node
 * takes a line under its own machine's name only where it said that
 * line this run, with all it said (mycelium's `src/node/signals.rs`,
 * `judges`), and its sockets tell and serve only what it took. So a
 * line is the node's own word where all of these hold:
 *
 * - its `from` names this machine's node, since a node takes a line
 *   under another machine's node's name as it takes any peer's;
 * - it is no finding, since a node takes a finding under its own name
 *   that answers nothing though it never said it, as a link and a share
 *   write one by paths of their own;
 * - it is no program's line: one the node said for a program that is
 *   no session, with that program's label beside its name (message.ts,
 *   `programOf`), is the program's word, whose question reads an
 *   answer, and the node's own in nothing but the name it goes under;
 * - the node said it to this process at a socket, as written: told on
 *   a watch, the daemon socket's at home and the worker socket's where
 *   the node carries the mesh, or served by `get`.
 *
 * What a socket said is held here in memory, by id, and is never
 * written: a message read from a file carries no mark, so none can be
 * planted. A line the node said before this process started is vouched
 * for again only when a watch tells it again or a `get` serves it.
 *
 * Which machine is this one is read as the harness reads it everywhere
 * (`thisMachine`): the record its node writes, else the hostname. That
 * is the account's to write, as the path its node's socket is found at
 * is, so this holds against whoever can only lay a message or sign one
 * over a link, and no further. A socket that said its node's name
 * would let the name rest on the node too; none does yet.
 *
 * One edge is the node's to close (VTE40Q, dc9530bd): a watch tells a
 * line's body as its file reads at the telling, not as it read when the
 * node judged it, so a file rewritten under the id between the two is
 * told as rewritten.
 */

import { thisMachine } from "../internal/machine/machine.ts";
import { type Message, programOf } from "./message.ts";
import { isUnread, type Unread } from "./message-file.ts";
import { nodeGroupOf } from "./node-group.ts";
import { nodeOf } from "./node-name.ts";
import type { Said, Served } from "./receptor.ts";
import type { Transport } from "./transport.ts";

/**
 * The most lines held as said by the node at a socket; the oldest goes
 * first past it. A node says few lines under its own name, a question
 * a turn it starts, so this is days of them on a busy machine.
 */
export const NODE_WORDS_KEPT = 1024;

/**
 * Whether `from` reads as some machine's node's name: `mycelium` before
 * its `@` with case, digits and punctuation set aside, as mycelium's
 * `speaks_as_node` reads one, and anything at all after it. It is read
 * widely since it only ever narrows: it says who a line claims to be
 * from, and nothing of who wrote it.
 */
export function readsAsNode(from: string): boolean {
	return nodeOf(from) !== undefined;
}

/**
 * Whether `from` reads as the name `machine`'s node speaks as, whatever
 * its case and whichever of `-` and `_` the machine is spelled with: a
 * node writes each dash of its machine's name as an underscore.
 */
export function namesNodeOf(from: string, machine: string): boolean {
	const spelled = (name: string) => name.replace(/-/g, "_").toLowerCase();
	const named = nodeOf(from);
	return named !== undefined && spelled(named) === spelled(machine);
}

/**
 * What the node said of a line at a socket, to tell it from another
 * under its id: its words, and who it went to as the node names them.
 */
type Told = Pick<
	Said,
	"from" | "text" | "at" | "intent" | "re" | "supersedes" | "groups"
>;

/** Who a line went to, as one word however often and in whatever order they were named. */
function wentTo(groups: readonly string[] | undefined): string | undefined {
	return groups === undefined
		? undefined
		: [...new Set(groups)].sort().join(" ");
}

/**
 * Whether `message` is the line `told` was, as written, and put to
 * those it was put to: the node's own question re-aimed in its file is
 * a question the node never asked of whoever it now names.
 */
function asTold(message: Message, told: Told | undefined): boolean {
	return (
		told !== undefined &&
		told.from === message.from &&
		told.text === message.text &&
		told.at === message.at &&
		told.intent === message.intent &&
		told.re === message.re &&
		told.supersedes === message.supersedes &&
		wentTo(told.groups) === wentTo(message.to.map(nodeGroupOf))
	);
}

/** What this machine's node said to this process at a socket, under its own name. */
export interface NodeWord {
	/** A socket's watch told `message`: held where it is one the node vouches for. */
	told(message: Message): void;
	/** The node's `get` served `said` as the message `id`: held likewise. */
	served(id: string, said: Said): void;
	/**
	 * Whether `message` is one the node could vouch for: under this
	 * machine's node's name, no finding and no program's line, whoever
	 * wrote it.
	 */
	claims(message: Pick<Message, "from" | "intent" | "program">): boolean;
	/**
	 * Whether `message` is the node's own word: under this machine's
	 * node's name, no finding, no program's line, and said by the node
	 * at a socket as written.
	 */
	vouches(message: Message): boolean;
}

/**
 * What the node of the machine `here` names said to this process, kept
 * for the `most` lines said last. `here` is asked at each line that
 * reads as a node's, so a machine its node names after this starts is
 * known by that name from then on.
 */
export function createNodeWord(
	here: () => string,
	most: number = NODE_WORDS_KEPT,
): NodeWord {
	const said = new Map<string, Told>();
	// The machine's name is read only for a line under some node's name.
	const vouchable = (from: string, intent: string | undefined) =>
		intent !== "finding" && readsAsNode(from) && namesNodeOf(from, here());
	const hold = (id: string, told: Told) => {
		if (!vouchable(told.from, told.intent)) return;
		said.delete(id);
		said.set(id, told);
		if (said.size > most) {
			const oldest = said.keys().next().value;
			if (oldest !== undefined) said.delete(oldest);
		}
	};
	// A program's line is read by the label it carries, whatever the node
	// holds of it: the node is asked of none, and vouches for none as its
	// own.
	const claims = (message: Pick<Message, "from" | "intent" | "program">) =>
		programOf(message) === undefined && vouchable(message.from, message.intent);
	return {
		told: (message) =>
			hold(message.id, { ...message, groups: message.to.map(nodeGroupOf) }),
		served: (id, served) => hold(id, served),
		claims,
		vouches: (message) =>
			claims(message) && asTold(message, said.get(message.id)),
	};
}

/** The word of the node of the machine `env` says this one is. */
export function nodeWordOf(env: NodeJS.ProcessEnv): NodeWord {
	return createNodeWord(() => thisMachine(env));
}

/**
 * Whether `message` is one its machine's node vouched for as its own
 * word, as the transport that read it marked it ({@link vouchingNode}).
 */
export function saidByNode(message: Pick<Message, "saidByNode">): boolean {
	return message.saidByNode === true;
}

/**
 * `messages`, each marked as the node's own word where `word` vouches
 * for it now or comes to within `again`. One that claims to be the
 * node's and isn't vouched for yet is asked of the node by `served`,
 * at once and again after each of `again`, as a receptor's signal is
 * (receptor.ts): a line can be read from its file a moment before the
 * node tells or serves it as its own. Where no node answers `served`
 * the asking ends, unless `mayBeTold` says a watch may still tell it,
 * as a worker socket's does, which serves nothing. None waits where
 * none claims to be the node's.
 */
export async function vouchedNow(
	messages: readonly Message[],
	word: NodeWord,
	served: Served,
	again: readonly number[] = [],
	mayBeTold = false,
): Promise<Message[]> {
	const unvouched = () =>
		messages.filter((one) => word.claims(one) && !word.vouches(one));
	for (const wait of [0, ...again]) {
		const asking = unvouched();
		if (asking.length === 0) break;
		if (wait > 0) await new Promise((done) => setTimeout(done, wait));
		const said = await served(asking.map((one) => one.id));
		if (said === undefined && !mayBeTold) break;
		for (const [id, one] of said ?? []) word.served(id, one);
	}
	return messages.map((one) =>
		word.vouches(one) ? { ...one, saidByNode: true as const } : one,
	);
}

/**
 * `transport`, with each message it reads marked as the node's own word
 * where `word` vouches for it, and left as any peer's otherwise. Every
 * read goes through it, so a reader asks the message, never the node.
 */
export function vouchingNode(transport: Transport, word: NodeWord): Transport {
	const marked = (message: Message | undefined) =>
		message && word.vouches(message)
			? { ...message, saidByNode: true as const }
			: message;
	const markedNow = (read: Message | Unread | undefined) =>
		isUnread(read) ? read : marked(read);
	return {
		...transport,
		read: (id) => marked(transport.read(id)),
		readOff: async (id) => marked(await transport.readOff(id)),
		readOffNow: async (id) => markedNow(await transport.readOffNow(id)),
		readNow: (id) => markedNow(transport.readNow(id)),
	};
}
