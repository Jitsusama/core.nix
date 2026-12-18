/**
 * What a session leaving this machine at rest lays as it packs
 * itself, so it lands parked (lib/internal/carry/rest-said.ts): read
 * and written from its mesh state, which alone holds its presence,
 * its inboxes, its senses and its log.
 *
 * Its order says whether it sees the session at rest still
 * (ordered-carry.ts), and what waits on the session is read here
 * ({@link whatWaits}); both twice: before anything is laid, and as
 * its done file's words are gathered, since a run may start, and be
 * ended for the carry, while a tree packs. Resting at the first read
 * and with a log on disk to keep it in, it lays, in this order and
 * before anything of its carry is staged:
 *
 * - the presence a parking session leaves in its log
 *   (lib/mesh/worker-presences.ts), naming this machine, since a
 *   parked landing reads only the newest such entry of the machine
 *   left and starts a pi where there is none. The entry also says
 *   which machine it left for, so a reader can tell it from a
 *   shutdown's. A pi started on that log elsewhere takes nothing
 *   from it, since it counts only on the machine that kept it;
 * - its warming's carry, taken from its pi
 *   (lib/internal/cache/taken-carry.ts) and staged with the carry
 *   first of all, as a parked session's is, so it is placed beside
 *   the done file with it and never by itself. A session whose pi
 *   holds none says it rests all the same. One whose carry was taken
 *   and couldn't be staged says nothing: it would wake to a cache no
 *   warm kept, hours on.
 *
 * The entry goes into the living log, not the staged copy:
 * carry-away.ts stages the log, rolled or gzipped as the landing
 * takes it, with no step after it that a carry's caller is given.
 * So what was laid is taken back wherever the carry doesn't land the
 * session parked: the carry failed before its done file, the done
 * file says nothing because a word came while it packed, or its node
 * says the carry failed before anything started
 * (carrying.ts's `neverLeft`). Taking back gives the warming back to
 * the pi, takes its carry out of the handover where it was placed
 * and marks the kept presence taken, as a start does. Once a done
 * file says it rests, nothing is taken back on the carry's own
 * failing, since a start may have been asked: only its node's word
 * that none was. A pi that
 * shuts down while it packs writes its warming as it always did,
 * unless that done file stands (the taking is told how to ask).
 *
 * So the carry is run through the leaving ({@link LeavingAtRest}),
 * never beside it: what it is given to lay with comes only with the
 * taking back that follows it.
 *
 * Each carry its order saw at rest says once what came of it, on
 * screen and in a host's journal: that it lands parked, or why it
 * lands awake, and that what it laid was taken back.
 *
 * Known wrongs:
 *
 * - a pi that dies between the entry and its taking back leaves an
 *   untaken presence in the log of a session still here. Its next
 *   start here reads it as what it last said, which it was;
 * - a word that came while it packed leaves the entry untaken in the
 *   log that travels, since only the log left here is marked. A start
 *   where the node keeps presences marks it; landed where none does
 *   and carried back here within a day, its start here reads the
 *   presence of this leaving over what it said since.
 */

import { existsSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import {
	type TakenWarming,
	takeWarming,
} from "../../../lib/internal/cache/taken-carry.ts";
import {
	doneFileOf,
	handoverOf,
} from "../../../lib/internal/carry/handover.ts";
import { messageOf } from "../../../lib/internal/carry/message.ts";
import { warmAlong } from "../../../lib/internal/carry/parked-along.ts";
import {
	NOTHING_STAGED,
	type RestFrom,
	type RestLaid,
	restStaged,
} from "../../../lib/internal/carry/rest-said.ts";
import { isGone } from "../../../lib/internal/files/errno.ts";
import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import { questWorkspacesRoot } from "../../../lib/internal/quest/workspace/workspace-root.ts";
import { isRecord } from "../../../lib/internal/record.ts";
import { againCommand } from "../../../lib/internal/reload/laid.ts";
import { reloadSlot } from "../../../lib/internal/reload/slot.ts";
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
	/** A turn a word asked of it is held by a pause, or put off for a reload. */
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
	if (now.held) return "a turn a word asked of it is held or put off";
	if (now.steers) return "a steer waits in its inbox";
	if (now.out > 0) return "a background command of its own is out";
	if (now.senses > 0) return "it holds a sense that would wake it by no word";
	return undefined;
}

