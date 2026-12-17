/**
 * A session told, in the answer to a `standing` call, the signs that
 * its work has outgrown one cell (lib/mesh/outgrown.ts), and each cell
 * it starts kept beside what it was told.
 *
 * The signs are counted from what the session already has: the
 * compactions its own log holds, its quest's record of landings, plan
 * and quests under it, and the questions the mesh holds put to it.
 * They ride the tool's answer as a session's own reading does
 * (reading.ts), so they start no turn, go through no inbox and reach
 * no person, and no cell stands anywhere to watch for them. A session
 * says its standing as its work moves, so the call after a compaction
 * is where a session that has just summarized itself again reads how
 * often it has.
 *
 * A session's log is where what it was told is read from, so a start,
 * a compaction or a rollover repeats nothing. A rollover, and the view
 * a host keeps of a conversation, leave every compaction but the last
 * behind, so each is also kept as a small entry of its own, which both
 * keep: the count is of both, each compaction once. The entry holds
 * the compaction's id and nothing else, its time being its own as pi
 * stamps it, so a hosted session's log and a plain one's hold the
 * same.
 *
 * A rollover also carries on under a new id, with every entry copied
 * as it stood, so a rolled log's tellings and starts name the id
 * before; a fork's log holds another session's the same way. The two
 * are told apart by what the roll is asked to carry: the ids the
 * session has had, and its day's compactions, since the entry beside
 * a compaction is appended in a handler the roll may not wait for.
 *
 * Each cell the session then starts, with `mesh_sprout` or with a
 * spawn of its hypha's own, is kept as a line naming the telling it
 * came after. Its answer is read here as it passes, so the tool that
 * starts a cell knows nothing of this.
 *
 * Each telling is also said on pi's bus, for the mesh to keep its
 * time and signs in the session's presence: the one record of it that
 * reaches the machine a cell it starts runs on
 * (lib/internal/session/outgrown-told.ts).
 */

import { dirname, join } from "node:path";
import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { isHyphaTool } from "../../lib/core/quest/said.ts";
import { spawnStarted } from "../../lib/internal/quest/sessions/spawn-started.ts";
import { isRecord } from "../../lib/internal/record.ts";
import { sayOutgrownTold } from "../../lib/internal/session/outgrown-told.ts";
import { askOwnOnMesh } from "../../lib/internal/session/own-on-mesh.ts";
import {
	carriedBy,
	ROLLOVER_CARRY,
	recordIndex,
} from "../../lib/internal/session/rollover.ts";
import { onTrunkSince, ownChanges } from "../../lib/mesh/looks/own-landed.ts";
import { openOnQuest, questsListed } from "../../lib/mesh/open-on-quest.ts";
import {
	keepOutgrown,
	type OutgrownLine,
	type Outgrowth,
	outgrownLine,
	outgrownLineFrom,
	outgrownSaid,
	owedTelling,
	type StartedWhere,
	splitLine,
} from "../../lib/mesh/outgrown.ts";
import { shapedAsName } from "../../lib/mesh/sprout.ts";
import type { ReadingPlaces } from "./reading.ts";

/** The custom entry a session's log keeps each of its compactions as. */
export const OWN_COMPACTION_ENTRY = "own-compaction";

/** The custom entry a session's log keeps each telling as. */
export const OUTGROWN_ENTRY = "outgrown-told";

/** The custom entry a session's log keeps each cell it started as. */
export const OWN_SPLIT_ENTRY = "own-split";

/** The tool whose answer the telling rides. */
const STANDING_TOOL = "standing";

/** The tool that starts a cell. */
const SPROUT_TOOL = "mesh_sprout";

/** What a roll's record keeps of this under. */
const CARRY_NAME = "outgrown";

/**
 * The custom entry a rolled log keeps of the session that carried on
 * in it: the first after the roll's record. A log forked from a
 * rolled one copies the record and this with it, which names another.
 */
export const OWN_ROLL_ENTRY = "own-roll";

/**
 * Most ids kept. A log rolls only at a compaction, and one session had
 * 49 of those on 16 December 2026, so this is more rolls than a day
 * has held. Past it the oldest id's tellings and starts are read as
 * another's: a session may then be told once more than it was owed.
 */
const IDS_KEPT = 64;

