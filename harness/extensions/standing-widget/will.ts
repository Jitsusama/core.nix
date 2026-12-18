/**
 * The will a session keeps as it parks (lib/mesh/own-wake.ts): the
 * time its quiet will have run the stretch its mission sets, so that
 * it is woken then and its own look (flow.ts) reads its flow and tells
 * it. Without one a parked session, which has no process to look, is
 * never told that nothing flows to it.
 *
 * The time is named as the park is said on the bus, from what the
 * look itself reads: the session's own log, its hypha's record and
 * what the mesh holds of it. A park is said with no time to wait in,
 * so the hypha a session is on is learnt as it starts and as each run
 * ends, and only read then. On a worker machine it is named as the
 * session is asked whether it may park as well, because its node is
 * asked to mark the hold before the park is said
 * (lib/mesh/own-hold.ts), and takes the time with that ask; a will
 * that would name no time by then is let go.
 *
 * Naming a time reads every hypha the machine holds, and a session
 * due to park that something holds is asked once a minute for as
 * long as it is held. So an ask names none where no park can follow
 * it or nothing takes the time before the park is said: one already
 * refused, and any off a worker machine. A refusal made by a listener
 * laid after this one is not seen, and names a time as before.
 *
 * No time is named where the look would say nothing: for a session
 * that something holds, one on no hypha, one whose mission stands by
 * design, one paused and one the mesh names no cell for. A woken
 * session is most often a turn on a whole context, so one that would
 * only be found held is left to rest. Remains it put to its web that
 * nobody answered name their own time, two hours after they were put,
 * whatever holds it, since nothing else starts the turn that puts
 * them to the network.
 *
 * The same watch has every session awake carry out the wills beside
 * it: each look wakes at most the one parked session whose time came
 * first, under the machine's pace and its day's most. A will names
 * the boot it is kept in, and one whose park a boot ended is kept
 * while restore still offers its session back, for that session's
 * first start after to be its wake, late (lib/mesh/own-wake.ts).
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { hosted } from "../../lib/core/session/index.ts";
import { currentBootToken } from "../../lib/internal/boot-token.ts";
import { restoreStillOffers } from "../../lib/internal/quest/sessions/boots-kept.ts";
import { sessionRegistryDir } from "../../lib/internal/quest/sessions/loaded.ts";
import { askOwnFlow } from "../../lib/internal/session/own-flow-ask.ts";
import {
	askWake,
	isParkAsk,
	isParking,
	PARK_ASK,
	PARKING,
	readParked,
} from "../../lib/internal/session/park.ts";
import { questAddress, sessionAddress } from "../../lib/mesh/address.ts";
import {
	flowFolder,
	flowInLog,
	heldBy,
	stretchNow,
} from "../../lib/mesh/own-flow.ts";
import { ownMission } from "../../lib/mesh/own-record.ts";
import {
	dropWill,
	keepWill,
	type ParkDoor,
	type Will,
	wakeDue,
} from "../../lib/mesh/own-wake.ts";
import { UNTAKEN_AFTER_MS } from "../../lib/mesh/remains.ts";
import { waitingKnown } from "../../lib/mesh/waiting.ts";
import { workerSocket } from "../../lib/mesh/worker-socket.ts";
import { type FlowPlaces, LOOK_EVERY_MS, remainsUntold } from "./flow.ts";
import type { ReadingPlaces } from "./reading.ts";

/** The part of pi's bus asking needs. */
interface Bus {
	emit(channel: string, data: unknown): void;
}

/** The hypha a session is on and the folder that holds its folder. */
export interface OnMission {
	readonly quest: string | undefined;
	readonly quests: string;
}

/**
 * The will `at.session` keeps, parking at `at.now` with the
 * `entries` of its branch and whether its strip says what it waits
 * on: nothing where no time is to be named.
 */
