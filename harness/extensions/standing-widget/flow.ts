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
 * parked session has no process to look: it is woken at the time it
 * named as it parked (will.ts), and told by its own look then.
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
 * It is not told where the mesh holds an answer from a cell they were
 * put to, and is told whatever its strip says it waits on.
 *
 * Quiet is one sign of a cell's end and its web gives others, each
 * read from a record: the hypha it works on or one above it sealed,
 * the cell its record names as asker ended, a twin live on its own
 * hypha. The first two cut its stretch to an hour; all are said.
 *
 * A session the reading leaves alone because it names a wait may
 * have rested on that wait for hours with nothing out to wake it: the
 * same look, under the same rest, grace and pace, then gives it the
 * turn still.ts judges, and only where the reading says nothing.
 *
 * Not knowing leans toward saying nothing: a session on no quest, one
 * whose quest can't be read, and one whose pi began within the half
 * hour, as a window the person has just reopened did, are told
 * nothing.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { hosted } from "../../lib/core/session/index.ts";
import { isRecord } from "../../lib/internal/record.ts";
import { startedItself } from "../../lib/internal/reload/started-again.ts";
import { askOwnFlow } from "../../lib/internal/session/own-flow-ask.ts";
import { isParkAsk, PARK_ASK } from "../../lib/internal/session/park.ts";
import { questAddress, sessionAddress } from "../../lib/mesh/address.ts";
import { reachKept } from "../../lib/mesh/code-run.ts";
import {
	type FlowLine,
	type FlowSigns,
	flowFolder,
	flowInLog,
	flowLine,
	keepFlow,
	type OwnFlow,
	ownFlowSaid,
	SHORTEST_STRETCH_MS,
	stretchNow,
	takeTurn,
} from "../../lib/mesh/own-flow.ts";
import {
	ownMission,
	ownRecordCounted,
	type ReachKept,
} from "../../lib/mesh/own-record.ts";
import {
	type LateWake,
	lateSaid,
	readAtWake,
	takeWoken,
} from "../../lib/mesh/own-wake.ts";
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
import { type StillPlaces, stillLook, stillPlaces } from "./still.ts";

/** How often a session at rest looks at its flow. */
export const LOOK_EVERY_MS = 5 * 60_000;

/**
 * How long after its pi began a session is told nothing: a session
 * somebody has just reopened is about to be written to.
 */
export const START_GRACE_MS = 30 * 60_000;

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
	/**
	 * What its hypha's landings are held against (lib/mesh/code-run.ts),
	 * so that one merged and on no machine of the person's counts as
	 * open, as the seal counts it; left out, or answering nothing, none
	 * is counted so.
	 */
	reach?(): Promise<ReachKept | undefined>;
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
 * The remains `session` put to its web of which it has not yet been
 * told that nobody answered, as its `entries` show, however long ago
 * they were put; nothing where it kept none, they went to the network,
 * or a day has passed.
 */
