/**
 * The presence a session starts with: its peer made anew, named by
 * its window and its host, and holding what its log kept of the one
 * the node removed.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import {
	hosted,
	sessionCwd,
	sessionEnv,
	type sessionOwner,
} from "../../../lib/core/session/index.ts";
import { arrivedFrom } from "../../../lib/internal/carry/arrival-from.ts";
import { CARRY_FAILED_STEPS } from "../../../lib/internal/carry/carry-failed.ts";
import { leavesHere } from "../../../lib/internal/carry/credential-files.ts";
import { fenceKindOf } from "../../../lib/internal/carry/fence.ts";
import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import { questWorkspacesRoot } from "../../../lib/internal/quest/workspace/workspace-root.ts";
import { saidGroups } from "../../../lib/mesh/group.ts";
import {
	type CarriedHeard,
	HEARD_KEPT,
	heardCarriedIn,
	heardKeeper,
	heardSaid,
	type TakenUp,
	takesNoneUp,
} from "../../../lib/mesh/heard-kept.ts";
import { landingKeeper } from "../../../lib/mesh/landing-history.ts";
import { ledAreasAt } from "../../../lib/mesh/led-areas.ts";
import {
	ownChangesBeside,
	proposingQuest,
} from "../../../lib/mesh/looks/own-changes.ts";
import { localPeer, type Peer } from "../../../lib/mesh/peer.ts";
import {
	MOST_GROUPS,
	type Presences,
	windowTitle,
} from "../../../lib/mesh/presence.ts";
import { takeRealmChosen } from "../../../lib/mesh/presence-realm.ts";
import type { Sense } from "../../../lib/mesh/sense.ts";
import {
	carriedSaid,
	SENSES_KEPT,
	sensesCarriedIn,
	sensesKeeper,
	takesSensesUp,
} from "../../../lib/mesh/senses-kept.ts";
import type { Stop } from "../../../lib/mesh/stop.ts";
import { ownerLinesAt, ownersFile } from "../../../lib/mesh/subjects.ts";
import {
	heldBefore,
	keptWaits,
	PRESENCE_KEPT,
	presenceKeptIn,
} from "../../../lib/mesh/worker-presences.ts";
import { identifyCurrentTerminal } from "../../../lib/terminal/resolve.ts";
import type { TerminalSessionHandle } from "../../../lib/terminal/types.ts";
import type { Entry } from "../glances.ts";
import { hostedPresence } from "../in-place.ts";
import type { MeshState } from "./mesh.ts";
import { staysAtStart } from "./stays-at-start.ts";

/** What a session is told of the senses its log kept, and whether it took them up. */
export const SENSES_CARRIED = "mesh-senses-carried";

/** What a session is told of the groups and stops its log kept, and which it took up. */
export const HEARD_CARRIED = "mesh-heard-carried";

/** What a session's log notes of a starter's word that was out of shape. */
export const REALM_CHOSEN_MISSHAPEN = "mesh-realm-chosen-misshapen";

/**
 * The word the starter of this run left that it chose the session's
 * realm, taken out of the environment the session's own children get:
 * a host's conversation environment, and the one this extension reads.
 * One out of shape is noted in its log, once, and reads as none.
 */
function realmChosenAtStart(
	m: MeshState,
	started: ExtensionContext,
): { realmChosenBy?: string } {
	const held = hosted() ? sessionEnv(started) : undefined;
	const word = takeRealmChosen(
		{
			get: (name) => (held ? held.get(name) : m.env[name]),
			delete: (name) => {
				held?.delete(name);
				delete m.env[name];
			},
		},
		(said) => {
			try {
				m.pi.appendEntry(REALM_CHOSEN_MISSHAPEN, { said });
			} catch {
				// With no log to write to, only the note is lost.
			}
		},
	);
	return word === undefined ? {} : { realmChosenBy: word };
}

/** What a session is told when its work sets joined groups aside. */
export const SET_ASIDE = "mesh-set-aside";

/**
 * What a session is told of the joined `groups` a refresh set aside: it
 * hears none of them now, and why, and that they come back by themselves.
 */
export function setAsideSaid(groups: readonly string[]): string {
	return `This peer set aside ${saidGroups(groups)}, which it joined: its work's groups now leave no room among the ${MOST_GROUPS} a peer may be in, so it hears nothing there until there is room again, when the set-aside groups that sort first come back by themselves. mesh_groups says what it is in; mesh_leave lets go of a group it no longer works on.`;
}

