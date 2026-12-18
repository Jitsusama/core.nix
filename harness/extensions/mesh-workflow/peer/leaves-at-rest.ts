/**
 * What a session leaving this machine at rest lays as it packs
 * itself, so it lands parked (lib/internal/carry/rest-said.ts): read
 * and written from its mesh state, which alone holds its presence,
 * its inboxes, its senses and its log.
 *
 * Its order says whether it saw the session at rest
 * (ordered-carry.ts); what waits on the session is read here, twice:
 * before anything is laid, and as its done file's words are gathered
 * ({@link whatWaits}). Resting at the first read, it lays, in this
 * order and before its log is staged:
 *
 * - the presence a parking session leaves in its log
 *   (lib/mesh/worker-presences.ts), naming this machine, since a
 *   parked landing reads only the newest such entry of the machine
 *   left and starts a pi where there is none. The entry also says
 *   which machine it left for, so a reader can tell it from a
 *   shutdown's. A pi started on that log elsewhere takes nothing
 *   from it, since it counts only on the machine that kept it;
 * - its warming's carry, taken from its pi
 *   (lib/internal/cache/taken-carry.ts) and laid beside the done
 *   file. A session whose pi holds none says it rests all the same.
 *   One whose carry was taken and couldn't be laid says nothing: it
 *   would wake to a cache no warm kept, hours on.
 *
 * The entry goes into the living log, not the staged copy:
 * carry-away.ts stages the log, rolled or gzipped as the landing
 * takes it, with no step after it that a carry's caller is given.
 * So what was laid is taken back wherever the carry doesn't land the
 * session parked: the carry failed before its done file, the done
 * file says nothing because a word came while it packed, or its node
 * says the carry failed before anything started
 * (carrying.ts's `neverLeft`). Taking back gives the warming back to
 * the pi, takes the carry out of the handover and marks the kept
 * presence taken, as a start does. Once a done file says it rests,
 * nothing is taken back on the carry's own failing, since a start may
 * have been asked: only its node's word that none was.
 *
 * Known wrong: a pi that dies between the entry and its taking back
 * leaves an untaken presence in the log of a session still here. Its
 * next start here reads it as what it last said, which it was.
 */

import { readdirSync, readFileSync } from "node:fs";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import {
	type TakenWarming,
	takeWarming,
} from "../../../lib/internal/cache/taken-carry.ts";
import {
	doneFileOf,
	handoverOf,
} from "../../../lib/internal/carry/handover.ts";
import { parkTakenBack } from "../../../lib/internal/carry/parked-along.ts";
import {
	type RestFrom,
	type RestLaid,
	warmLaid,
} from "../../../lib/internal/carry/rest-said.ts";
import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import { questWorkspacesRoot } from "../../../lib/internal/quest/workspace/workspace-root.ts";
import { isRecord } from "../../../lib/internal/record.ts";
import { againCommand } from "../../../lib/internal/reload/laid.ts";
import { restartCommand } from "../../../lib/internal/session/park.ts";
import type { Presence } from "../../../lib/mesh/presence.ts";
import { inboxOf, readyOf } from "../../../lib/mesh/steer.ts";
import {
	PRESENCE_KEPT,
	presenceToKeep,
} from "../../../lib/mesh/worker-presences.ts";
import type { MeshState } from "./mesh.ts";

/** What may wait on a session, as its mesh state reads it now. */
export interface WaitsNow {
	/** A message is queued for its next turn. */
	readonly queued: boolean;
	/** A word heard is on its way to being handed over. */
	readonly hearing: boolean;
	/** A pause holds a turn a word asked of it. */
	readonly held: boolean;
	/** A steer lies unread in one of its inboxes. */
	readonly steers: boolean;
	/** The senses it holds. */
	readonly senses: number;
	/** Its background jobs out. */
	readonly out: number;
}

/**
 * Why a session that reads `now` so isn't at rest, or nothing: a word
 * waits on it, something of its own is out, or it holds a sense.
 * Nothing shows a sense's firing reaching a session parked where it
 * lands, so one that holds any lands awake and lays it again.
 */
