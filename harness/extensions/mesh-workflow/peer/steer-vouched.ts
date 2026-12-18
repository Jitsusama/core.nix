/**
 * Asks this machine's node whether it laid a steer its session takes
 * (lib/mesh/steer-vouch.ts), and says in the session's log each time
 * a steer that claims the person isn't read on the node's vouch:
 * nothing else would show why his words came under the harness's
 * header, or that they were read by a name any writer could sign.
 * An answer that is read on it is said there too, by its talk and
 * what the node proved and never by what it answered, so a pick taken
 * as his is read from an entry and not from the log's silence.
 *
 * A worker's node is asked too, on the link that holds the session's
 * presence: its worker socket answers a steer's mark there and on no
 * other connection, since a pi and the commands it runs are one
 * account on a worker. A steer the person asked at the machine that
 * made the worker crosses a link whose end has that node lay the mark
 * before it writes the inbox (mycelium's `link/asks/steered.rs`), so a
 * file anything else laid there has none.
 *
 * A link's node that never answers is read as no node is, by the
 * file's name, until that node has answered for one steer: from then
 * it is known to hold the word, so a steer it says nothing of in time
 * is asked again, and one still unanswered is not taken. Asked again
 * first, since his own pick turned away on one slow answer is an
 * answer of his not delivered.
 *
 * Which steers are asked of is the session's to say too: one with no
 * screen of pi's asks of a move to plain pi as well.
 */

import { drawsNothing } from "../../../lib/internal/session/no-screen.ts";
import { rehearsalHere } from "../../../lib/internal/session/rehearsal.ts";
import { NODE_PATIENCE_MS, nodeSocket } from "../../../lib/mesh/node.ts";
import { wasSteeredAt } from "../../../lib/mesh/node-steered.ts";
import type { Steer } from "../../../lib/mesh/steer.ts";
import {
	type AskedOfNode,
	type AsksOnLink,
	type AsksSteered,
	asksVouch,
	NOT_ANSWERED,
	NOT_LAID,
	type Vouching,
} from "../../../lib/mesh/steer-vouch.ts";
import { ANSWER_VOUCHED, STEER_UNVOUCHED } from "../delivery.ts";
import type { MeshState } from "./mesh.ts";

/** What the log says of a steer not read on the node's vouch, by what the asking came to. */
const WHY: Record<
	Exclude<Vouching["kind"], "vouched">,
	(name: string) => string
> = {
	nothing: (name) =>
		`Read the steer ${name} as a writer's nobody vouches for, though its file claims the person: ${NOT_LAID}. Its words reached the session under the harness's header, and an act it asked was not taken.`,
	unanswered: (name) =>
		`Read the steer ${name} as a writer's nobody vouches for, though its file claims the person: ${NOT_ANSWERED}. Its words reached the session under the harness's header, and an act it asked was not taken.`,
	"no-talk": (name) =>
		`Read the answer ${name} by the name its file claims, though this machine's node didn't vouch for it: it names no talk, so it couldn't be turned back, and dropped it would be an answer of the person's untaken and unsaid.`,
	older: (name) =>
		`Read the steer ${name} by the name its file claims, as every steer that claims the person is read here until a node answers for them: no node of this machine knows the word that says whether it laid a steer (it is from before the word, or there is none). Said once a session.`,
	unreached: (name) =>
		`Read the steer ${name} by the name its file claims: no node answered here to say whether it laid it, and one that says nothing can't be told from one from before the word.`,
};

/** The parts of a session's mesh state the asking reads. */
export interface Asking {
	readonly env: MeshState["env"];
	/** Where the session's log entries are written. */
	readonly pi: Pick<MeshState["pi"], "appendEntry">;
	/** The session's link to a worker's node, where it runs on one. */
	readonly workerLink: { readonly steered: AsksOnLink } | undefined;
}

/** How often a link is asked of one steer once its node is known to hold the word. */
const ASKS_OF_A_NODE_THAT_KNOWS = 3;

/** How often one is asked where its node isn't: again only for an ask never said. */
const ASKS_OF_A_NODE_UNKNOWN = 2;

/** An ask of a link, and whether the link has said by now that it never said it. */
interface Ask {
	readonly heard: Promise<Vouching | undefined>;
	unsaid: boolean;
}

/** `asked` put to the link `asks` it by. */
function askOf(asks: AsksOnLink, asked: AskedOfNode): Ask {
	const ask: Ask = {
		// A link that throws said as little as one that dropped.
		heard: asks(asked).catch((): Vouching => ({ kind: "unreached" })),
		unsaid: false,
	};
	void ask.heard.then((heard) => {
		ask.unsaid = heard === undefined;
	});
	return ask;
}

/**
 * The first answer a node gives to any of `said`, or no node
 * answering once `patience` has run out. An ask said earlier counts:
 * a node answers once for a steer, so its late answer to the first
 * ask is the one that holds its vouch.
 */
