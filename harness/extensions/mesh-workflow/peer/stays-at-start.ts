/**
 * The word a session's start gave of why it stays on its machine, as
 * the session takes it: read from its environment, its seed or its
 * own log, held to the bound on how many stay so, and told to the
 * session (lib/mesh/presence-stays.ts says what the word is and why).
 *
 * The word comes three ways. A starter that begins the pi itself
 * leaves it in that pi's environment, read as the peer is made. A
 * node says it in the seed, which the quest workflow reads at the
 * session's first start and says on pi's own events, before the peer
 * is made or after it: whichever handler pi runs first, the word is
 * held by session until it is settled, as what a session runs is
 * (bus.ts). And a session that took a word keeps it in its own log
 * (lib/mesh/stays-kept.ts), which every later start reads, since a
 * start gives the word once and a presence is gone more often than
 * its session is.
 *
 * It is settled once a run. A reload, which the same process makes,
 * says on what its presence said, untold and uncounted. Any other
 * start counts the sessions that stay on the machine first, in every
 * realm, asking the machine which of them are there as everything
 * that counts sessions does (lib/mesh/liveness.ts): the machine
 * answers in its own time, so the word is said from the publish
 * after its answer. Then it is taken, and said in the presence and
 * kept in the log from then on, or not taken, on a worker machine or
 * where the machine has its most. A word the log kept is taken up
 * again untold. Otherwise the session is told in its own
 * conversation, so its model knows what became of the word and tells
 * whoever gave it where it wasn't taken; one not taken that can't be
 * told is left unsettled, for the next publish to count and tell.
 *
 * What it came to is held for the runtime by session, so a start
 * made again in the same run neither judges nor tells a word twice.
 */

import { join } from "node:path";
import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import type { Owner } from "../../../lib/core/process/process.ts";
import { hosted, sessionEnv } from "../../../lib/core/session/index.ts";
import { onRoom } from "../../../lib/internal/away/room.ts";
import { everyRealmsDir } from "../../../lib/internal/paths.ts";
import { sessionAddress } from "../../../lib/mesh/address.ts";
import { census } from "../../../lib/mesh/liveness.ts";
import { createPresences, type Presence } from "../../../lib/mesh/presence.ts";
import { sameRun } from "../../../lib/mesh/presence-run.ts";
import {
	onStaysGiven,
	type Staying,
	type Stays,
	type StaysGiven,
	staysSettled,
	staysTold,
	takeStays,
} from "../../../lib/mesh/presence-stays.ts";
import {
	STAYS_KEPT,
	staysKeeper,
	staysKeptIn,
} from "../../../lib/mesh/stays-kept.ts";
import type { MeshState } from "./mesh.ts";

/** What a session's log notes of a start's word that was out of shape. */
export const STAYS_MISSHAPEN = "mesh-stays-misshapen";

/** What a session is told of the word its start gave that it stays. */
export const STAYS_TOLD = "mesh-stays";

/**
 * Hear each start's word read from a seed, held by session until it
 * is settled; a peer already made reads it with its next refresh.
 */
export function hearStaysGiven(m: MeshState): void {
	if (!m.pi.events) return;
	onStaysGiven(m.pi.events, (said) => {
		m.staysGiven ??= new Map();
		m.staysGiven.set(said.session, said.given);
		rereadBy(m, said.session);
	});
}

/** Have `session`'s peer, where it stands, read its word again. */
function rereadBy(m: MeshState, session: string): void {
	if (session !== m.peer?.session) return;
	try {
		m.peer.refresh();
	} catch {
		// Unsaid for now: its next publish reads what is held.
	}
}

/**
 * The sessions among `all`, `session` aside, whose presence says they
 * stay on this machine by a start's word: those with no other machine
 * named and no end said. Whether each is still there is the machine's
 * to say, which {@link stayingNow} asks first.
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

/**
 * The sessions that stay on this machine by a start's word now,
 * `session` aside, in every realm it holds, since a machine is
 * emptied whole: those the machine says are there, a parked one and
 * one that can't be told among them, and none whose process is gone.
 */
export async function stayingNow(
	m: Pick<MeshState, "presences" | "paths">,
	session: string,
): Promise<Staying[]> {
	const others = everyRealmsDir("state", "mesh-workflow")
		.filter((dir) => dir !== m.paths.mesh)
		.flatMap((dir) => createPresences(join(dir, "presence")).all());
	// A session a node says is elsewhere is no session of this machine,
	// and asking of one would ask the node.
	const here = [...m.presences.all(), ...others].filter(
		(one) => one.machine === undefined,
	);
	return stayingHere((await census(here)).present, session);
}

/** Whether `said` is the word `given` gives, by the same cell. */
function sameWord(
	said: StaysGiven | undefined,
	given: StaysGiven,
): said is StaysGiven {
	return said?.why === given.why && said.by === given.by;
}

/** What a start knows of its session, as far as its word goes. */
export interface StaysStarting {
	/** The session's key. */
	readonly session: string;
	/** The session its log rolled over from, where it did. */
	readonly previous?: string;
	/** This machine's name. */
	readonly machine: string;
	/** The entries of the log pi holds for it. */
	readonly branch: readonly unknown[];
	/** Who the machine says runs it, where it says. */
	readonly owner: Pick<Owner, "pid" | "startedAt"> | undefined;
}