export function whatWaits(now: WaitsNow): string | undefined {
	if (now.queued) return "a message is queued for its next turn";
	if (now.hearing) return "a word it heard isn't handed over yet";
	if (now.held) return "a pause holds a turn a word asked of it";
	if (now.steers) return "a steer waits in its inbox";
	if (now.out > 0) return "a background command of its own is out";
	if (now.senses > 0) return "it holds a sense that would wake it by no word";
	return undefined;
}

/**
 * Whether a steer lies unread in the inbox of any of `addresses`
 * under `root`; none where no root is known or no inbox was made.
 */
export function steersWait(
	root: string | undefined,
	addresses: readonly string[],
): boolean {
	if (root === undefined) return false;
	return addresses.some((address) => {
		try {
			return readyOf(readdirSync(inboxOf(root, address))).length > 0;
		} catch {
			// No inbox: nothing was ever written to it.
			return false;
		}
	});
}

/** A session leaving at rest, as what it reads and writes is given. */
export interface RestOf {
	readonly session: string;
	/** The machine its carry goes to. */
	readonly to: string;
	/** This machine, as the landing is told it was left. */
	readonly here: string;
	/** Whether its order saw it at rest from its taking to its carry. */
	readonly rested: boolean;
	/** Why it isn't at rest now, read at each look ({@link whatWaits}). */
	readonly waits: () => string | undefined;
	/** The presence it last said. */
	readonly said: () => Presence | undefined;
	/** Appends an entry to its log. */
	readonly append: (type: string, data: unknown) => void;
	/** Takes its warming from its pi. */
	readonly warm: () => TakenWarming | undefined;
	/** The model flags its pi was started with. */
	readonly flags: readonly string[];
	/** The handover of a hypha on this machine; its own by default. */
	readonly into?: (quest: string) => string;
	readonly now?: () => number;
}

/** How a session's leaving at rest is given to its carry and told of its end. */
export interface LeavingAtRest {
	/** What its carry is given: how it lays its rest, and who is told it never left. */
	readonly places: RestFrom & { readonly neverLeft: () => void };
	/**
	 * The done file `carry` answers, or its failure, with what was laid
	 * taken back where no done file says the session rests.
	 */
	through(carry: Promise<string>): Promise<string>;
}

/** How a parking session's end reads, as its presence is kept. */
const PARKING = { reload: false, hosted: false, parked: true };

/** Whether the done file at `done` says its session rests since `parkedAt`. */
function saysRest(done: string, parkedAt: string): boolean {
	try {
		const said: unknown = JSON.parse(readFileSync(done, "utf8"));
		return (
			isRecord(said) &&
			said.landsParked === true &&
			isRecord(said.parked) &&
			said.parked.parkedAt === parkedAt
		);
	} catch {
		// No done file, or one cut short: nothing says it rests.
		return false;
	}
}

/** What a session laid for its rest, until its carry has ended. */
interface Laid {
	readonly into: string;
	readonly parkedAt: string;
	warming?: TakenWarming;
}

/**
 * The leaving at rest of the session `of` says, for one carry: what
 * the carry is given, with `neverLeft` told after what was laid is
 * taken back. With no session to say it of, the carry is given
 * `neverLeft` alone and nothing is laid.
 */
