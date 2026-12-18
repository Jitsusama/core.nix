/**
 * The word a session's start gave of why it stays on its machine, as
 * the session takes it: read from its environment or its seed, held
 * to the bound on how many stay so, and told to the session once
 * (lib/mesh/presence-stays.ts says what the word is and why).
 *
 * The word comes two ways. A starter that begins the pi itself leaves
 * it in that pi's environment, read as the peer is made. A node says
 * it in the seed, which the quest workflow reads at the same start and
 * says on pi's own events, before the peer is made or after it:
 * whichever handler pi runs first, the word is held by session until
 * the peer reads it, as what a session runs is (bus.ts).
 *
 * It is settled once a run, at the first publish that finds a word:
 * taken, and said in the presence from then on, or not taken, on a
 * worker machine or where the machine has its most. Either way the
 * session is told in its own conversation, so its model knows what
 * became of the word and tells whoever gave it where it wasn't taken.
 * A word the session's own presence here already says, as a hold
 * begun again hands the same seed, is said on untold and uncounted.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { hosted, sessionEnv } from "../../../lib/core/session/index.ts";
import { onRoom } from "../../../lib/internal/away/room.ts";
import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import { sessionAddress } from "../../../lib/mesh/address.ts";
import type { Presence } from "../../../lib/mesh/presence.ts";
import {
	onStaysGiven,
	type Staying,
	type Stays,
	type StaysGiven,
	staysSettled,
	staysTold,
	takeStays,
} from "../../../lib/mesh/presence-stays.ts";
import type { MeshState } from "./mesh.ts";

/** What a session's log notes of a start's word that was out of shape. */
export const STAYS_MISSHAPEN = "mesh-stays-misshapen";

/** What a session is told of the word its start gave that it stays. */
export const STAYS_TOLD = "mesh-stays";

/**
 * Hear each start's word read from a seed, held by session until its
 * peer reads it; a peer already made says it with its next refresh.
 */
export function hearStaysGiven(m: MeshState): void {
	if (!m.pi.events) return;
	onStaysGiven(m.pi.events, (said) => {
		m.staysGiven ??= new Map();
		m.staysGiven.set(said.session, said.given);
		if (said.session !== m.peer?.session) return;
		try {
			m.peer.refresh();
		} catch {
			// Unsaid for now: its next publish reads the word held above.
		}
	});
}

/**
 * The live sessions on this machine, `session` aside, whose presence
 * says they stay by a start's word: those `all` lists with no other
 * machine named and no end said.
 */
export function stayingHere(
	all: readonly Presence[],
	session: string,
): Staying[] {
	return all.flatMap((one) =>
		one.session !== session &&
		one.machine === undefined &&
		one.ended === undefined &&
		one.stays !== undefined
			? [
					{
						...one.stays,
						address: one.addresses[0] ?? sessionAddress(one.session),
					},
				]
			: [],
	);
}

/** Whether `said` is the word `given` gives, by the same cell. */
function sameWord(said: Stays | undefined, given: StaysGiven): said is Stays {
	return said?.why === given.why && said.by === given.by;
}

/**
 * Why `session` stays, for its peer to read at each publish: the word
 * its start left in its environment, taken out of what its own
 * children get, or the one read from its seed, settled the first time
 * either is there. Nothing while no word has come, and nothing for
 * the rest of the run once one wasn't taken.
 */
export function staysAtStart(
	m: MeshState,
	started: ExtensionContext,
	session: string,
): () => Stays | undefined {
	const held = hosted() ? sessionEnv(started) : undefined;
	const note = (type: string, data: unknown) => {
		try {
			m.pi.appendEntry(type, data);
		} catch {
			// With no log to write to, only the note is lost.
		}
	};
	const left = takeStays(
		{
			get: (name) => (held ? held.get(name) : m.env[name]),
			delete: (name) => {
				held?.delete(name);
				delete m.env[name];
			},
		},
		(said) => note(STAYS_MISSHAPEN, { said }),
	);
	let settled: { readonly stays: Stays | undefined } | undefined;
	return () => {
		if (settled) return settled.stays;
		const given = left ?? m.staysGiven?.get(session);
		if (given === undefined) return undefined;
		const before = m.presences.of(session);
		if (before?.machine === undefined && sameWord(before?.stays, given)) {
			settled = { stays: before.stays };
			return settled.stays;
		}
		const machine = thisMachine(m.env);
		const came = staysSettled(given, {
			machine,
			room: onRoom(m.env),
			staying: stayingHere(m.presences.all(), session),
			now: new Date(),
		});
		settled = { stays: "stays" in came ? came.stays : undefined };
		const content =
			"stays" in came
				? staysTold(came.stays, machine)
				: `Its start's word that this session stays was not taken. ${came.untaken}`;
		try {
			// Steered, as a group set aside is: it starts no turn of its
			// own, and is read with the session's first words.
			m.pi.sendMessage(
				{ customType: STAYS_TOLD, content, display: true },
				{ deliverAs: "steer" },
			);
		} catch {
			// A runtime gone stale or not yet bound: its log still says it.
			note(STAYS_TOLD, { content });
		}
		return settled.stays;
	};
}