/**
 * Most compactions carried: more than a day holds at one every ten
 * minutes, so a count of the day is never short by it.
 */
const COMPACTIONS_KEPT = 200;

/** How far back compactions, landings and starts are counted. */
const DAY_MS = 24 * 60 * 60_000;

/**
 * The longest a call's answer waits on its telling: past it the answer
 * goes without one, as it does without a reading. Only a wait is
 * bounded so: the walk of the quests and the reads of a quest's record
 * are the thread's own, and one that stalls holds the call as any read
 * of the session's does.
 */
const MOST_WAIT_MS = 2_000;

/**
 * The folder of the machine's record of tellings and starts, a file a
 * UTC day: beside its record of readings, which the same measure reads.
 */
export function outgrownRecord(places: ReadingPlaces): string {
	return join(dirname(places.readings), "outgrown");
}

/** What a session's log holds that a telling is counted from. */
interface Logged {
	/** The session's id, then the ids its log had before it rolled over. */
	readonly sessions: readonly string[];
	/** When each compaction was, by its entry's id. */
	readonly compactions: Map<string, number>;
	/** The telling the session was last given. */
	told: OutgrownLine | undefined;
	/** When each cell the session started was started. */
	readonly starts: number[];
}

/** A time a log's entry holds, in milliseconds, or nothing. */
function timeOf(value: unknown): number | undefined {
	const at = typeof value === "string" ? Date.parse(value) : value;
	return typeof at === "number" && Number.isFinite(at) ? at : undefined;
}

/** What a roll's record carries of a session for its fresh log. */
interface Carried {
	/** The ids the session's log has had, the newest first. */
	readonly sessions: readonly string[];
	/** The day's compactions, each with its entry's id and its time. */
	readonly compactions: readonly { id: string; at: string }[];
}

/** What the roll `entries` carry on from was asked to carry, as far as it reads. */
function carriedIn(entries: readonly unknown[]): Carried {
	const carried = carriedBy(entries, CARRY_NAME);
	const listed = (key: string): unknown[] => {
		const list = isRecord(carried) ? carried[key] : undefined;
		return Array.isArray(list) ? list : [];
	};
	return {
		sessions: listed("sessions").filter(
			(id): id is string => typeof id === "string",
		),
		compactions: listed("compactions").flatMap((one) =>
			isRecord(one) && typeof one.id === "string" && typeof one.at === "string"
				? [{ id: one.id, at: one.at }]
				: [],
		),
	};
}

/**
 * The session that carried on from the newest roll `entries` hold, as
 * the first {@link OWN_ROLL_ENTRY} after that roll's record says, or
 * nothing where none has said so or the log never rolled.
 */
function carriedOnIn(entries: readonly unknown[]): string | undefined {
	const record = recordIndex(entries);
	if (record < 0) return undefined;
	for (const entry of entries.slice(record + 1)) {
		if (!isRecord(entry) || entry.type !== "custom") continue;
		if (entry.customType !== OWN_ROLL_ENTRY || !isRecord(entry.data)) continue;
		const { session } = entry.data;
		if (typeof session === "string") return session;
	}
	return undefined;
}

/**
 * What `session`'s branch `entries` hold: its log's compactions, each
 * once, with the ones a roll carried, and of the tellings and starts
 * only its own, under this id or one its log had before a roll, since
 * a log forked from another's holds that one's. The ids a roll
 * carried are its own only where the log says this session carried
 * on from that roll: a fork of a rolled log holds the roll's record
 * too. Its starts are counted once for each id that holds one, since
 * a start asked again under its name is answered again.
 */