function answerWithin(
	said: readonly Ask[],
	patience: number,
): Promise<Vouching> {
	return new Promise((resolve) => {
		// Held by no session's end: the wait keeps no process alive.
		const late = setTimeout(() => resolve({ kind: "unreached" }), patience);
		late.unref();
		for (const { heard } of said)
			void heard.then((answer) => {
				if (answer === undefined || answer.kind === "unreached") return;
				clearTimeout(late);
				resolve(answer);
			});
	});
}

/**
 * What a worker's node says of `asked` on the link `asks` it by, each
 * ask within `patience`. A link that holds no presence, as one does
 * while it opens at a start or after a drop, never said the ask, so it
 * is said once more after `patience`. Where the node isn't known to
 * hold the word, an ask it took is never said again, and a link that
 * answers nothing reads as no node answering. Where it `knows`, every
 * ask left unanswered is said again, to a count, and one still
 * unanswered is said so.
 */
async function askedOnLink(
	asks: AsksOnLink,
	asked: AskedOfNode,
	patience: number,
	knows: boolean,
): Promise<Vouching> {
	const said: Ask[] = [];
	const most = knows ? ASKS_OF_A_NODE_THAT_KNOWS : ASKS_OF_A_NODE_UNKNOWN;
	while (said.length < most) {
		const ask = askOf(asks, asked);
		said.push(ask);
		const answer = await answerWithin(said, patience);
		if (answer.kind !== "unreached") return answer;
		if (!knows && !ask.unsaid) break;
	}
	return { kind: knows ? "unanswered" : "unreached" };
}

/**
 * Which steers a session's steering asks its node of: `asksVouch`'s,
 * read with whether the session was bound with no screen of pi's as
 * each steer is taken, since it is bound after its steering starts.
 */
export function steerAsks(
	m: Pick<MeshState, "ctx">,
): (steer: Steer) => boolean {
	return (steer) =>
		asksVouch(steer, m.ctx !== undefined && drawsNothing(m.ctx));
}

/**
 * The asker a session's steering takes its inboxes with: `asks` put
 * to this machine's node at home, and the session's link asked on a
 * worker, each within `patience`. That no node here knows the word is
 * said once a session; a steer no node vouched for, one a node that
 * knows the word left unanswered, and one no node answered for, once
 * a file. So is an answer a node vouched for: which node, the one on
 * the session's `link` or the one at this machine's `socket`, when
 * and from which surface it proved the asking, none where it proved
 * his own login, and the talk the answer names. Either entry names
 * the approval an answer was given to, where it was given to one.
 * An answer vouched in a session started as a rehearsal, given to
 * no approval, says `rehearsal: true`: it answered a rehearsal's
 * want, which the person's machine lets only the rehearsal's own
 * hand answer. That is all the session can tell of whose hand it
 * was, and where it can't it says nothing.
 */
export function steerVouches(
	m: Asking,
	asks: typeof wasSteeredAt = wasSteeredAt,
	patience: number = NODE_PATIENCE_MS,
): AsksSteered {
	let byNameSaid = false;
	let linkKnows = false;
	// A session ended while its node answered has no log to say it in:
	// the answer stands, where a throw would read as no node answering
	// and a steer no node vouched for be read by name.
	const say = (type: string, said: object): void => {
		try {
			m.pi.appendEntry(type, said);
		} catch {
			// Nothing to say it in, and the node's word holds without it.
		}
	};
	return async (asked, answer) => {
		const link = m.workerLink;
		const heard =
			link === undefined
				? await asks(nodeSocket(m.env), asked, patience)
				: await askedOnLink(link.steered, asked, patience, linkKnows);
		if (link !== undefined)
			linkKnows ||= heard.kind === "vouched" || heard.kind === "nothing";
		const left = heard.kind === "nothing" || heard.kind === "unanswered";
		// A worker's answer with no talk to be turned back under (`answerAsked`).
		const noTalk = answer !== undefined && answer.talk === undefined;
		const vouching: Vouching =
			link !== undefined && left && noTalk ? { kind: "no-talk" } : heard;
		const approval = answer?.approval;
		const toApproval = approval === undefined ? {} : { approval };
		if (vouching.kind === "vouched") {
			const { at, surface } = vouching.vouch;
			if (answer !== undefined)
				say(ANSWER_VOUCHED, {
					address: asked.address,
					name: asked.name,
					node: link === undefined ? "socket" : "link",
					at,
					...(surface === undefined ? {} : { surface }),
					...(answer.talk === undefined ? {} : { talk: answer.talk }),
					...toApproval,
					...(rehearsalHere() && approval === undefined
						? { rehearsal: true }
						: {}),
				});
			return vouching;
		}
		if (vouching.kind === "older") {
			if (byNameSaid) return vouching;
			byNameSaid = true;
		}
		const unvouched =
			vouching.kind === "nothing" || vouching.kind === "unanswered";
		say(STEER_UNVOUCHED, {
			address: asked.address,
			name: asked.name,
			read:
				vouching.kind === "no-talk"
					? "by-name-no-id"
					: unvouched
						? "unvouched"
						: "by-name",
			why: WHY[vouching.kind](asked.name),
			...toApproval,
		});
		return vouching;
	};
}
