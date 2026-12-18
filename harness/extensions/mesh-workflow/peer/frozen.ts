/**
 * A peer through a park its room's node freezes it at, in place of
 * the quit a park ends in elsewhere (park-workflow's freeze.ts).
 *
 * A frozen pi is the process a park's quit would have ended, stopped
 * where it stood, and its node may end it there: for a harness laid
 * since, or for the memory it holds. So before its node is asked, it
 * leaves in its log what a quit leaves for the start after it, by the
 * function the quit calls ({@link keepForNextStart}), and hangs up
 * every connection it holds to its node, which freezes no program
 * that holds one.
 *
 * Nothing else a quit does is done. The peer, its clocks, its steer
 * inboxes and what it heard stay as they are for the thaw: stopped,
 * they would be a start's to make again, and the start is what a
 * freeze saves.
 *
 * Thawed, it is the same process running again with its park over:
 * it marks what it left as taken, says it is awake, dials its node
 * again, where its watch takes up from the last message it heard, so
 * what was sent to it meanwhile reaches it, and looks once at its
 * steer inboxes for what its person sent to wake it.
 */

import { hosted } from "../../../lib/core/session/index.ts";
import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import { acrossFreeze } from "../../../lib/internal/session/freeze.ts";
import { type Lease, RUN_KINDS } from "../../../lib/mesh/lease.ts";
import { keepPresent, stopPresent } from "../../../lib/mesh/present.ts";
import { LEASES_KEPT } from "../../../lib/mesh/worker-leases.ts";
import {
	PRESENCE_KEPT,
	presenceToKeep,
} from "../../../lib/mesh/worker-presences.ts";
import type { MeshState } from "./mesh.ts";

/** The parts of a peer that what it leaves for its next start reads. */
type Leaving = Pick<
	MeshState,
	"pi" | "env" | "peer" | "own" | "workerLink" | "presences"
> & { nodeKeepsPresence(): boolean };

/** How a runtime ends, as what it leaves is worded by it. */
export interface RuntimeEnds {
	/** Whether a reload ends it, which carries on as the same peer. */
	readonly reload: boolean;
	/** Whether the session ends parked, asked only where it matters. */
	readonly parked: (session: string) => boolean;
	/** The leases it leaves, where not every one it holds. */
	readonly leases?: readonly Lease[];
}

/**
 * Leave in the session's log what its next start takes up, as its
 * runtime ends or is frozen.
 *
 * The node takes a session's lease file away as its connection
 * closes, so what it still holds is left in its log
 * (lib/mesh/worker-leases.ts). The node removes its presence file then
 * too, and nothing else on a room says the groups it had joined: its
 * log keeps what its file would have said of this end
 * (lib/mesh/worker-presences.ts). Its words held for their time are
 * told first, so what is kept holds them (lib/mesh/presence-pace.ts).
 */
export function keepForNextStart(m: Leaving, ends: RuntimeEnds): void {
	if (m.workerLink && m.own) {
		try {
			m.pi.appendEntry(LEASES_KEPT, { leases: ends.leases ?? m.own.leases });
		} catch {
			// A runtime with no log to write to starts again holding nothing.
		}
	}
	m.peer?.tellHeld();
	const said =
		m.peer && m.nodeKeepsPresence()
			? m.presences.of(m.peer.session)
			: undefined;
	const keep =
		said &&
		presenceToKeep(
			said,
			{
				reload: ends.reload,
				hosted: hosted() !== undefined,
				parked: ends.parked(said.session),
			},
			thisMachine(m.env),
		);
	if (!keep) return;
	try {
		m.pi.appendEntry(PRESENCE_KEPT, keep);
	} catch {
		// A runtime with no log to write to starts again in no group.
	}
}

/** What a frozen peer holds apart from its link, stood in for by a test. */
export interface FrozenPorts {
	/** Hang up the connection that says this process is present. */
	readonly absent: () => void;
	/** Say this process present again, on a connection of its own. */
	readonly present: () => void;
}

/** The parts of a peer a freeze and a thaw reach. */
type Frozen = Leaving & Pick<MeshState, "screen" | "steering">;

/**
 * Before its node is asked to freeze it: what a parked quit leaves,
 * then no connection to its node. Its run's leases and its heavy work
 * are left out as a quit lets them go, though it holds them still: a
 * start that follows a frozen pi's end is in no run.
 */
export async function beforeFreeze(m: Frozen, ports: FrozenPorts) {
	keepForNextStart(m, {
		reload: false,
		parked: () => true,
		leases: m.own?.leases.filter(
			(lease) => !RUN_KINDS.has(lease.kind) && lease.kind !== "heavy",
		),
	});
	// The parked presence it said reaches the node before the hang-up.
	m.presences.settle();
	ports.absent();
	await m.workerLink?.rest();
}

/**
 * Running again where it stood: what it left is marked taken, as a
 * start marks it, so a runtime that dies keeping nothing never starts
 * again from it; then it is awake, present and linked to its node
 * again, and looks once at its steer inboxes.
 */
export function afterThaw(m: Frozen, ports: FrozenPorts): void {
	if (m.peer && m.nodeKeepsPresence()) {
		try {
			m.pi.appendEntry(PRESENCE_KEPT, { taken: new Date().toISOString() });
		} catch {
			// With no log to write to, none was kept there either.
		}
	}
	if (m.peer) {
		m.screen.parkUndone(m.peer);
		m.peer.unpark();
	}
	ports.present();
	m.workerLink?.wake();
	// What lay in an inbox as its node thawed it is handed over now,
	// not at the minute's look; a look that fails is that look's to say.
	void Promise.resolve(m.steering?.look()).catch(() => undefined);
}

/** What the peer's shutdown is given, to stop hearing of freezes. */
export interface Unfreezing {
	/** Stop hearing of freezes and thaws, as the peer's runtime ends. */
	readonly unfreeze: () => void;
}

/**
 * Have the peer of `m` live through each freeze of its session said on
 * pi's bus, where pi has one. Answers how to stop hearing, which the
 * peer's own shutdown does (runs.ts): its one handler says the order
 * its end goes in, and the hearing ends there with the rest.
 */
export function onFreeze(
	m: MeshState,
	at: () => string | undefined,
	ports: FrozenPorts = {
		absent: () => stopPresent(),
		present: () => keepPresent(at),
	},
): () => void {
	const mine = (session: string) => m.peer?.session === session;
	const pi = { events: m.pi.events, on: () => undefined };
	return acrossFreeze(pi, {
		end: (_ctx, freezing) =>
			mine(freezing.session) ? beforeFreeze(m, ports) : undefined,
		start: (_ctx, thawed) =>
			mine(thawed.session) ? afterThaw(m, ports) : undefined,
	});
}