export function loggedIn(entries: readonly unknown[], session: string): Logged {
	const carried = carriedIn(entries);
	const before = carriedOnIn(entries) === session ? carried.sessions : [];
	const logged: Logged = {
		sessions: [...new Set([session, ...before])].slice(0, IDS_KEPT),
		compactions: new Map(),
		told: undefined,
		starts: [],
	};
	/** When each start was first answered, by the id that holds it. */
	const startedBy = new Map<string, number>();
	const compacted = (id: unknown, when: unknown) => {
		const at = timeOf(when);
		if (typeof id === "string" && at !== undefined) {
			logged.compactions.set(id, at);
		}
	};
	for (const one of carried.compactions) compacted(one.id, one.at);
	for (const entry of entries) {
		if (!isRecord(entry)) continue;
		if (entry.type === "compaction") compacted(entry.id, entry.timestamp);
		if (entry.type !== "custom" || !isRecord(entry.data)) continue;
		const { data } = entry;
		if (entry.customType === OWN_COMPACTION_ENTRY) {
			compacted(data.id, entry.timestamp);
		}
		if (!logged.sessions.some((id) => id === data.session)) continue;
		if (entry.customType === OUTGROWN_ENTRY) {
			logged.told = outgrownLineFrom(data) ?? logged.told;
		}
		const started = timeOf(data.at);
		if (entry.customType === OWN_SPLIT_ENTRY && started !== undefined) {
			const held =
				typeof data.held === "string" ? data.held : `no ${startedBy.size}`;
			if (!startedBy.has(held)) startedBy.set(held, started);
		}
	}
	logged.starts.push(...startedBy.values());
	return logged;
}

/** How many of `times` lie within a day before `now`. */
const inLastDay = (times: Iterable<number>, now: number): number =>
	[...times].filter((at) => at > now - DAY_MS && at <= now).length;

/**
 * What a roll at `now` carries of `logged` for the fresh log: the ids
 * the session has had, and its compactions of the last day, the
 * newest kept where there are more than {@link COMPACTIONS_KEPT}.
 * Nothing for a session whose log holds none of it: no compaction in
 * the day, no telling and no start.
 */
function carriedFrom(logged: Logged, now: number): Carried | undefined {
	const compactions = [...logged.compactions]
		.filter(([, at]) => at > now - DAY_MS)
		.sort(([, first], [, second]) => first - second)
		.slice(-COMPACTIONS_KEPT)
		.map(([id, at]) => ({ id, at: new Date(at).toISOString() }));
	const own = logged.told !== undefined || logged.starts.length > 0;
	if (compactions.length === 0 && !own) return undefined;
	return { sessions: logged.sessions, compactions };
}

/** The part of pi's bus asking needs. */
interface Bus {
	emit(channel: string, data: unknown): void;
}

/** A telling to say, and the line it was kept as. */
export interface OutgrownTold {
	readonly line: OutgrownLine;
	readonly said: string;
}

/**
 * What `quest`'s record holds for a telling at `now`: its landings in
 * the last day, its plan's unchecked items and the live quests under
 * it. A record of its changes that can't be read holds landings
 * nobody knows: said as none, it alone would hold the summarizing
 * sign.
 */
async function questCounted(
	places: ReadingPlaces,
	quest: string,
	now: number,
): Promise<Pick<Outgrowth, "landings" | "planUnchecked" | "liveUnder">> {
	const index = questsListed(await places.questsOf(quest));
	const open = openOnQuest(
		{
			questDir: index?.quests.get(quest)?.dir,
			index,
			ownChanges: places.ownChanges,
			waiting: places.waiting,
		},
		quest,
	);
	let landings: number | undefined;
	try {
		landings = onTrunkSince(ownChanges(places.ownChanges, quest), now - DAY_MS);
	} catch {
		// There and unreadable: the landings are not known.
	}
	return {
		landings,
		planUnchecked: open.planUnchecked,
		liveUnder: open.liveChildren,
	};
}

/**
 * The telling `session` is owed at `now`, kept in the machine's record,
 * with `logged` what its log holds: nothing where no sign holds, where
 * it was told and has neither compacted three times since nor gained
 * a sign, where
 * the mesh names no address the session signs with, or where the line
 * couldn't be kept, since nothing is told that the record doesn't
 * hold. Nothing is kept once `call.open` is false.
 */
