/**
 * Whose a hypha's work is: the person's, a cell's, or nobody's that
 * anything shows. One judge, read alike by a session's own end
 * (extensions/mesh-workflow/tools/end-self.ts) and by the close of a
 * hypha (extensions/quest-workflow/verbs/seal-asked.ts).
 *
 * Until 18 December 2026 each read the record its own way. That day
 * two sessions on one machine were told by their own end that the
 * person had their say first, and each closed minutes later with no
 * row laid: one wrote an `asker` line into its own record and ended
 * again, and one sealed its hypha, which asked a different question
 * of the same record. Both works were a cell's, but the two doors
 * stood open for work that is theirs.
 *
 * So the judge is here once, and goes by this, the stricter reading
 * where two could be made:
 *
 * - a record that names the person is theirs;
 * - a session once told the say is theirs stays told ({@link
 *   WorkFacts.told}): a line it writes into its own record since
 *   frees nothing alone. Only what it did not write frees it, which
 *   its own end reads (end-self.ts's `theirsBy`): its node's record of
 *   who asked its start, the named asker's yes by address ({@link
 *   askerSaidYes}), or, where neither can be had, the hypha's title
 *   and summary as they stood when it was told;
 * - a record that names nobody is theirs where its node may say they
 *   asked the session's start. Where its title or summary names a
 *   session as who it serves ({@link servesCell}) it is read as that
 *   cell's from the first call, unless the node says they asked the
 *   start themselves: the asking session's word that they stood
 *   behind it says whose voice a post may carry, not who asked. On a
 *   machine with no node to ask it is theirs, since unsure is theirs;
 *   on a worker machine nothing shows who asked, and it is nobody's;
 * - a record read by the cell its work split from is theirs where the
 *   node names no cell as who asked the session's start;
 * - a record that names nobody, and nothing else, is theirs where a
 *   line of the person's own stands in a log of its sessions;
 * - a line of theirs in a session a cell asked for does not make that
 *   cell's work their ask. What is theirs there is the line, so such
 *   work is held only where the newest line they typed in the session
 *   has no finished reply ({@link WorkFacts.unanswered}), and a log
 *   that can't be read makes it a maybe, which is no reason to ask
 *   them.
 *
 * What no record keeps: a hypha's title and summary as germinated. So
 * they are read as they stand at the first call, before a session has
 * been told anything it could write its way out of.
 */

import { hosted } from "../core/session/host.ts";
import type { QuestIndex } from "../internal/quest/discovery/discovery.ts";
import { askerRead } from "../internal/quest/fields/asker.ts";
import { FROM_PERSON, isAddress } from "./address.ts";
import type { Message } from "./message.ts";
import { type StartAsked, startAsked } from "./started-own.ts";
import { workerSocket } from "./worker-socket.ts";

/**
 * Who a hypha's record names as its asker: the person, nobody, a cell
 * by its own `asker` line or as the hypha that leads it, or a cell
 * only by the one its work `split` from.
 */
export type Named = "person" | "nobody" | "cell" | "split";

/** What a hypha's record says of whose it is, read once. */
export interface RecordSays {
	readonly named: Named;
	/** Whether its title or summary names a session as who it serves. */
	readonly serves: boolean;
}

/**
 * How a title or a summary names the session a hypha serves, each
 * ending on that session's address: work «for session X», «serving
 * cell X», a «probe of session X», or «asked by X».
 */
const SERVES: readonly RegExp[] = [
	/\b(?:for|serv(?:es|ing)|help(?:s|ing)?|(?:probe|helper|lane)\s+of)\s+(?:the\s+)?(?:session|cell)\s+([A-Za-z0-9]{6})\b/giu,
	/\basked\s+(?:for\s+)?by\s+(?:the\s+)?(?:(?:session|cell)\s+)?([A-Za-z0-9]{6})\b/giu,
];

/**
 * The session `words` name as who the work serves, by its address, or
 * nothing where they name none. Only an address in the capital letters
 * the mesh writes one in is taken, so a plain word of six letters
 * after «for session» names nobody.
 */
export function servesCell(words: string): string | undefined {
	for (const pattern of SERVES) {
		for (const [, address] of words.matchAll(pattern)) {
			if (
				address !== undefined &&
				address === address.toUpperCase() &&
				isAddress(address)
			) {
				return address;
			}
		}
	}
	return undefined;
}