export function remainsUntold(
	dir: string,
	session: string,
	entries: readonly unknown[],
	now: number,
): RemainsKept | undefined {
	const kept = remainsKept(dir, session);
	if (kept === undefined || kept.by !== "web") return undefined;
	const put = Date.parse(kept.at);
	if (!remainsStand(kept, now)) return undefined;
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

/** Those remains, once they have gone two hours with no answer. */
function unanswered(
	dir: string,
	session: string,
	entries: readonly unknown[],
	now: number,
): RemainsKept | undefined {
	const kept = remainsUntold(dir, session, entries, now);
	return kept !== undefined && now - Date.parse(kept.at) >= UNTAKEN_AFTER_MS
		? kept
		: undefined;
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
		/** When a wake at the time it named started it, where one did. */
		readonly wokenAt?: number;
		/** How late that wake came, where a boot passed over its time. */
		readonly late?: LateWake;
	},
): Promise<FlowTold | undefined> {
	// A wake a boot made late says so under whatever is told, so the
	// session doesn't take the machine's stop for a quiet of its own.
	const told = (said: string) =>
		at.late === undefined ? said : `${said}\n${lateSaid(at.late)}`;
	const quest = await places.questOf(at.session);
	// Only a word put to an address of its own is flow (own-flow.ts).
	const own = [
		sessionAddress(at.session),
		...(quest === undefined ? [] : [questAddress(quest)]),
	];
	const entries =
		at.wokenAt === undefined
			? at.entries
			: readAtWake(at.entries, at.wokenAt, own);
	const log = flowInLog(entries, own);
	if (log.lastAt === undefined) return undefined;
	const quietMs = at.now - log.lastAt;
	if (quietMs < SHORTEST_STRETCH_MS) return undefined;
	// A session that put its remains most often says in its strip that
	// it waits on their answer, so that line holds no telling of them.
	const left = unanswered(places.flow, at.session, entries, at.now);
	if (left !== undefined) {
		const put = { id: left.id, to: left.to };
		const mesh = askOwnFlow(bus, at.session, undefined, put);
		if (mesh === undefined || mesh.paused) return undefined;
		if (mesh.taken === undefined) {
			const line: UnansweredLine = {
				kind: "unanswered",
				session: at.session,
				cell: mesh.cell,
				at: new Date(at.now).toISOString(),
				remains: left.id,
			};
			return takeTurn(places.flow, at.now) && keepFlow(places.flow, line)
				? { line, said: told(unansweredSaid(left)) }
				: undefined;
		}
	}
	if (at.waitingOn) return undefined;
	const record = {
		quests: quest === undefined ? "" : await places.questsOf(quest),
		ownChanges: places.ownChanges,
		waiting: places.waiting,
	};
	const { stretchMs, asker, movedOn } = ownMission(record, quest);
	if (stretchMs === undefined) return undefined;
	const recorded = asker.by === "cell" ? asker.address : undefined;
	const sealed: FlowSigns = { ...(movedOn ? { movedOn } : {}), twins: [] };
	const due = stretchNow({ stretchMs, told: log.told, signs: sealed });
	// Short of its stretch, only the end of the cell its record names as
	// asker could still cut it, so only then is the mesh asked this early.
	let early: ReturnType<typeof askOwnFlow>;
	if (due === undefined || quietMs < due) {
		if (recorded === undefined) return undefined;
		early = askOwnFlow(bus, at.session, recorded);
		if (early?.askerEnded !== true) return undefined;
	}
	// Asked only here, where a reading is about to be said: a node that
	// can't be asked leaves the count as it is without one.
	const reach = await places.reach?.().catch(() => undefined);
	const quiet = { unanswered: [], waits: 0 };
	const { open } = ownRecordCounted(record, quest, quiet, reach);
	const named = recorded ?? (await places.starter?.());
	const mesh = early ?? askOwnFlow(bus, at.session, named);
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
		signs: {
			...sealed,
			...(mesh.askerEnded && named !== undefined ? { askerEnded: named } : {}),
			twins: mesh.twins,
		},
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
	return { line, said: told(ownFlowSaid(flow)) };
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
	still: StillPlaces = stillPlaces(pi, flow),
): void {
	let timer: ReturnType<typeof setInterval> | undefined;
	let session: string | undefined;
	let looking = false;
	let began = 0;
	// When a wake at the time it named started it, until it has looked,
	// and how late it came where a boot passed over that time.
	let wokenAt: number | undefined;
	let late: LateWake | undefined;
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
			const places = { ...reading, flow, starter, reach: () => reachKept() };
			const told = await flowAtRest(places, pi.events, {
				session: ctx.sessionManager.getSessionId(),
				entries: ctx.sessionManager.getBranch(),
				waitingOn: waitingOn(),
				now: Date.now(),
				...(wokenAt === undefined ? {} : { wokenAt }),
				...(late === undefined ? {} : { late }),
			});
			// Looked at again, since the reading took a while to count.
			if (told !== undefined && atRest(ctx)) pi.sendUserMessage(told.said);
			if (told === undefined) await stillLook(still, pi, ctx, atRest);
		} finally {
			looking = false;
			wokenAt = undefined;
			late = undefined;
		}
	};
	// A session woken to read its flow parks in five minutes where no
	// window views it, which may be before its first look: the wake
	// would have told it nothing. Two looks on, it is held no longer.
	pi.events?.on(PARK_ASK, (data: unknown) => {
		if (!isParkAsk(data) || data.restart || data.goesOn) return;
		if (wokenAt === undefined || data.session !== session) return;
		if (Date.now() - wokenAt >= 2 * everyMs) return;
		data.refusals.push(
			"it was woken at the time it named and has not read its flow yet",
		);
	});
	pi.on("session_start", (_event, ctx) => {
		stop();
		if (!ctx.hasUI && !hosted()) return;
		// A start the session made itself, to take a harness laid for it,
		// and one at the time it named as it parked, reopened nothing, so
		// neither waits out the half hour. Nor does the first start after
		// a boot passed over that time: it is that wake, come late.
		const branch = ctx.sessionManager.getBranch();
		session = ctx.sessionManager.getSessionId();
		const byNode = workerSocket() !== undefined;
		const woken = takeWoken(flow, session, Date.now(), byNode);
		wokenAt = woken ? Date.now() : undefined;
		late = woken?.late;
		const unopened = wokenAt !== undefined || startedItself(branch, Date.now());
		began = unopened ? 0 : Date.now();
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