/**
 * Whether a steer lies unread in the inbox of any of `addresses`
 * under `root`; none where no root is known or no inbox was made.
 * Throws where an inbox is there and can't be listed, which may hold
 * one.
 */
export function steersWait(
	root: string | undefined,
	addresses: readonly string[],
): boolean {
	if (root === undefined) return false;
	return addresses.some((address) => {
		try {
			return readyOf(readdirSync(inboxOf(root, address))).length > 0;
		} catch (error) {
			// No inbox: nothing was ever written to it.
			if (isGone(error)) return false;
			throw error;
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
	/** Whether its order sees it at rest still, from its taking until now. */
	readonly rested: () => boolean;
	/** Whether its log is on disk, for an entry to reach what travels. */
	readonly logged: () => boolean;
	/** Why it isn't at rest now, read at each look ({@link whatWaits}). */
	readonly waits: () => string | undefined;
	/** The presence it last said. */
	readonly said: () => Presence | undefined;
	/** Appends an entry to its log. */
	readonly append: (type: string, data: unknown) => void;
	/**
	 * Takes its warming from its pi, which asks `went` as it shuts down
	 * whether the carry took it, and writes it as before where it didn't.
	 */
	readonly warm: (went: () => boolean) => TakenWarming | undefined;
	/** The model flags its pi was started with. */
	readonly flags: readonly string[];
	/** The handover of a hypha on this machine; its own by default. */
	readonly into?: (quest: string) => string;
	readonly now?: () => number;
	/** Says what came of its rest, where anyone reads it. */
	readonly tell?: (line: string) => void;
}

/** What a carry is given of its session's leaving at rest. */
export type RestPlaces = RestFrom & { readonly neverLeft: () => void };

/**
 * A session's leaving at rest, for one carry: the done file `carry`
 * answers, given how it lays its rest and who is told it never left,
 * or its failure, with what was laid taken back where no done file
 * says the session rests.
 */
export type LeavingAtRest = (
	carry: (places: RestPlaces) => Promise<string>,
) => Promise<string>;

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
 * The leaving at rest of the session `of` says, for one carry, with
 * `neverLeft` told after what was laid is taken back. With no
 * session to say it of, the carry is given `neverLeft` alone and
 * nothing is laid.
 */
export function leavingAtRest(
	of: RestOf | undefined,
	neverLeft: () => void,
): LeavingAtRest {
	if (of === undefined) return (carry) => carry({ neverLeft });
	const now = of.now ?? Date.now;
	const into = of.into ?? handoverHere;
	let laid: Laid | undefined;
	const tell = (line: string): void => {
		try {
			of.tell?.(line);
		} catch {
			// Said to nobody: what it says of happened all the same.
		}
	};
	const awake = (why: string): undefined => {
		tell(`It lands awake on ${of.to}, not parked: ${why}.`);
		return undefined;
	};
	const rested = (): boolean => {
		try {
			return of.rested();
		} catch {
			// An order that can't be asked doesn't say it rests.
			return false;
		}
	};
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
		const failed: string[] = [];
		for (const undo of [
			() => was.warming?.giveBack(),
			// Where it was placed: a done file that named it is the node's to
			// have found never left, and no landing may warm what warms here.
			() => rmSync(join(was.into, warmAlong(of.session)), { force: true }),
			() => of.append(PRESENCE_KEPT, { taken: new Date(now()).toISOString() }),
		]) {
			try {
				undo();
			} catch (error) {
				// Each stands alone: one that fails stops none of the others,
				// and the carry's own outcome is what goes on from here.
				failed.push(messageOf(error));
			}
		}
		tell(
			`What it laid to land parked on ${of.to} was taken back${failed.length > 0 ? `, but for: ${failed.join("; ")}` : ""}.`,
		);
	};
	/** Whether the done file of what was laid as `mine` says it rests. */
	const went = (mine: Laid): boolean =>
		saysRest(doneFileOf(mine.into, of.session), mine.parkedAt);
	const rests = (quest: string): RestLaid | undefined => {
		// An order that never saw it at rest is the usual carry: unsaid.
		if (!rested()) return undefined;
		const waiting = waits();
		if (waiting !== undefined) return awake(waiting);
		const said = of.said();
		if (said?.session !== of.session || said.addresses.length === 0) {
			return awake("it has said no presence to keep");
		}
		const kept = presenceToKeep(said, PARKING, of.here, now());
		if (kept === undefined) return awake("its presence isn't one to keep");
		try {
			// pi writes a log only once it holds a conversation, and an
			// entry kept in none reaches no landing.
			if (!of.logged()) return awake("it has no log on disk yet");
			of.append(PRESENCE_KEPT, { ...kept, leftFor: of.to });
		} catch (error) {
			// A session with no log to write to has none a landing could read.
			return awake(`its log couldn't be written: ${messageOf(error)}`);
		}
		const mine: Laid = { into: into(quest), parkedAt: kept.at };
		laid = mine;
		const unlaid = (error: unknown): undefined => {
			takeBack();
			return awake(`its warming couldn't be laid: ${messageOf(error)}`);
		};
		try {
			mine.warming = of.warm(() => went(mine));
		} catch (error) {
			return unlaid(error);
		}
		const resting = {
			parked: {
				addresses: said.addresses,
				parkedAt: kept.at,
				flags: of.flags,
			},
			warming: mine.warming?.carry,
			still: () => {
				const since = rested()
					? waits()
					: "a run was started, or ended for the carry";
				if (since === undefined) tell(`It lands parked on ${of.to}.`);
				else awake(`since it laid its rest, ${since}`);
				return since === undefined;
			},
		};
		return (folder) => {
			try {
				return restStaged(resting, folder);
			} catch (error) {
				// It goes on as the usual carry, and lands awake.
				unlaid(error);
				return NOTHING_STAGED;
			}
		};
	};
	const places: RestPlaces = {
		rests,
		neverLeft: () => {
			takeBack();
			neverLeft();
		},
	};
	return async (carry) => {
		try {
			return await carry(places);
		} finally {
			// Taken back unless the session's done file says it rests.
			if (laid !== undefined && !went(laid)) takeBack();
		}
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
 * a carry to `to` whose order sees it at rest still or not
 * (`rested`), with `out` counting its background jobs now and `tell`
 * saying what came of it; nothing where it isn't on the mesh.
 */
export function restOfPeer(
	m: RestingState,
	pi: Pick<ExtensionAPI, "appendEntry" | "events">,
	going: {
		readonly to: string;
		readonly rested: () => boolean;
		readonly out: () => number;
		readonly tell?: (line: string) => void;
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
		logged: () => {
			const file = m.ctx?.sessionManager.getSessionFile();
			return file !== undefined && existsSync(file);
		},
		...(going.tell === undefined ? {} : { tell: going.tell }),
		waits: () =>
			whatWaits({
				// A session with no context left can't say it holds none,
				// nor one whose hearing was never wired that it hears none.
				queued: m.ctx === undefined || m.ctx.hasPendingMessages(),
				hearing: m.hearing === undefined || m.hearing(),
				held: m.turnHeld || reloadSlot().turnOwed === true,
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
		warm: (went) => takeWarming(pi.events, session, went),
		// As a restart gives them again, each said once (park.ts, laid.ts).
		flags: againCommand(session, started.slice(3)).slice(3),
	};
}