async function tellingCounted(
	places: ReadingPlaces,
	bus: Bus,
	session: string,
	logged: Logged,
	now: number,
	call: { readonly open: boolean },
): Promise<OutgrownTold | undefined> {
	const mesh = askOwnOnMesh(bus, session);
	if (mesh === undefined) return undefined;
	const quest = await places.questOf(session);
	const counted: Outgrowth = {
		quest: quest !== undefined,
		compactions: inLastDay(logged.compactions.values(), now),
		// The cells that wait, and not their questions: no one cell's
		// messages are the sign.
		unanswered: new Set(mesh.unanswered).size,
		started: inLastDay(logged.starts, now),
		sought: mesh.sought?.count,
		soughtBy: mesh.sought?.by,
		...(quest === undefined
			? { landings: 0, planUnchecked: undefined, liveUnder: undefined }
			: await questCounted(places, quest, now)),
	};
	const line = outgrownLine(counted, { session, cell: mesh.cell, at: now });
	if (line === undefined) return undefined;
	const toldAt = logged.told ? Date.parse(logged.told.at) : now;
	const compactedSince = [...logged.compactions.values()].filter(
		(at) => at > toldAt,
	).length;
	if (!owedTelling(logged.told, line, compactedSince)) return undefined;
	if (!call.open || !keepOutgrown(outgrownRecord(places), line)) {
		return undefined;
	}
	return { line, said: outgrownSaid(counted) };
}

/**
 * The telling `session` is owed at a `standing` call
 * ({@link tellingCounted}), or nothing where it isn't counted within
 * `wait` milliseconds: the call's answer goes without it, and what is
 * counted later is neither said nor kept.
 */
export async function outgrownAtStanding(
	places: ReadingPlaces,
	bus: Bus,
	session: string,
	logged: Logged,
	now: number,
	wait: number = MOST_WAIT_MS,
): Promise<OutgrownTold | undefined> {
	const call = { open: true };
	let timer: ReturnType<typeof setTimeout> | undefined;
	const late = new Promise<undefined>((resolve) => {
		timer = setTimeout(() => resolve(undefined), wait);
	});
	const counted = tellingCounted(places, bus, session, logged, now, call);
	try {
		// The race hears the count either way, so one that fails after
		// the call went on is nobody's to hear and nothing's to throw.
		return await Promise.race([counted, late]);
	} finally {
		call.open = false;
		clearTimeout(timer);
	}
}

/**
 * Where a start's answer says the cell began, as the tool's details
 * hold it: a machine and the id that holds it there, each only where
 * it is shaped as a name, since a node-placed start's are held to no
 * shape before they get here.
 */
function startedIn(details: unknown): StartedWhere | undefined {
	if (!isRecord(details)) return undefined;
	const began = details.started ?? details.sprouted;
	if (!isRecord(began)) return undefined;
	const named = (value: unknown): value is string =>
		typeof value === "string" && shapedAsName(value);
	return {
		...(named(began.machine) ? { machine: began.machine } : {}),
		...(named(began.held) ? { held: began.held } : {}),
	};
}

/**
 * The session a spawn's answer says it started, as a start is kept:
 * the id the answer names it with and its machine, each only where it
 * is shaped as a name, as a sprout's are.
 */
function spawnedIn(input: unknown, details: unknown): StartedWhere | undefined {
	const began = spawnStarted(input, details);
	if (began === undefined) return undefined;
	const { id, machine } = began;
	return {
		by: "spawn",
		...(machine !== undefined && shapedAsName(machine) ? { machine } : {}),
		...(shapedAsName(id) ? { held: id } : {}),
	};
}

/**
 * Tell this session the signs that its work has outgrown it, in the
 * answers to its `standing` calls, and keep each cell it starts.
 * `places` are the ones its reading counts from.
 */