/**
 * The terminal window this session runs in, for its presence, or nothing
 * when no driver names one. A driver that fails to say costs only the
 * field: the desktop then finds this peer by its title, as before.
 */
function terminalOf(): { terminal?: TerminalSessionHandle } {
	try {
		const terminal = identifyCurrentTerminal();
		return terminal ? { terminal } : {};
	} catch {
		return {};
	}
}

/** What a start has read of its session before its peer is made. */
export interface Starting {
	/** The entries of the log pi holds for it. */
	readonly branch: readonly Entry[];
	/** The session's key. */
	readonly session: string;
	/** Who the machine says runs it, where it says. */
	readonly owner: Awaited<ReturnType<typeof sessionOwner>> | undefined;
	/** The session its log rolled over from, where it did. */
	readonly previous: string | undefined;
}

/** Make this session's peer anew, and say which it is. */
export function presenceAtStart(
	m: MeshState,
	started: ExtensionContext,
	at: Starting,
): Peer {
	const { branch, session, owner, previous } = at;
	// pi starts a session again with no shutdown between, as when one
	// already bound is given a screen. The peer that stood tells what
	// it still held and says no more: its timer would otherwise write
	// its presence over this one's (lib/mesh/presence-pace.ts).
	m.peer?.dispose();
	const host = hosted();
	m.hostKey = host?.key;
	// When the host opened this conversation, or reloaded it: a hosted
	// owner started long before, so the desktop reads this in place of
	// its start (XY9H5C [0181324d], 4 December).
	const openedAt = Date.now();
	// Where the node keeps the folder it removed this session's file
	// as its last connection closed, so its log says where it was.
	const kept = m.nodeKeepsPresence()
		? presenceKeptIn(branch, session, thisMachine(m.env))
		: undefined;
	// Taken once: a runtime that dies keeping nothing must not start
	// again from what the shutdown before it kept.
	if (m.nodeKeepsPresence() && keptWaits(branch)) {
		try {
			m.pi.appendEntry(PRESENCE_KEPT, { taken: new Date().toISOString() });
		} catch {
			// With no log to write to, none was kept there either.
		}
	}
	const here = thisMachine(m.env);
	const held = heldBefore(m.presences, session, kept);
	const earlier =
		previous !== undefined && previous !== session ? previous : undefined;
	// Which session starts, and whether a presence of it stood here.
	const startedOn = {
		session,
		...(earlier === undefined ? {} : { previous: earlier }),
		stood:
			(held.of(session) ??
				(earlier === undefined ? undefined : held.of(earlier))) !== undefined,
	};
	// What it said it wants word of as its log last kept it, which
	// stood in a presence that stayed behind or is gone (senses-kept.ts).
	const carried = sensesCarriedIn(branch, here, startedOn);
	// Its log keeps what it senses, which a carry takes with it.
	const sensesOver = (entries: readonly unknown[]) =>
		sensesKeeper(entries, here, session, (senses) =>
			m.pi.appendEntry(SENSES_KEPT, senses),
		);
	let keeper = sensesOver(branch);
	// Kept unless what its log holds couldn't be told, as said below.
	let keepingSenses = true;
	const keepSenses = (senses: readonly Sense[]) => {
		if (keepingSenses) keeper(senses);
	};
	// The groups it joined and the stops it set as its log last kept
	// them, which stood in a presence that stayed behind or is gone,
	// and whether this machine says it came from where they were kept
	// (heard-kept.ts).
	const carriedHeard = heardCarriedIn(branch, here, {
		...startedOn,
		arrivedFrom: () =>
			arrivedFrom(session, m.env.PI_QUEST_WORKSPACES || questWorkspacesRoot()),
	});
	const heardOver = (entries: readonly unknown[]) =>
		heardKeeper(entries, here, session, (heard) =>
			m.pi.appendEntry(HEARD_KEPT, heard),
		);
	let keepHeard = heardOver(branch);
	// Kept only once what its log kept is taken up, so the log never
	// says of this machine what a presence here held before that.
	let keepingHeard = false;
	// Why it stays on this machine, where its start said (stays-at-start.ts).
	const staying = staysAtStart(m, started, {
		session,
		...(earlier === undefined ? {} : { previous: earlier }),
		machine: here,
		branch,
		owner,
	});
	const peer = localPeer({
		live: () => m.live,
		session,
		cwd: sessionCwd(started),
		records: m.paths,
		presences: sayingHeard(held, session, (joined, stops) => {
			if (keepingHeard) keepHeard(joined, stops);
		}),
		// Read at each publish, so the desktop matches this peer's
		// window by its exact title after a quest renames the session.
		title: () =>
			windowTitle(
				started.sessionManager.getSessionName(),
				started.sessionManager.getCwd(),
			),
		...(owner ? { owner } : {}),
		...(host
			? {
					hosted: hostedPresence(
						host.key,
						session,
						started.sessionManager.getSessionFile(),
						openedAt,
						m.env,
					),
				}
			: {}),
		...(previous ? { previous } : {}),
		...terminalOf(),
		// Kept a month past the presence, for the desktop's Landed, each
		// change credited to the quest that proposed it where this machine's
		// record of proposals says (looks/own-changes.ts).
		history: landingKeeper(m.paths.mesh, {
			proposerOf: (url) =>
				m.paths.looks
					? proposingQuest(ownChangesBeside(m.paths.looks), url)
					: undefined,
		}),
		// Which mycelium matches against the machine it carries to.
		fence: fenceKindOf(m.env),
		// Which starter chose its realm, where one did (presence-realm.ts).
		...realmChosenAtStart(m, started),
		stays: staying.stays,
		// Which steps a node may write in a word that a carry of this
		// session failed, since this harness believes no other.
		carryFailedSteps: CARRY_FAILED_STEPS,
		// What this harness's carry leaves where it lies, for whoever
		// moves the session: it is carried by this harness, whichever is
		// laid beside the mover, and reads no file for a credential on
		// a room.
		carryLeaves: leavesHere(m.env),
		// Its background commands hold heavy leases (leases/heavy-calls.ts),
		// so a node can tell an idle session from one an older harness runs.
		leases: { background: true },
		// The subjects it owns by the machine's config, read at each refresh so
		// a switch rewriting them is said with the next (subjects.ts).
		owners: () => ownerLinesAt(ownersFile(m.env)),
		// The areas its quest led in the machine's landings, kept beside them.
		ledAreas: (quest) => ledAreasAt(m.paths.mesh, quest),
		// Where it reads which to-dos of its own it still holds.
		...(m.waiting ? { waiting: m.waiting.folder } : {}),
		...(carried && takesSensesUp(carried)
			? { carriedSenses: carried.senses }
			: {}),
		onSenses: keepSenses,
		// A scope gained in the background, as a tree or a quest, can leave
		// no room for groups it joined, so it is told it no longer hears
		// them rather than finding out only from mesh_groups. Steered, it
		// waits for a run's tool calls to finish and starts no turn while
		// the session is idle, as it asks nothing of it now.
		onSetAside: (groups) =>
			m.pi.sendMessage(
				{
					customType: SET_ASIDE,
					content: setAsideSaid(groups),
					display: true,
				},
				{ deliverAs: "steer" },
			),
	});
	m.peer = peer;
	// A leaf moved in its tree leaves behind every entry written after
	// the one it moved to, and a start reads only the branch it is
	// handed. So each keeper is made again over that branch and handed
	// what the peer holds, which it writes unless the branch's newest
	// entry says the same already. What this start didn't keep, as
	// untold, a move doesn't keep either. It is written at the move and
	// not at the session's next word, since the harness writes entries
	// of its own at any time, as a glance or what a shutdown keeps, and
	// each makes the branch moved to the one the next start reads. So a
	// point come back to is written at each coming: what an earlier one
	// wrote hangs below that point, on no branch that ends at it.
	m.keepAfterMove = (moved) => {
		keeper = sensesOver(moved);
		keepHeard = heardOver(moved);
		staying.keepOver(moved);
		try {
			keepSenses(peer.senses);
		} catch {
			// With no log to write to, a carry finds none, as before.
		}
		if (!keepingHeard) return;
		try {
			keepHeard(peer.joined, peer.stops);
		} catch {
			// With no log to write to, a carry finds none, as before.
		}
	};
	const sensesSaid = carried ? carriedSaid(carried, peer.senses) : undefined;
	// Told before they are kept as said here, as its groups are below:
	// the senses of an entry naming no session stand nowhere but in
	// those words, so where it can't be told this runtime keeps none
	// and the next start tells them. What it took up stands in its
	// presence, told or not. A send throws at once only on a runtime
	// gone stale or not yet bound, as said of its groups below, so no
	// runtime lives on keeping none of what it says later.
	if (
		carried &&
		sensesSaid !== undefined &&
		!tellKept(m, SENSES_CARRIED, sensesSaid) &&
		!takesSensesUp(carried)
	) {
		keepingSenses = false;
	}
	// Kept as it starts, so the log says what stands here: what it took
	// up, as said here so no later start reads it again, or what its
	// presence here held before its log kept any.
	try {
		keepSenses(peer.senses);
	} catch {
		// With no log to write to, a carry finds none, as before.
	}
	const taken = carriedHeard ? heardTakenUp(peer, carriedHeard) : undefined;
	const said =
		carriedHeard && taken ? heardSaid(carriedHeard, taken) : undefined;
	// Told before it is kept as said here: the groups it took none of
	// and the stops it has to set again stand nowhere but in those
	// words, so a log that kept them untold would have no later start
	// say them. Where it can't be told, this runtime keeps none, so the
	// entry stays the newest: the next start tells one kept elsewhere,
	// or one naming no session, again. One read as gone it does not,
	// since this start's presence stands by then. A send throws at
	// once only on a runtime gone stale or not yet bound, whose log
	// can't be written to either, so no runtime lives on keeping none.
	if (said !== undefined && !tellKept(m, HEARD_CARRIED, said)) return peer;
	keepingHeard = true;
	try {
		keepHeard(peer.joined, peer.stops);
	} catch {
		// With no log to write to, a carry finds none, as before.
	}
	return peer;
}

