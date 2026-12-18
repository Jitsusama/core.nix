/**
 * What the mesh tells a repository's network by itself when a session
 * merges a change there: one line naming the change, what it is, what
 * it means to the person when the merge said so, what it landed as,
 * what undoes it and what its merge said is known wrong with it, and
 * where to open it.
 *
 * Notes of a landed change went up to orchestrators by hand, 220 of
 * them on Sunday 15 November, so one conversation heard every landing
 * of its whole tree. The sessions a change touches are the ones working
 * in its repository, who rebase over it, so the note goes to that
 * network, `#repo/<name>`, the group each is in by its work (scope.ts).
 * Joel reads landings in the launcher's Landed, from the session's
 * presence, so nothing here goes to him or to an orchestrator
 * (QEST-20261115-FZ9MFJ, "A Web, Not a Funnel").
 *
 * A plan item ticked is the session's own progress and tells nobody.
 * A merge nobody said, which a session found by reading its quest's
 * changes (lib/mesh/looks/untold.ts), is told as found: the network
 * still rebases over it, and its fixed line for the person says
 * nothing a peer needs.
 *
 * A merge that said its change alters nothing the person meets keeps
 * no line for them (lib/internal/session/landing-line.ts), and its
 * note says so in the word the merge said: left out, the note read as
 * one of a merge that gave no line at all, and what counts the merges
 * that showed the person nothing never weighed it.
 *
 * The note says what a peer acts on, so the landing is said once.
 * While it named the change alone, each writer wrote a second line by
 * hand with the commit, what undoes it and what is known wrong, to the
 * same network and to the cells that keep what the change touches
 * (lib/internal/session/landing-wrong.ts has the count). All three are
 * the merge's own, so none is said of a merge that was found, whose
 * finder would be guessing at another's change, or by a quest kept
 * home, which says none of its session's words.
 *
 * The note is also the one word of a landing every machine hears,
 * whatever made the merge, so its reader lives here beside its
 * writer ({@link landingNoted}): a session that hears a change of its
 * quest's said landed knows it was said, and never calls it a merge
 * nobody told the person of (peer/landing-heard.ts).
 */

import { NOTHING_FOR_PERSON } from "../../lib/internal/session/landing-line.ts";
import type { Landing } from "../../lib/internal/session/landings.ts";
import { namesChange, proposedKey } from "../../lib/mesh/looks/own-changes.ts";
import type { Message } from "../../lib/mesh/message.ts";
import { senderIdentity } from "../../lib/mesh/message.ts";
import type { Peer } from "../../lib/mesh/peer.ts";
import { repositoryGroup } from "../../lib/mesh/scope.ts";
import type { Transport } from "../../lib/mesh/transport.ts";

/** A plan document's id, which a ticked item's ref opens with. */
const DOCUMENT_ID = /^[A-Z]+-\d{8}-[A-Z0-9]+$/;

/** The longest a landing's own words are quoted at. */
const SAID_CHARS = 240;

/** How much of a commit's id a note says, as git abbreviates one. */
const COMMIT_CHARS = 12;

/**
 * The repository network a landing is told to: a change merged, named
 * `repo#number`, to `#repo/<repo>`; nothing for a plan item or any
 * other ref.
 */
export function repositoryOf(landing: Landing): string | undefined {
	// A review approved names a change too, and merged nothing.
	if (landing.approval !== undefined) return undefined;
	return networkOf(landing.ref);
}

/** The repository network a change named `repo#number` is told to, or none. */
function networkOf(ref: string): string | undefined {
	const hash = ref.lastIndexOf("#");
	if (hash <= 0) return undefined;
	const repository = ref.slice(0, hash);
	if (DOCUMENT_ID.test(repository)) return undefined;
	if (!/^\d+$/.test(ref.slice(hash + 1))) return undefined;
	return repositoryGroup(repository);
}

/** How a note says a merge its sender made, between who and what. */
const LANDED = "landed";

/** How a note says a merge its sender found, which nobody had said. */
const FOUND = "found";

/** What every note closes on, signed by the peer that said it. */
function closing(signature: string): string {
	return `Said by the mesh; feedback to ${signature}.`;
}

/**
 * What a node puts before the words of a message it carried in from
 * another machine, which is where a landing said elsewhere comes from.
 */
const CARRIED_IN = /^\[said on [^\]\n]*\] /;

/** A landing as its note names it: the change, and the page it opens. */
export interface NotedLanding {
	readonly ref: string;
	readonly url: string;
}