export function tellOutgrown(pi: ExtensionAPI, places: ReadingPlaces): void {
	/** The telling given since this pi started, which its log may not hold. */
	let toldHere: OutgrownLine | undefined;
	/** The session this was last asked of, whose branch a roll carries from. */
	let seen: ExtensionContext | undefined;

	/** Add `data` to the session's log, where it can be. */
	const logs = (customType: string, data: unknown): void => {
		try {
			pi.appendEntry(customType, data);
		} catch {
			// The machine's record holds what a measure reads; only a
			// session started again would count without this entry.
		}
	};

	/**
	 * What the session's log holds, with what it was told since it
	 * started: only where that telling was this session's, since one
	 * loaded extension can go on to another session.
	 */
	const loggedFor = (ctx: ExtensionContext, session: string): Logged => {
		seen = ctx;
		carriesOn(ctx);
		const logged = loggedIn(ctx.sessionManager.getBranch(), session);
		const here = toldHere?.session === session ? toldHere : undefined;
		return { ...logged, told: here ?? logged.told };
	};

	/**
	 * Say, once, that this session carried on from the roll its log
	 * holds, where that roll carried ids and no session has said so:
	 * as the session starts, and before its log is next read, since a
	 * fork made of this log later must find another's id there.
	 */
	function carriesOn(ctx: ExtensionContext): void {
		try {
			const branch = ctx.sessionManager.getBranch();
			if (carriedIn(branch).sessions.length === 0) return;
			if (carriedOnIn(branch) !== undefined) return;
			logs(OWN_ROLL_ENTRY, { session: ctx.sessionManager.getSessionId() });
		} catch {
			// A branch that can't be read says nothing of a roll: the
			// session counts what is under its own id.
		}
	}

	pi.on("session_start", async (_event, ctx) => {
		seen = ctx;
		carriesOn(ctx);
	});

	pi.on("session_compact", async (event, ctx) => {
		seen = ctx;
		const id = event.compactionEntry?.id;
		if (typeof id === "string") logs(OWN_COMPACTION_ENTRY, { id });
	});

	// A log about to roll over names the ids this session has had and
	// its day's compactions, read from the branch as the roll finds it.
	const unlistenCarry = pi.events?.on(ROLLOVER_CARRY, (data: unknown) => {
		if (!seen || !isRecord(data) || !isRecord(data.carried)) return;
		carriesOn(seen);
		try {
			const sessions = seen.sessionManager;
			const carried = carriedFrom(
				loggedIn(sessions.getBranch(), sessions.getSessionId()),
				Date.now(),
			);
			if (carried !== undefined) data.carried[CARRY_NAME] = carried;
		} catch {
			// A branch that can't be read now carries nothing, and the fresh
			// log counts what it holds itself: the roll goes on.
		}
	});
	pi.on("session_shutdown", async () => {
		unlistenCarry?.();
	});

	/** The telling a `standing` call's answer ends with at `now`, or none. */
	const tellingFor = async (
		ctx: ExtensionContext,
		now: number,
	): Promise<string | undefined> => {
		let told: OutgrownTold | undefined;
		try {
			const session = ctx.sessionManager.getSessionId();
			told = await outgrownAtStanding(
				places,
				pi.events,
				session,
				loggedFor(ctx, session),
				now,
			);
		} catch {
			// A record that can't be counted tells nothing; the call is
			// answered all the same.
			return undefined;
		}
		if (told === undefined) return undefined;
		toldHere = told.line;
		logs(OUTGROWN_ENTRY, told.line);
		sayOutgrownTold(pi.events, {
			session: told.line.session,
			toldAt: told.line.at,
			signs: told.line.signs,
		});
		return told.said;
	};

	/** Keep the cell a start's answer says began `where`, at `now`. */
	const keepStart = (
		ctx: ExtensionContext,
		where: StartedWhere | undefined,
		now: number,
	): void => {
		if (where === undefined) return;
		const session = ctx.sessionManager.getSessionId();
		const mesh = askOwnOnMesh(pi.events, session);
		if (mesh === undefined) return;
		const line = splitLine(
			{ session, cell: mesh.cell, at: now },
			loggedFor(ctx, session).told,
			where,
		);
		// What the session is told it started is what the record holds.
		if (line === undefined || !keepOutgrown(outgrownRecord(places), line)) {
			return;
		}
		logs(OWN_SPLIT_ENTRY, line);
	};

	pi.on("tool_result", async (event, ctx) => {
		if (event.isError || !pi.events) return undefined;
		if (event.toolName === SPROUT_TOOL) {
			keepStart(ctx, startedIn(event.details), Date.now());
			return undefined;
		}
		// A session is inoculated onto a hypha by the hypha tool, under
		// its name or the one it had.
		if (isHyphaTool(event.toolName)) {
			keepStart(ctx, spawnedIn(event.input, event.details), Date.now());
			return undefined;
		}
		// A call a script made answers the script, which is no place to
		// tell a session anything.
		if (event.toolName !== STANDING_TOOL || event.parentToolCallId) {
			return undefined;
		}
		const said = await tellingFor(ctx, Date.now());
		if (said === undefined) return undefined;
		return { content: [...event.content, { type: "text", text: said }] };
	});
}
