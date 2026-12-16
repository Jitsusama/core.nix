/**
 * A session's flow reading, said to it at rest: what flows to it
 * (lib/mesh/own-flow.ts), read from its own log, its quest's record
 * and what the mesh holds of it, once it has been quiet for the
 * stretch its mission sets with nothing holding it.
 *
 * A starving session takes no turn, so no tool's answer reaches it.
 * Its own process looks instead, every few minutes while it is at
 * rest, and says the reading as a turn the harness starts. Nothing
 * outside the session does this: no cell watches another, and a
 * parked session has no process to look, so none is woken by it.
 *
 * On 14 December one message woke ten quiet sessions on a desktop at
 * once and its memory reclaimer gave up for seven seconds while Joel
 * typed. So a machine paces these tellings: one session a pace, by a
 * turn taken in a folder every session of the machine shares, and a
 * session that finds the turn taken looks again later. The reading
 * says to answer from what the session holds.
 *
 * Each telling is a line of the machine's record, which a measure
 * reads, and none is said that the record doesn't hold.
 */

import { mkdirSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { hosted } from "../../lib/core/session/index.ts";
import { askOwnFlow } from "../../lib/internal/session/own-flow-ask.ts";
import {
	type FlowLine,
	flowFolder,
	flowInLog,
	flowLine,
	keepFlow,
	type OwnFlow,
	ownFlowSaid,
} from "../../lib/mesh/own-flow.ts";
import { ownRecordCounted, ownStretch } from "../../lib/mesh/own-record.ts";
import { starterOf } from "../../lib/mesh/started-by.ts";
import { waitingKnown } from "../../lib/mesh/waiting.ts";
import { workerSocket } from "../../lib/mesh/worker-socket.ts";
import type { ReadingPlaces } from "./reading.ts";

/** How often a session at rest looks at its flow. */
export const LOOK_EVERY_MS = 5 * 60_000;

/** How long a machine leaves between two sessions it tells. */
export const PACE_MS = 5 * 60_000;

/** The shortest stretch a mission states, under which nothing is read. */
const SHORTEST_STRETCH_MS = 60 * 60_000;

/** How a turn taken in the shared folder is named, before its pace's number. */
const TURN = "turn-";

/** Where a machine keeps what a flow reading counts, and its record of them. */
export interface FlowPlaces extends ReadingPlaces {
	/** The folder of the machine's record of flow, and of its turns. */
	readonly flow: string;
	/**
	 * The cell this session's node says started it (lib/mesh/
	 * started-by.ts), read where its quest's record names no cell;
	 * left out, nobody is named.
	 */
	starter?(): Promise<string | undefined>;
}

/**
 * Take this pace's turn to tell a session, in the folder `dir` every
 * session of the machine shares: whether it was free. A turn is a file
 * made only where none stands, so two sessions looking in one pace
 * never both take it; turns of earlier paces are cleared. No turn is
 * had where the folder can't be written, so nothing is told unpaced.
 */
export function takeTurn(dir: string, now: number): boolean {
	const turn = `${TURN}${Math.floor(now / PACE_MS)}`;
	try {
		mkdirSync(dir, { recursive: true });
		writeFileSync(join(dir, turn), "", { flag: "wx" });
	} catch {
		// Taken by another session this pace, or a folder that can't be
		// written: either way this session tells nothing now.
		return false;
	}
	try {
		for (const name of readdirSync(dir)) {
			if (name.startsWith(TURN) && name !== turn) {
				rmSync(join(dir, name), { force: true });
			}
		}
	} catch {
		// Older turns left standing cost a few empty files and no telling.
	}
	return true;
}

/** The part of pi's bus asking needs. */
interface Bus {
	emit(channel: string, data: unknown): void;
}

/** A flow reading to say, and the line it was kept as. */
export interface FlowTold {
	readonly line: FlowLine;
	readonly said: string;
}

/**
 * The flow reading `at.session` is said at rest, at `at.now`, with
 * the `entries` of its branch and whether its strip says what it
 * waits on: nothing where it is not starving, where it is paused,
 * where the mesh names no address it signs with, where another
 * session of the machine has this pace's turn, or where the line
 * couldn't be kept. A rows file that is there and can't be read
 * counts as a row, so the session reads as held.
 */
export async function flowAtRest(
	places: FlowPlaces,
	bus: Bus,
	at: {
		readonly session: string;
		readonly entries: readonly unknown[];
		readonly waitingOn: boolean;
		readonly now: number;
	},
): Promise<FlowTold | undefined> {
	const log = flowInLog(at.entries);
	if (log.lastAt === undefined) return undefined;
	const quietMs = at.now - log.lastAt;
	if (quietMs < SHORTEST_STRETCH_MS || at.waitingOn) return undefined;
	const quest = await places.questOf(at.session);
	const record = {
		quests: quest === undefined ? "" : await places.questsOf(quest),
		ownChanges: places.ownChanges,
		waiting: places.waiting,
	};
	const stretchMs = ownStretch(record, quest);
	if (stretchMs === undefined || quietMs < stretchMs) return undefined;
	const { asker, open } = ownRecordCounted(record, quest, {
		unanswered: [],
		waits: 0,
	});
	const named =
		asker.by === "cell" && asker.address !== undefined
			? asker.address
			: await places.starter?.();
	const mesh = askOwnFlow(bus, at.session, named);
	if (mesh === undefined || mesh.paused) return undefined;
	const rows =
		quest === undefined
			? 0
			: (waitingKnown(places.waiting, quest)?.length ?? 1);
	const flow: OwnFlow = {
		quietMs,
		stretchMs,
		told: log.told,
		holds: {
			waits: mesh.waits,
			rows,
			questions: mesh.questions,
			asked: mesh.asked,
			waitingOn: at.waitingOn,
		},
		web: mesh.web,
		open,
	};
	const line = flowLine(flow, {
		session: at.session,
		cell: mesh.cell,
		at: at.now,
	});
	if (line === undefined) return undefined;
	if (!takeTurn(places.flow, at.now) || !keepFlow(places.flow, line)) {
		return undefined;
	}
	return { line, said: ownFlowSaid(flow) };
}

/** Whether nothing runs, waits or is typed in the session `ctx` is. */
function atRest(ctx: ExtensionContext): boolean {
	const typed = ctx.hasUI ? ctx.ui.getEditorText().trim().length > 0 : false;
	return ctx.isIdle() && !ctx.hasPendingMessages() && !typed;
}

/**
 * Have each session `pi` starts look at its flow every `everyMs`
 * while it is at rest, and say the reading as a turn of its own where
 * it starves. Only a session somebody can read, on a screen or in a
 * host, since the telling starts a run. `waitingOn` says whether its
 * strip names what it waits on. A look that fails says nothing: the
 * next one looks afresh, and the timer never holds pi open.
 */
export function flowWatch(
	pi: ExtensionAPI,
	reading: ReadingPlaces,
	waitingOn: () => boolean,
	everyMs: number = LOOK_EVERY_MS,
	flow: string = flowFolder(),
): void {
	let timer: ReturnType<typeof setInterval> | undefined;
	let looking = false;
	const stop = () => {
		clearInterval(timer);
		timer = undefined;
	};
	const look = async (ctx: ExtensionContext) => {
		if (looking || !pi.events || !atRest(ctx)) return;
		looking = true;
		try {
			const starter = () => starterOf(workerSocket());
			const places = { ...reading, flow, starter };
			const told = await flowAtRest(places, pi.events, {
				session: ctx.sessionManager.getSessionId(),
				entries: ctx.sessionManager.getBranch(),
				waitingOn: waitingOn(),
				now: Date.now(),
			});
			// Looked at again, since the reading took a while to count.
			if (told !== undefined && atRest(ctx)) pi.sendUserMessage(told.said);
		} finally {
			looking = false;
		}
	};
	pi.on("session_start", (_event, ctx) => {
		stop();
		if (!ctx.hasUI && !hosted()) return;
		timer = setInterval(() => {
			look(ctx).catch(() => {
				// A context gone stale or a record that can't be read says
				// nothing now; the next look reads afresh.
			});
		}, everyMs);
		timer.unref();
	});
	pi.on("session_shutdown", stop);
}
