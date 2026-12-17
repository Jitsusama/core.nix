/**
 * Asks this machine's node whether it laid a steer its session takes
 * (lib/mesh/steer-vouch.ts), and says in the session's log each time
 * a steer that claims the person isn't read on the node's vouch:
 * nothing else would show why his words came under the harness's
 * header, or that they were read by a name any writer could sign.
 *
 * A worker's node is asked nothing yet. A session reaches it by its
 * worker socket alone, and a steer the person typed at the machine
 * that made the worker crosses a link whose end writes the inbox
 * itself, so that node holds no mark for it (E3SIB2, 16 December
 * 2026). There a steer is read by its name, as on a node from before
 * the word, until the worker socket takes the word and the link's end
 * lays its mark.
 *
 * Which steers are asked of is the session's to say too: one with no
 * screen of pi's asks of a move to plain pi as well.
 */

import { drawsNothing } from "../../../lib/internal/session/no-screen.ts";
import { nodeSocket } from "../../../lib/mesh/node.ts";
import { wasSteeredAt } from "../../../lib/mesh/node-steered.ts";
import type { Steer } from "../../../lib/mesh/steer.ts";
import {
	type AsksSteered,
	asksVouch,
	NOT_LAID,
	type Vouching,
} from "../../../lib/mesh/steer-vouch.ts";
import { STEER_UNVOUCHED } from "../delivery.ts";
import type { MeshState } from "./mesh.ts";

/** What a worker's node, asked nothing, reads as. */
const NOT_ASKED: Vouching = { kind: "older" };

/** What the log says of a steer not read on the node's vouch, by what the asking came to. */
const WHY: Record<
	Exclude<Vouching["kind"], "vouched">,
	(name: string) => string
> = {
	nothing: (name) =>
		`Read the steer ${name} as a writer's nobody vouches for, though its file claims the person: ${NOT_LAID}. Its words reached the session under the harness's header, and an act it asked was not taken.`,
	older: (name) =>
		`Read the steer ${name} by the name its file claims, as every steer that claims the person is read here until a node answers for them: no node of this machine knows the word that says whether it laid a steer (it is from before the word, a worker's, which isn't asked yet, or there is none). Said once a session.`,
	unreached: (name) =>
		`Read the steer ${name} by the name its file claims: no node answered here to say whether it laid it, and one that says nothing can't be told from one from before the word.`,
};

/** The parts of a session's mesh state the asking reads. */
export interface Asking {
	readonly env: MeshState["env"];
	/** Where the session's log entries are written. */
	readonly pi: Pick<MeshState["pi"], "appendEntry">;
	/** The session's link to a worker's node, where it runs on one. */
	readonly workerLink: unknown;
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
 * to this machine's node at home, and nothing on a worker. That no
 * node here knows the word is said once a session; a steer no node
 * vouched for, and one no node answered for, once a file.
 */
export function steerVouches(
	m: Asking,
	asks: typeof wasSteeredAt = wasSteeredAt,
): AsksSteered {
	let byNameSaid = false;
	return async (asked) => {
		const vouching =
			m.workerLink === undefined
				? await asks(nodeSocket(m.env), asked)
				: NOT_ASKED;
		if (vouching.kind === "vouched") return vouching;
		if (vouching.kind === "older") {
			if (byNameSaid) return vouching;
			byNameSaid = true;
		}
		m.pi.appendEntry(STEER_UNVOUCHED, {
			address: asked.address,
			name: asked.name,
			read: vouching.kind === "nothing" ? "unvouched" : "by-name",
			why: WHY[vouching.kind](asked.name),
		});
		return vouching;
	};
}