/** Why a session stays, as its start hands it to its peer. */
export interface StaysAtStart {
	/** Why it stays, read at each publish. */
	readonly stays: () => Stays | undefined;
	/** Keep what stands in `moved`, the branch its leaf moved to. */
	readonly keepOver: (moved: readonly unknown[]) => void;
}

/** What a session is told where a word it had kept is not taken again. */
const NO_MORE =
	"This session stayed here by its start's word, and comes back to find no place left for it.";

/** What a session is told where its start's word is not taken. */
const NOT_TAKEN = "Its start's word that this session stays was not taken.";

/**
 * Why the session `at` names stays, for its peer to read at each
 * publish: the word its start left in its environment, taken out of
 * what its own children get, the one read from its seed, or the one
 * its log kept, settled the first time any is there. Nothing while
 * no word has come or the machine is still being asked who stays,
 * and nothing for the rest of the run once one wasn't taken.
 */
export function staysAtStart(
	m: MeshState,
	started: ExtensionContext,
	at: StaysStarting,
): StaysAtStart {
	const { session, machine } = at;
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
	// Held with a seed's, so a start made again before it is settled
	// finds it though its environment no longer holds it.
	if (left) {
		m.staysGiven ??= new Map();
		m.staysGiven.set(session, left);
	}
	const before =
		m.presences.of(session) ??
		(at.previous === undefined ? undefined : m.presences.of(at.previous));
	// The same process, saying of a session that has not ended: a reload.
	const carriesOn = before?.ended === undefined && sameRun(before, at.owner);
	// What an earlier run of this runtime came to settles nothing now.
	if (!carriesOn) m.staysSettled?.delete(session);
	const kept = staysKeptIn(at.branch, session, machine);
	const keeperOver = (entries: readonly unknown[]) =>
		staysKeeper(entries, session, machine, (word) => note(STAYS_KEPT, word));
	let keep = keeperOver(at.branch);
	const settle = (stays: Stays | undefined) => {
		m.staysSettled ??= new Map();
		m.staysSettled.set(session, stays ?? null);
		m.staysGiven?.delete(session);
		keep(stays);
		return stays;
	};
	/** Tell the session `content`, saying whether it could be told. */
	const tell = (content: string): boolean => {
		try {
			// Steered, as a group set aside is: it starts no turn of its
			// own, and is read with the session's first words.
			m.pi.sendMessage(
				{ customType: STAYS_TOLD, content, display: true },
				{ deliverAs: "steer" },
			);
			return true;
		} catch {
			// A runtime gone stale or not yet bound.
			return false;
		}
	};
	/** Settle `given` as not taken for `why`, once the session is told. */
	const untaken = (given: StaysGiven, why: string) => {
		const opening = sameWord(kept, given) ? NO_MORE : NOT_TAKEN;
		if (tell(`${opening} ${why}`)) settle(undefined);
	};
	let counting = false;
	/** Settle `given` once the machine has said who stays here now. */
	const count = (given: StaysGiven) => {
		if (counting) return;
		counting = true;
		const counted = (staying: readonly Staying[]) => {
			counting = false;
			// The runtime may hold another session by now, whose log and
			// conversation are no place to keep or say this one's word.
			if (m.peer?.session !== session) return;
			if (m.staysSettled?.has(session)) return;
			const came = staysSettled(given, {
				machine,
				room: false,
				staying,
				now: new Date(),
			});
			if ("untaken" in came) {
				untaken(given, came.untaken);
			} else if (sameWord(kept, given)) {
				// Taken up again as it was first taken, which it was told then.
				settle(kept);
			} else {
				settle(came.stays);
				const content = staysTold(came.stays, machine);
				// Its log still says it where it can't be told.
				if (!tell(content)) note(STAYS_TOLD, { content });
			}
			// Said with its next publish where nothing was settled: a
			// word that couldn't be told is counted again then, not now.
			if (m.staysSettled?.has(session)) rereadBy(m, session);
		};
		stayingNow(m, session).then(counted, () => {
			// Unasked for now: the next publish asks again.
			counting = false;
		});
	};
	return {
		stays: () => {
			const settled = m.staysSettled?.get(session);
			if (settled !== undefined) return settled ?? undefined;
			const given = m.staysGiven?.get(session) ?? kept ?? before?.stays;
			if (given === undefined) return undefined;
			if (carriesOn && sameWord(before?.stays, given)) {
				return settle(before?.stays);
			}
			// Only a word a start gave or the log kept is settled anew.
			if (given === before?.stays) return undefined;
			if (onRoom(m.env)) {
				const came = staysSettled(given, {
					machine,
					room: true,
					staying: [],
					now: new Date(),
				});
				if ("untaken" in came) untaken(given, came.untaken);
				return undefined;
			}
			count(given);
			return undefined;
		},
		keepOver: (moved) => {
			keep = keeperOver(moved);
			const settled = m.staysSettled?.get(session);
			if (settled) keep(settled);
		},
	};
}