/**
 * The landing `message` says, where it is the note
 * {@link tellRepository} writes of a merge its sender made, or none.
 *
 * Held to the note's whole frame, so nothing in a title reads as one
 * or hides one: an fyi to one repository's network, the network its
 * change names, that opens on its sender landing that change and
 * closes on the mesh's mark under the same signature, with the
 * change's page as its last word before the mark. A merge told as
 * found is no such word, since nobody said that one; nor is a note
 * with no page, which names no change a record could be asked of,
 * and whose last word before the mark is the end of a sentence, so
 * it ends on the full stop no page ends on.
 */
export function landingNoted(message: Message): NotedLanding | undefined {
	const [group, ...others] = message.to;
	if (message.intent !== "fyi" || !group || others.length > 0) return undefined;
	const text = message.text.replace(CARRIED_IN, "");
	const opening = `${message.from} ${LANDED} `;
	const mark = ` ${closing(message.from)}`;
	if (!text.startsWith(opening) || !text.endsWith(mark)) return undefined;
	const said = text.slice(opening.length, -mark.length);
	const ref = /^(\S+#\d+)[,.]/.exec(said)?.[1];
	if (!ref || networkOf(ref) !== group) return undefined;
	const url = said.slice(said.lastIndexOf(" ") + 1);
	if (url.endsWith(".") || !namesChange(proposedKey(url))) return undefined;
	return { ref, url };
}

/**
 * Whether `message` is a note the mesh wrote by itself of a merge
 * ({@link tellRepository}), said as landed or as found: an fyi to one
 * place, as a repository's network is, that opens on its sender and one of those two words and
 * closes on the mesh's mark under the same signature.
 *
 * Looser than {@link landingNoted}, which a record is written on: this
 * one only says whose news a message is, so a line a cell wrote in
 * the note's frame makes that line a glance and nothing else.
 */
export function saidByMesh(
	message: Pick<Message, "from" | "to" | "intent" | "text">,
): boolean {
	if (message.intent !== "fyi" || message.to.length !== 1) return false;
	const text = message.text.replace(CARRIED_IN, "");
	return (
		[LANDED, FOUND].some((how) => text.startsWith(`${message.from} ${how} `)) &&
		text.endsWith(` ${closing(message.from)}`)
	);
}

/**
 * Tell the network of the repository `landing` merged into that it
 * landed, as an fyi signed by `peer`; nothing for a landing that names
 * no change, or one this peer already said landed, as a merge said
 * again when its queue settles.
 */
export function tellRepository(
	peer: Pick<Peer, "signature" | "keepsHome" | "landings">,
	transport: Pick<Transport, "send">,
	landing: Landing,
): Message | undefined {
	const group = repositoryOf(landing);
	if (!group) return undefined;
	if (peer.landings.some((one) => one.ref === landing.ref)) return undefined;
	// A quest kept home says none of its session's words: the change's
	// reference and page are the repository's own, and say enough.
	const named = peer.keepsHome
		? landing.ref
		: `${landing.ref}, ${quoted(landing.what)}`;
	const forPerson = landing.nothingForPerson
		? NOTHING_FOR_PERSON
		: landing.person && quoted(landing.person);
	const said = [
		landing.untold
			? `${peer.signature} ${FOUND} ${named}, merged, and nobody had said it landed.`
			: `${peer.signature} ${LANDED} ${named}.`,
		...(forPerson && !landing.untold && !peer.keepsHome
			? [`For the person: ${forPerson}.`]
			: []),
		...(landing.untold || peer.keepsHome ? [] : mergesOwn(landing)),
		...(landing.url ? [landing.url] : []),
		closing(peer.signature),
	];
	return transport.send({
		from: peer.signature,
		to: [group],
		intent: "fyi",
		text: said.join(" "),
		...senderIdentity(),
	});
}

/**
 * What a merge said of its own landing, a sentence each where it
 * said one: the commit it landed as, what undoes it, and what is
 * known wrong with it, whole, since it was bound as it was kept.
 */
function mergesOwn(landing: Landing): string[] {
	return [
		...(landing.commit
			? [`Merged as ${landing.commit.slice(0, COMMIT_CHARS)}.`]
			: []),
		...(landing.undo ? [`Undo: ${quoted(landing.undo)}.`] : []),
		...(landing.wrong ? [`Known wrong: ${landing.wrong}.`] : []),
	];
}

function quoted(said: string): string {
	const line = said.replace(/\s+/g, " ").trim().replace(/\.$/, "");
	return line.length <= SAID_CHARS
		? line
		: `${line.slice(0, SAID_CHARS - 1).trimEnd()}\u2026`;
}