/**
 * `presences`, with `heard` handed the groups joined and the stops set
 * in each presence published for `session`, once it is published. A
 * log that can't be written to never stops a publish.
 */
function sayingHeard(
	presences: Presences,
	session: string,
	heard: (joined: readonly string[], stops: readonly Stop[]) => void,
): Presences {
	return {
		...presences,
		publish(presence) {
			presences.publish(presence);
			if (presence.session !== session) return;
			try {
				heard(presence.joined ?? [], presence.stops ?? []);
			} catch {
				// With no log to write to, a carry finds none, as before.
			}
		},
	};
}

/**
 * Has `peer` join the groups its log kept (`carried`), and says what
 * that left of them and of what a presence here held. Nothing is
 * taken up where nothing here says it came from the machine that kept
 * them, or the entry kept here names no session, and what is said
 * then is which of them it isn't in and which of its stops don't
 * stand. A group a presence here held beyond them is left only where
 * the log holds an entry kept here; a presence older than any entry
 * keeps its groups, which no entry could say it left. No stop is set
 * or lifted: a stop is told to the peer it is set on, so the session
 * sets its own again.
 */
function heardTakenUp(peer: Peer, carried: CarriedHeard): TakenUp {
	const stands = peer.stops.map((stop) => stop.address);
	const unset = carried.stops
		.map((stop) => stop.address)
		.filter((address) => !stands.includes(address));
	if (takesNoneUp(carried)) {
		const refused = carried.joined.filter(
			(group) => !peer.groups.includes(group),
		);
		return { refused, left: [], stayed: [], unset, standing: [] };
	}
	const beyond = peer.joined.filter((group) => !carried.joined.includes(group));
	const left = carried.known ? beyond : [];
	for (const group of left) peer.leave(group);
	for (const group of carried.joined) peer.join(group);
	return {
		refused: carried.joined.filter((group) => !peer.groups.includes(group)),
		left,
		stayed: carried.known ? [] : beyond,
		unset,
		standing: stands.filter(
			(address) => !carried.stops.some((stop) => stop.address === address),
		),
	};
}

/**
 * Tell the session once what its start read of what its log kept, its
 * groups and stops ({@link HEARD_CARRIED}) or its senses
 * ({@link SENSES_CARRIED}), in the words `said`, and say whether it
 * was told. Steered, as it asks nothing of it now. It never stops the
 * start.
 */
function tellKept(
	m: MeshState,
	customType: typeof HEARD_CARRIED | typeof SENSES_CARRIED,
	said: string,
): boolean {
	try {
		m.pi.sendMessage(
			{ customType, content: said, display: true },
			{ deliverAs: "steer" },
		);
		return true;
	} catch {
		// A runtime that can't be sent to isn't told; what it holds stands.
		return false;
	}
}
