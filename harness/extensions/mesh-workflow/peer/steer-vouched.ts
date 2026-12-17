/**
 * Asks this machine's node whether it laid a steer its session takes
 * (lib/mesh/steer-vouch.ts), and says in the session's log each time
 * a steer that claims the person isn't read on the node's vouch:
 * nothing else would show why his words came under the harness's
 * header, or that they were read by a name any writer could sign.
 *
 * A worker's node is asked too, on the link that holds the session's
 * presence: its worker socket answers a steer's mark there and on no
 * other connection, since a pi and the commands it runs are one
 * account on a worker. A steer the person asked at the machine that
 * made the worker crosses a link whose end has that node lay the mark
 * before it writes the inbox (mycelium's `link/asks/steered.rs`), so a
 * file anything else laid there has none.
 *
 * Which steers are asked of is the session's to say too: one with no
 * screen of pi's asks of a move to plain pi as well.
 */

import { setTimeout as later } from "node:timers/promises";
import { drawsNothing } from "../../../lib/internal/session/no-screen.ts";
import { NODE_PATIENCE_MS, nodeSocket } from "../../../lib/mesh/node.ts";
import { wasSteeredAt } from "../../../lib/mesh/node-steered.ts";
import type { Steer } from "../../../lib/mesh/steer.ts";
import {
	type AskedOfNode,
	type AsksOnLink,
	type AsksSteered,
	asksVouch,
	NOT_LAID,
	type Vouching,
} from "../../../lib/mesh/steer-vouch.ts";
import { STEER_UNVOUCHED } from "../delivery.ts";
import type { MeshState } from "./mesh.ts";

/** What the log says of a steer not read on the node's vouch, by what the asking came to. */
const WHY: Record<
	Exclude<Vouching["kind"], "vouched">,
	(name: string) => string
> = {
	nothing: (name) =>
		`Read the steer ${name} as a writer's nobody vouches for, though its file claims the person: ${NOT_LAID}. Its words reached the session under the harness's header, and an act it asked was not taken.`,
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

/** `asking`, or no node answering once `patience` has run out. */
function within(
	asking: Promise<Vouching | undefined>,
	patience: number,
): Promise<Vouching | undefined> {
	let timer: NodeJS.Timeout | undefined;
	const late = new Promise<Vouching>((resolve) => {
		timer = setTimeout(() => resolve({ kind: "unreached" }), patience);
	});
	return Promise.race([asking, late]).finally(() => clearTimeout(timer));
}

/**
 * What a worker's node says of `asked` on the link `asks` it by, each
 * ask within `patience`. A link that holds no presence, as one does
 * while it opens at a start or after a drop, never said the ask, so it
 * is said once more after `patience`; one a node took is never said
 * again, since a node answers once for a steer, and a link that
 * still holds none reads as no node answering.
 */
async function askedOnLink(
	asks: AsksOnLink,
	asked: AskedOfNode,
	patience: number,
): Promise<Vouching> {
	const first = await within(asks(asked), patience);
	if (first !== undefined) return first;
	// Held by no session's end: the wait keeps no process alive.
	await later(patience, undefined, { ref: false });
	return (await within(asks(asked), patience)) ?? { kind: "unreached" };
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
 * said once a session; a steer no node vouched for, and one no node
 * answered for, once a file.
 */
export function steerVouches(
	m: Asking,
	asks: typeof wasSteeredAt = wasSteeredAt,
	patience: number = NODE_PATIENCE_MS,
): AsksSteered {
	let byNameSaid = false;
	return async (asked) => {
		const link = m.workerLink;
		const vouching =
			link === undefined
				? await asks(nodeSocket(m.env), asked, patience)
				: await askedOnLink(link.steered, asked, patience);
		if (vouching.kind === "vouched") return vouching;
		if (vouching.kind === "older") {
			if (byNameSaid) return vouching;
			byNameSaid = true;
		}
		try {
			m.pi.appendEntry(STEER_UNVOUCHED, {
				address: asked.address,
				name: asked.name,
				read: vouching.kind === "nothing" ? "unvouched" : "by-name",
				why: WHY[vouching.kind](asked.name),
			});
		} catch {
			// A session ended while its node answered has no log to say it
			// in: the answer stands, where a throw would read as no node
			// answering and a steer no node vouched for be read by name.
		}
		return vouching;
	};
}
