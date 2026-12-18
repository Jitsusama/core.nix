/**
 * What the mesh tools see of this peer: its transport, leases and groups,
 * and what follows a message it sends.
 */

import { existsSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import {
	standingStops,
	stopsPlace,
} from "../../../lib/internal/pineapple/stops.ts";
import {
	askWakeForMessage,
	isParked,
} from "../../../lib/internal/session/park.ts";
import { bearingsIn } from "../../../lib/mesh/bearing.ts";
import { askChemosense } from "../../../lib/mesh/chemosense.ts";
import { cross } from "../../../lib/mesh/crossing.ts";
import { crossAt } from "../../../lib/mesh/flow.ts";
import { goneAsLastSaid } from "../../../lib/mesh/gone-elsewhere.ts";
import { machineStandsAt } from "../../../lib/mesh/known-cell.ts";
import { isCurrent, ownerOf } from "../../../lib/mesh/lease.ts";
import { withMarkedPeers } from "../../../lib/mesh/marked-peers.ts";
import { answeredByName } from "../../../lib/mesh/named-answer.ts";
import {
	type OneWordPassed,
	onlyByTwoWords,
	pastOneWord,
} from "../../../lib/mesh/need-one-word.ts";
import { passingBy } from "../../../lib/mesh/need-passes-by.ts";
import { keepNeedOnce, needAt } from "../../../lib/mesh/need-route.ts";
import { nodeSocket, servedAt, tiesAmong } from "../../../lib/mesh/node.ts";
import { wakeParked } from "../../../lib/mesh/parked.ts";
import { questEnded } from "../../../lib/mesh/presence.ts";
import { NEED_PUT } from "../../../lib/mesh/strain.ts";
import { answeredBy } from "../../../lib/mesh/thread.ts";
import { workerSocket } from "../../../lib/mesh/worker-socket.ts";
import {
	liveProbes,
	PROBE_WITHIN_MS,
} from "../../../lib/orchestration/done-acts.ts";
import { slackOfThePerson } from "../../../lib/orchestration/done-acts-slack.ts";
import { confirmEnd } from "../end-hold.ts";
import { queueJobs } from "../leases.ts";
import { asksHeldTrue } from "../tools/asks-true.ts";
import { loggedIn } from "../tools/logged.ts";
import { needSentOn } from "../tools/need-sent-on.ts";
import { hasADoorToStartAt, startCellFor } from "../tools/need-start.ts";
import { overloadPassed, strainHearer } from "../tools/strain-need.ts";
import { type Local, registerTools } from "../tools.ts";
import { openAddressRoad } from "./address-road.ts";
import { ANSWER_TURN } from "./answer-turns.ts";
import type { Hearing } from "./hearing.ts";
import type { MeshState } from "./mesh.ts";
import { openNeedRoad } from "./need-road.ts";
import { nodeWordServed } from "./vouched.ts";
import type { Waits } from "./waits.ts";

/** How long a send waits before it reads the folder again for an address no presence names. */
const BLINK_WAIT_MS = 300;

/** Register the mesh tools over this peer. */
export function registerLocal(m: MeshState, f: Waits & Hearing) {
	/** Who waits on a hold, by the address each signs with. */
	const waitingOn = (id: string): string[] => {
		const now = Date.now();
		return m.board
			.all()
			.filter((holding) =>
				holding.leases.some(
					(lease) =>
						lease.kind === "wait" &&
						lease.subject === id &&
						isCurrent(lease, now),
				),
			)
			.flatMap((holding) => {
				const address = m.presences.of(ownerOf(holding))?.addresses[0];
				return address ? [address] : [];
			});
	};

	// What this session remembers of telling its asks, while it runs.
	const asksRun = {
		turns: new Map<string, Promise<unknown>>(),
		went: new Set<string>(),
	};

	const local = (): Local | undefined =>
		m.peer
			? {
					peer: m.peer,
					transport: m.transport,
					presences: m.presences,
					board: m.board,
					route: f.routing,
					queue: () => queueJobs(m.env),
					flows: () => m.flows,
					cross: (crossing) => crossAt(nodeSocket(m.env), crossing),
					ties: () =>
						tiesAmong(
							[workerSocket(m.env), nodeSocket(m.env)],
							m.peer?.addresses ?? [],
						),
					onARoom: workerSocket(m.env) !== undefined,
					need: async (asked, live, stopped, rest, alone) => {
						// Past the cells at rest, then, once a cell one word alone
						// found turned it away, past every cell on one word of it,
						// then past a cell one word many cells work on found,
						// which the answer names to its asker.
						let oneWord: OneWordPassed | undefined;
						let lone: readonly string[] | undefined;
						const found = await needAt(nodeSocket(m.env), asked, {
							live,
							stopped,
							over: (reach, ties) => {
								const rested = passingBy(asked, reach, ties, rest);
								const byTwo =
									alone === undefined
										? undefined
										: onlyByTwoWords(asked, rested);
								lone = byTwo?.alone;
								const past = pastOneWord(asked, byTwo?.reach ?? rested);
								oneWord = past.passed;
								return past.reach;
							},
							keep: m.paths.mesh,
							worker: workerSocket(m.env),
						});
						return (
							found && {
								...found,
								...(oneWord ? { oneWord } : {}),
								...(lone ? { lone } : {}),
							}
						);
					},
					needKept: (record) => keepNeedOnce(m.paths.mesh, record),
					// A worker's node knows which cell asks, and a node's own is told
					// it with the start, so either tells the cell it begins that a
					// cell's words started it (tools/need-start.ts).
					...(hasADoorToStartAt(m.env)
						? {
								startForNeed: (asked) =>
									startCellFor(asked, {
										dir: m.paths.mesh,
										cwd: m.ctx?.cwd,
										env: m.env,
										log: () => m.ctx?.sessionManager.getEntries() ?? [],
									}),
							}
						: {}),
					served: (ids) => servedAt(nodeSocket(m.env), ids),
					nodeWord: m.nodeWord,
					nodeWordServed: nodeWordServed(m),
					goneElsewhere: (address) => {
						const claims = m.paths.claims;
						return claims ? goneAsLastSaid(address, claims) : undefined;
					},
					machineStands: (machine, withinMs) =>
						machineStandsAt(
							workerSocket(m.env) ?? nodeSocket(m.env),
							machine,
							withinMs,
						),
					...(m.nodeKeepsPresence()
						? { blinkWait: () => delay(BLINK_WAIT_MS) }
						: {}),
					refused: (id) => m.owing.refused(id),
					asWrittenOff: m.asWrittenOff,
					logged: () => loggedIn(m.ctx?.sessionManager.getBranch?.() ?? []),
					unmatched: ({ id, re }) =>
						m.pi.appendEntry(ANSWER_TURN, {
							id,
							...(re ? { re } : {}),
							turn: false,
							why: re ? "not a question" : "unknown question",
						}),
					sent: (message, marked) => {
						m.seen.add(message.id);
						// A proposal pays nothing; a reply to one pays what it proposed for.
						for (const re of answeredBy(
							message,
							(id) => m.transport.read(id),
							() => m.peer?.addresses ?? [message.from],
						)) {
							m.owing.paid(re);
						}
						// A line put to an asker that names its question pays it too.
						for (const question of answeredByName(message, {
							find: f.named,
							read: (id) => m.transport.read(id),
							asker: (asked) => f.addressesOf(asked.from),
							sender: () => m.peer?.addresses ?? [message.from],
						})) {
							m.owing.paid(question.id);
						}
						m.awaiting.asked(message, m.peer?.addresses ?? []);
						m.leasing.sent(message);
						f.watchWaits();
						// A parked peer it gives a turn is started again to take it.
						wakeParked(
							message,
							withMarkedPeers(m.presences.all(), marked),
							(id) => m.transport.read(id),
							(session) => isParked(session),
							(session, id) => {
								askWakeForMessage(session, id);
							},
						);
						// A machine hold reaches the machine's other realms too.
						try {
							cross(message, m.crossings, (id) => m.transport.read(id));
						} catch {
							// Sent here already; another realm's mesh that can't be
							// written to misses this one hold, and its holds lapse.
						}
					},
					confirmEnd: (hold, text) =>
						confirmEnd(m.ctx, hold, text, waitingOn(hold.id)),
					doneProbes: liveProbes(
						(command, args) =>
							m.pi.exec(command, args, { timeout: PROBE_WITHIN_MS }),
						slackOfThePerson,
					),
					...(m.paths.looks ? { looks: m.paths.looks } : {}),
					...(m.paths.quests ? { quests: m.paths.quests } : {}),
					asks: join(m.paths.mesh, "asks"),
					bearings: bearingsIn(m.paths.mesh),
					recalls: m.paths.mesh,
					// A worker machine's node asks the machine it hangs from too.
					chemosense: (words, most, patience) =>
						askChemosense(
							workerSocket(m.env) ?? nodeSocket(m.env),
							words,
							most,
							patience,
						),
					asksRun,
					...(m.waiting ? { waiting: m.waiting } : {}),
				}
			: undefined;
	// The needs of this peer's already sent on, by their sending, so a
	// cell's word heard twice sends one on once.
	const sentOn = new Set<string>();
	// The person's stop holds every start at the call that would make
	// it, and a need sent on here goes by no call, so while a stop
	// stands, or the stops can't be read, none is sent on: the cell's
	// word is read as any other, and its need is the session's to send.
	const stops = stopsPlace(m.env);
	const stopStands = () => {
		const now = standingStops(stops.folder, stops.named);
		return (
			now.unread !== undefined ||
			now.unreadable.length > 0 ||
			now.stops.some((stop) => !stop.shadow)
		);
	};
	// This peer's own overload, counted as it hears and put as a need
	// by the same road, under the same stop.
	m.strained = strainHearer(local, {
		dir: m.paths.mesh,
		stopStands,
		log: {
			entries: () => m.ctx?.sessionManager.getEntries() ?? [],
			keep: (put) => m.pi.appendEntry(NEED_PUT, put),
		},
	});
	m.needOn = async (message) => {
		const at = local();
		if (!at || stopStands()) return undefined;
		try {
			return await needSentOn(at, message, sentOn, Date.now(), (need, now) =>
				overloadPassed(at, m.paths.mesh, need, now),
			);
		} catch {
			// A need that could not be sent on is left to its asker, which
			// reads the cell's word as it would have without this.
			return undefined;
		}
	};

	// A pass that comes while the last still tells is passed over.
	let passing = false;
	m.asksTrue = async (ended) => {
		const at = local();
		if (!at || passing) return;
		passing = true;
		// A quest whose README isn't there can't say whether it ended.
		const known = (quest: string) =>
			existsSync(join(m.paths.quests, quest, "README.md"))
				? ended(quest)
				: undefined;
		try {
			await asksHeldTrue(at, { ended: known });
		} catch {
			// The asks or the looks unreadable now: the next pass reads again.
		} finally {
			passing = false;
		}
	};
	registerTools(
		m.pi,
		local,
		() => m.quiet,
		() => m.paths.looks,
		// Heard in the run's one end handler, beside the rest it settles.
		(run) => m.atRunEnd.push(run),
		() => {
			const folder = m.paths.waiting;
			const quests = m.paths.quests;
			return folder
				? { folder, ended: (quest: string) => questEnded(quests, quest) }
				: undefined;
		},
		// Heard in the session's one end handler, as a run's end is in its.
		(end) => m.atLoadEnd.push(end),
	);
	openNeedRoad(m.pi, local);
	openAddressRoad(m.pi, local);
}