export function leavingAtRest(
	of: RestOf | undefined,
	neverLeft: () => void,
): LeavingAtRest {
	if (of === undefined) {
		return { places: { neverLeft }, through: (carry) => carry };
	}
	const now = of.now ?? Date.now;
	const into = of.into ?? handoverHere;
	let laid: Laid | undefined;
	const waits = (): string | undefined => {
		try {
			return of.waits();
		} catch {
			// A context gone stale reads nothing: it isn't known to rest.
			return "what waits on it can't be read";
		}
	};
	const takeBack = (): void => {
		const was = laid;
		if (was === undefined) return;
		laid = undefined;
		for (const undo of [
			() => was.warming?.giveBack(),
			() => parkTakenBack(was.into, of.session),
			() => of.append(PRESENCE_KEPT, { taken: new Date(now()).toISOString() }),
		]) {
			try {
				undo();
			} catch {
				// Each stands alone: one that fails stops none of the others,
				// and the carry's own outcome is what goes on from here.
			}
		}
	};
	const rests = async (quest: string): Promise<RestLaid | undefined> => {
		if (!of.rested || waits() !== undefined) return undefined;
		const said = of.said();
		if (said?.session !== of.session || said.addresses.length === 0) {
			return undefined;
		}
		const kept = presenceToKeep(said, PARKING, of.here, now());
		if (kept === undefined) return undefined;
		try {
			of.append(PRESENCE_KEPT, { ...kept, leftFor: of.to });
		} catch {
			// A session with no log to write to has none a landing could read.
			return undefined;
		}
		const mine: Laid = { into: into(quest), parkedAt: kept.at };
		laid = mine;
		let warm = {};
		try {
			mine.warming = of.warm();
			if (mine.warming !== undefined) {
				warm = await warmLaid(mine.into, mine.warming.carry);
			}
		} catch {
			takeBack();
			return undefined;
		}
		return {
			said: {
				landsParked: true,
				parked: {
					addresses: said.addresses,
					parkedAt: kept.at,
					flags: of.flags,
					...warm,
				},
			},
			still: () => waits() === undefined,
		};
	};
	/** Takes back what was laid unless the session's done file says it rests. */
	const settle = (): void => {
		if (laid === undefined) return;
		const done = doneFileOf(laid.into, of.session);
		if (!saysRest(done, laid.parkedAt)) takeBack();
	};
	return {
		places: {
			rests,
			neverLeft: () => {
				takeBack();
				neverLeft();
			},
		},
		async through(carry) {
			try {
				return await carry;
			} finally {
				settle();
			}
		},
	};
}

/** The handover of `quest` on this machine. */
function handoverHere(quest: string): string {
	return handoverOf(questWorkspacesRoot(), quest, thisMachine());
}

/** What of a session's mesh state its leaving at rest reads. */
type RestingState = Pick<
	MeshState,
	| "ctx"
	| "peer"
	| "presences"
	| "acts"
	| "hearing"
	| "turnHeld"
	| "steerRoot"
	| "env"
>;

/**
 * The session of `m` as its leaving at rest reads and writes it, for
 * a carry to `to` whose order saw it at rest or not (`rested`), with
 * `out` counting its background jobs now; nothing where it isn't on
 * the mesh.
 */
export function restOfPeer(
	m: RestingState,
	pi: Pick<ExtensionAPI, "appendEntry" | "events">,
	going: {
		readonly to: string;
		readonly rested: boolean;
		readonly out: () => number;
	},
): RestOf | undefined {
	const { peer } = m;
	if (peer === undefined) return undefined;
	const { session } = peer;
	const started = restartCommand(session, process.argv.slice(2), "pi");
	return {
		session,
		to: going.to,
		here: thisMachine(m.env),
		rested: going.rested,
		waits: () =>
			whatWaits({
				// A session with no context left can't say it holds none.
				queued: m.ctx === undefined || m.ctx.hasPendingMessages(),
				hearing: m.hearing?.() ?? m.acts?.pending() ?? false,
				held: m.turnHeld,
				steers: steersWait(m.steerRoot, peer.addresses),
				senses: peer.senses.length,
				out: going.out(),
			}),
		said: () => {
			// Its words held for their time are told first, so what is
			// kept holds them (lib/mesh/presence-pace.ts).
			peer.tellHeld();
			return m.presences.of(session);
		},
		append: (type, data) => pi.appendEntry(type, data),
		warm: () => takeWarming(pi.events, session),
		// As a restart gives them again, each said once (park.ts, laid.ts).
		flags: againCommand(session, started.slice(3)).slice(3),
	};
}