export function willAtPark(
	places: Pick<FlowPlaces, "flow" | "ownChanges" | "waiting">,
	bus: Bus,
	at: {
		readonly session: string;
		readonly entries: readonly unknown[];
		readonly waitingOn: boolean;
		readonly now: number;
		readonly mission: OnMission;
	},
): Will | undefined {
	const { quest, quests } = at.mission;
	const own = [
		sessionAddress(at.session),
		...(quest === undefined ? [] : [questAddress(quest)]),
	];
	const log = flowInLog(at.entries, own);
	if (log.lastAt === undefined) return undefined;
	const left = remainsUntold(places.flow, at.session, at.entries, at.now);
	if (left === undefined && at.waitingOn) return undefined;
	const { stretchMs, asker, movedOn } = ownMission(
		{ quests: quest === undefined ? "" : quests },
		quest,
	);
	const recorded = asker.by === "cell" ? asker.address : undefined;
	const mesh = askOwnFlow(bus, at.session, recorded);
	if (mesh === undefined || mesh.paused) return undefined;
	const named = (time: number): Will => ({
		session: at.session,
		cell: mesh.cell,
		since: log.lastAt ?? time,
		wakes_at: new Date(time).toISOString(),
	});
	if (left !== undefined) return named(Date.parse(left.at) + UNTAKEN_AFTER_MS);
	const rows =
		quest === undefined
			? 0
			: (waitingKnown(places.waiting, quest)?.length ?? 1);
	const { waits, questions, asked } = mesh;
	if (heldBy({ waits, rows, questions, asked, waitingOn: false }) > 0) {
		return undefined;
	}
	const due = stretchNow({
		stretchMs,
		told: log.told,
		signs: {
			...(movedOn ? { movedOn } : {}),
			...(mesh.askerEnded && recorded !== undefined
				? { askerEnded: recorded }
				: {}),
			twins: [],
		},
	});
	return due === undefined ? undefined : named(log.lastAt + due);
}

/** The door to this machine's parks, as its markers and holders are. */
function parkDoor(): ParkDoor {
	return {
		parked: (session) => readParked(session),
		wake: (session, why) => askWake(session, why),
		offered: (session) =>
			restoreStillOffers(session, { registry: sessionRegistryDir() }),
	};
}

/**
 * Have each session `pi` starts let go its will as it starts, keep
 * one as it parks, and look every `everyMs` for a session parked
 * beside it whose time has come. Only a session somebody can read, on
 * a screen or in a host, since only such a one is told once woken.
 * `byNode` says whether a node takes the time as the session is asked
 * whether it may park: on a worker machine, unless a test says.
 */
export function willWatch(
	pi: ExtensionAPI,
	reading: ReadingPlaces,
	waitingOn: () => boolean,
	everyMs: number = LOOK_EVERY_MS,
	flow: string = flowFolder(),
	door: ParkDoor = parkDoor(),
	byNode: () => boolean = () => workerSocket() !== undefined,
): void {
	let timer: ReturnType<typeof setInterval> | undefined;
	let on: { ctx: ExtensionContext; mission?: OnMission } | undefined;
	const stop = () => {
		clearInterval(timer);
		timer = undefined;
	};
	// Pi hands each event a context made afresh, so what is watched is
	// known by the start that began the watch, never by the context: a
	// hypha taken up after the start is learnt at the run's end.
	const learn = async (ctx: ExtensionContext) => {
		const watched = on;
		if (watched === undefined) return;
		const quest = await reading.questOf(ctx.sessionManager.getSessionId());
		const quests = quest === undefined ? "" : await reading.questsOf(quest);
		if (on === watched) watched.mission = { quest, quests };
	};
	const learnt = (ctx: ExtensionContext) => {
		learn(ctx).catch(() => {
			// A hypha that can't be read is learnt at the next run's end,
			// and names no time until then.
		});
	};
	pi.on("session_start", (_event, ctx) => {
		stop();
		on = undefined;
		if (!ctx.hasUI && !hosted()) return;
		// Awake, it names no time: whatever started it voids its will.
		// The flow's watch starts first (index.ts), and has read by now
		// whether this start is the will's own.
		dropWill(flow, ctx.sessionManager.getSessionId());
		on = { ctx };
		learnt(ctx);
		timer = setInterval(() => {
			try {
				wakeDue(flow, Date.now(), door);
			} catch {
				// A folder that can't be read wakes nobody now; the next
				// look reads afresh.
			}
		}, everyMs);
		timer.unref();
	});
	pi.on("agent_end", (_event, ctx) => learnt(ctx));
	pi.on("session_shutdown", stop);
	const name = (parking: string) => {
		if (on?.mission === undefined) return;
		const session = on.ctx.sessionManager.getSessionId();
		if (parking !== session) return;
		try {
			const will = willAtPark({ ...reading, flow }, pi.events, {
				session,
				entries: on.ctx.sessionManager.getBranch(),
				waitingOn: waitingOn(),
				now: Date.now(),
				mission: on.mission,
			});
			const boot = currentBootToken();
			if (will === undefined) dropWill(flow, session);
			else keepWill(flow, boot === undefined ? will : { ...will, boot });
		} catch {
			// A record that can't be read names no time, and the park
			// goes ahead as it did before a will was kept.
		}
	};
	pi.events?.on(PARK_ASK, (data: unknown) => {
		if (!isParkAsk(data) || data.restart || data.goesOn || data.check) return;
		// No park follows a refused ask, and only a node takes the time
		// before the park is said.
		if (data.refusals.length > 0 || !byNode()) return;
		name(data.session);
	});
	pi.events?.on(PARKING, (data: unknown) => {
		if (isParking(data)) name(data.session);
	});
}