/** What sits under a README's Summary heading, up to the next `##`. */
function summaryOf(body: string): string {
	const lines = body.split("\n");
	const at = lines.findIndex((line) => /^##\s.*\bSummary\s*$/u.test(line));
	if (at < 0) return "";
	const end = lines.findIndex((line, i) => i > at && line.startsWith("## "));
	return lines.slice(at + 1, end < 0 ? undefined : end).join("\n");
}

/**
 * What the record of the hypha `id` in `index` says of whose it is. A
 * record that isn't there or can't be read names nobody and serves
 * none.
 */
export function recordSays(
	index: QuestIndex | undefined,
	id: string,
): RecordSays {
	const doc = index?.quests.get(id)?.doc;
	const read = index === undefined ? undefined : askerRead(index, id);
	const serves =
		doc !== undefined &&
		servesCell(`${doc.title ?? ""}\n${summaryOf(doc.body)}`) !== undefined;
	if (read === undefined) return { named: "nobody", serves };
	if (read.asker === FROM_PERSON) return { named: "person", serves };
	return { named: read.split ? "split" : "cell", serves };
}

/**
 * What a session's node says of who asked its start; `unasked`, where
 * the machine has a node and it was not asked; nothing, where the
 * machine has none.
 */
export type NodeSaid = StartAsked | "unasked" | undefined;

/**
 * Ask this pi's node who asked its session's start, for a record that
 * names `named`. Only a record that names nobody, or a cell only by a
 * split, is asked of: any other is read as it stands. With `onIt`
 * false the session is none of the hypha's own, and a node speaks
 * only of the start of the session that asks it. In a conversation a
 * host runs the node speaks of the host's start alone, so it names
 * neither a cell nor the person.
 */
export async function nodeSaid(
	named: Named,
	onIt = true,
	socket: string | undefined = workerSocket(),
	ask: (socket: string) => Promise<StartAsked> = startAsked,
): Promise<NodeSaid> {
	if (socket === undefined) return undefined;
	if (!onIt || (named !== "nobody" && named !== "split")) return "unasked";
	return hosted() ? { cell: false } : ask(socket);
}

/** What the judge goes by. `W` is how a caller says a line of theirs. */
export interface WorkFacts<W> {
	readonly says: RecordSays;
	readonly node: NodeSaid;
	/**
	 * Whether the session was told, as it meant to end, that the person
	 * has their say first, and nothing it did not write has freed it.
	 */
	readonly told: boolean;
	/**
	 * What its sessions' logs say of the person writing; read last, and
	 * only for a record that names nobody.
	 */
	readonly wrote: () => W | undefined;
	/**
	 * What holds work a cell asked for: that the newest line the person
	 * typed in the session has no finished reply, or, where a caller
	 * reads them, a line of theirs in another session's log, which does
	 * not say how its reply ended. Read last, and only for such work.
	 */
	readonly unanswered: () => W | undefined;
	/** What either answers where a log can't be read and may hold a line. */
	readonly unread?: W;
}

/** Whose a hypha's work is, and by what. */
export type Whose<W> =
	| { readonly whose: "person"; readonly by: "asked" | "start" | "told" }
	| {
			readonly whose: "person";
			readonly by: "wrote" | "unanswered";
			readonly wrote: W;
	  }
	| { readonly whose: "maybe"; readonly wrote: W }
	| { readonly whose: "cell" }
	| { readonly whose: "nobody" };

/** Whose the work is, by the facts a caller read: the one judge. */
export function whoseWork<W>(facts: WorkFacts<W>): Whose<W> {
	const { named, serves } = facts.says;
	const node = typeof facts.node === "object" ? facts.node : undefined;
	const asked = { whose: "person", by: "asked" } as const;
	if (named === "person") return asked;
	if (facts.told) return { whose: "person", by: "told" };
	// A line of theirs makes nobody's work theirs, and holds a cell's
	// only where it has no finished reply; with none, the work is what
	// the record alone makes it.
	const byLine = (alone: "cell" | "nobody"): Whose<W> => {
		const by = alone === "cell" ? "unanswered" : "wrote";
		const wrote = facts[by]();
		if (wrote === undefined) return { whose: alone };
		if (wrote !== facts.unread) return { whose: "person", by, wrote };
		return alone === "nobody" ? { whose: alone } : { whose: "maybe", wrote };
	};
	if (named === "nobody") {
		if (node?.person === "asked") return asked;
		if (serves) return byLine("cell");
		if (node?.person === "behind" || facts.node === undefined) return asked;
		return byLine("nobody");
	}
	if (named === "split" && node !== undefined && !node.cell) {
		return { whose: "person", by: "start" };
	}
	return byLine("cell");
}

/** How an answer that says yes opens. */
const YES = /^\W*yes\b/iu;

/**
 * Whether the cell `asker` said yes by address to a question the
 * session going by `mine` addresses put, among `messages`: an answer
 * of its own, under that question, that opens with yes and is more
 * than a proposal. `aliases` gives every address a peer goes by. No
 * other cell's word, and no yes under a message that is not a
 * question of the session's own, counts. What the question asked is
 * not read: the yes is the asker's to give or keep.
 */
export function askerSaidYes(
	messages: readonly Message[],
	asker: string,
	mine: readonly string[],
	aliases: (address: string) => readonly string[] = (address) => [address],
): boolean {
	const own = new Set(mine.map((one) => one.toUpperCase()));
	const theirs = new Set(
		[asker, ...aliases(asker)].map((one) => one.toUpperCase()),
	);
	if ([...theirs].some((one) => own.has(one))) return false;
	const put = new Set(
		messages
			.filter(
				(message) =>
					message.intent === "question" && own.has(message.from.toUpperCase()),
			)
			.map((message) => message.id),
	);
	return messages.some(
		(message) =>
			message.re !== undefined &&
			put.has(message.re) &&
			message.proposes !== true &&
			theirs.has(message.from.toUpperCase()) &&
			YES.test(message.text),
	);
}
