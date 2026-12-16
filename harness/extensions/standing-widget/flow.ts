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
 *
 * A session that put its remains to its web and heard nothing in two
 * hours is told that too, once, the same way: nothing else would start
 * the turn in which it puts them to the network (lib/mesh/remains.ts).
 *
 * Not knowing leans toward saying nothing: a session on no quest, one
 * whose quest can't be read, and one whose pi began within the half
 * hour, as a window the person has just reopened did, are told
 * nothing.
 */

import {
	mkdirSync,
	readdirSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { hosted } from "../../lib/core/session/index.ts";
import { isRecord } from "../../lib/internal/record.ts";
import { askOwnFlow } from "../../lib/internal/session/own-flow-ask.ts";
import {
	type FlowLine,
	flowFolder,
	flowInLog,
	flowLine,
	keepFlow,
	type OwnFlow,
	ownFlowSaid,
	stretchNow,
} from "../../lib/mesh/own-flow.ts";
import { ownRecordCounted, ownStretch } from "../../lib/mesh/own-record.ts";
import {
	isUnansweredSaid,
	type RemainsKept,
	remainsKept,
	remainsStand,
	UNTAKEN_AFTER_MS,
	type UnansweredLine,
	unansweredSaid,
} from "../../lib/mesh/remains.ts";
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

/**
 * How long after its pi began a session is told nothing: a session
 * somebody has just reopened is about to be written to.
 */
export const START_GRACE_MS = 30 * 60_000;

/** How a turn taken in the shared folder is named, before its pace's number. */
const TURN = "turn-";

/** Where a machine keeps what a flow reading counts, and its record of them. */
export interface FlowPlaces extends ReadingPlaces {
	/** The folder of the machine's fallow record, and of its turns. */
	readonly flow: string;
	/**
	 * The cell this session's node says started it (lib/mesh/
	 * started-by.ts), read where its quest's record names no cell;
	 * left out, nobody is named.
	 */
	starter?(): Promise<string | undefined>;
}

/** When the turn kept as `file` was taken, or long ago where it says none. */
function takenAt(file: string): number {
	try {
		const at = Number(readFileSync(file, "utf8").trim());
		return Number.isFinite(at) ? at : 0;
	} catch {
		// No such turn.
		return 0;
	}
}

/**
 * Take a turn to tell a session, in the folder `dir` every session of
 * the machine shares: whether one was free. A turn is a file named for
 * its pace, made only where none stands, so two sessions looking in
 * one pace never both take it, and it holds when it was taken, so a
 * session in the next pace waits out the gap: a pace is the least
 * time between two tellings, not a window of the clock. Turns older
 * than the one before are cleared. No turn is had where the folder
 * can't be written, so nothing is told unpaced.
 */
export function takeTurn(dir: string, now: number): boolean {
	const pace = Math.floor(now / PACE_MS);
	const before = takenAt(join(dir, `${TURN}${pace - 1}`));
	if (now - before < PACE_MS) return false;
	try {
		mkdirSync(dir, { recursive: true });
		writeFileSync(join(dir, `${TURN}${pace}`), `${now}\n`, { flag: "wx" });
	} catch {
		// Taken by another session this pace, or a folder that can't be
		// written: either way this session tells nothing now.
		return false;
	}
	try {
		for (const name of readdirSync(dir)) {
			const taken = Number(name.slice(TURN.length));
			if (name.startsWith(TURN) && taken < pace - 1) {
				rmSync(join(dir, name), { force: true });
			}
		}
	} catch {
		// Older turns left standing cost a few small files and no telling.
	}
	return true;
}

/** The part of pi's bus asking needs. */
interface Bus {
	emit(channel: string, data: unknown): void;
}

/** A reading to say, and the line it was kept as. */
export interface FlowTold {
	readonly line: FlowLine | UnansweredLine;
	readonly said: string;
}

/** The text of a user's message entry, or none for any other entry. */
function userText(entry: unknown): string | undefined {
	if (!isRecord(entry) || entry.type !== "message") return undefined;
	const message = entry.message;
	if (!isRecord(message) || message.role !== "user") return undefined;
	const content = message.content;
	if (typeof content === "string") return content;
	if (!Array.isArray(content)) return undefined;
	return content
		.map((part) =>
			isRecord(part) && typeof part.text === "string" ? part.text : "",
		)
		.join("");
}

/**
 * The remains `session` put to its web that have gone two hours with
 * no answer and of which it has not yet been told, as its `entries`
 * show; nothing where it kept none, they went to the network, or a day
 * has passed.
 */
function unanswered(
	dir: string,
	session: string,
	entries: readonly unknown[],
	now: number,
): RemainsKept | undefined {
	const kept = remainsKept(dir, session);
	if (kept === undefined || kept.by !== "web") return undefined;
	const put = Date.parse(kept.at);
	if (now - put < UNTAKEN_AFTER_MS || !remainsStand(kept, now)) {
		return undefined;
	}
	const told = entries.some((entry) => {
		const text = userText(entry);
		const at =
			isRecord(entry) && typeof entry.timestamp === "string"
				? Date.parse(entry.timestamp)
				: Number.NaN;
		return text !== undefined && isUnansweredSaid(text) && at >= put;
	});
	return told ? undefined : kept;
}

/**
 * The flow reading `at.session` is said at rest, at `at.now`, with
 * the `entries` of its branch and whether its strip says what it
 * waits on: nothing where it is not starving, where it is paused,
 * where the mesh names no address it signs with, where another
 * session of the machine took a turn within the pace, or where the
 * line couldn't be kept. A rows file that is there and can't be read
 * counts as a row, so the session reads as held. Remains it put that
 * went two hours unanswered are said first, whatever its stretch.
 * What costs least is read first: its log, then its stretch, and only
 * past that its whole record and the mesh.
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
	const left = unanswered(places.flow, at.session, at.entries, at.now);
	if (left !== undefined) {
		const mesh = askOwnFlow(bus, at.session, undefined);
		if (mesh === undefined || mesh.paused) return undefined;
		const line: UnansweredLine = {
			kind: "unanswered",
			session: at.session,
			cell: mesh.cell,
			at: new Date(at.now).toISOString(),
			remains: left.id,
		};
		return takeTurn(places.flow, at.now) && keepFlow(places.flow, line)
			? { line, said: unansweredSaid(left) }
			: undefined;
	}
	const stretchMs = ownStretch(record, quest);
	const due = stretchNow({ stretchMs, told: log.told });
	if (stretchMs === undefined || due === undefined || quietMs < due) {
		return undefined;
	}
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
	let began = 0;
	const stop = () => {
		clearInterval(timer);
		timer = undefined;
	};
	const look = async (ctx: ExtensionContext) => {
		if (looking || !pi.events || !atRest(ctx)) return;
		if (Date.now() - began < START_GRACE_MS) return;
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
		began = Date.now();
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
