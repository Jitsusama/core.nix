/**
 * The time a session names, as it parks, to be woken at, and the wake
 * it is given then.
 *
 * A session quiet past the stretch its mission sets is told so by its
 * own process (own-flow.ts). A parked session has no process, and
 * since idle sessions park within the half hour nearly every starving
 * one is parked long before its stretch runs out: on 16 December 2026
 * no cell on the person's desktop had been told, a day after the
 * telling merged. So a session that parks with nothing holding it
 * keeps a will: the time its quiet will have run its stretch. Once
 * that time has come, the look of any session awake on the machine
 * asks the parked one's holder to wake it, as a sender's message
 * would, and its own look then reads its flow and tells it. The time
 * is the cell's own, read from its own record; whoever wakes it only
 * carries it out, judges nothing and ends nothing.
 *
 * A wake is a process started and, most often, a turn on a context no
 * cache holds, so a machine gives few: one a pace, shared with the
 * tellings (own-flow.ts's turn), the one whose time came first, and
 * no more in a UTC day than {@link MOST_TIMED_WAKES_A_DAY}. Each is a line
 * of the machine's fallow record, which a measure counts beside what a
 * wake cost.
 *
 * A will is void once its session starts for any reason, which drops
 * it, so a session is woken at its time once and never after
 * something else woke it. A seat in a room names no file to be woken
 * by, since its node wakes its hold itself: its will is kept all the
 * same, as `wakes_at`, for that node to read.
 *
 * A boot ends every park: the holder that would wake the session is
 * gone with the machine, so no look can carry its will out, and the
 * session comes back only as restore or its host starts it. Until 18
 * December 2026 the will was dropped a day past its time, since its
 * session read as not parked, and the wake it named never came. So a
 * will names the boot it was kept in; it is kept while restore still
 * offers its session back; and the session's first start in a later
 * boot, once its time has come, is read as that wake, late, and says
 * by how much ({@link takeWoken}, {@link lateSaid}).
 */

import {
	mkdirSync,
	readdirSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { machineBooted } from "../internal/machine/booted.ts";
import { isRecord } from "../internal/record.ts";
import { type JudgedBy, madeIn } from "../internal/session/park-marker.ts";
import { writeWhole } from "../internal/write-whole.ts";
import { count } from "../ui/count.ts";
import { broughtWork, flowFile, keepFlow, takeTurn } from "./own-flow.ts";

/** Why a session woken at the time it named was woken. */
export const ITS_TIME = "its-time";

/**
 * The least a session rests parked before it is woken at its time: a
 * park just made gave its memory back a moment ago.
 */
export const NO_SOONER_MS = 60 * 60_000;

/**
 * How long past its time a will is kept whose session is not parked
 * and that restore offers back no more: a session awake drops its
 * own, so one still there a day on is of a session that is gone.
 */
export const WILL_KEPT_MS = 24 * 60 * 60_000;

/**
 * How long after a wake at its time a session's start counts as that
 * wake's: a start takes seconds, and minutes on a loaded machine.
 */
export const WOKEN_WITHIN_MS = 10 * 60_000;

/**
 * The most sessions a machine wakes at their time in one UTC day.
 * Each is most often a turn on a whole context no cache holds, so the
 * first day after hundreds parked is not all of them at once.
 */
export const MOST_TIMED_WAKES_A_DAY = 24;

/** What a session keeps as it parks: when to wake it, and why then. */
export interface Will {
	readonly session: string;
	/** The address it signs with. */
	readonly cell: string;
	/** When what last flowed to it was written, in milliseconds. */
	readonly since: number;
	/** When its quiet will have run its stretch, as an ISO time. */
	readonly wakes_at: string;
	/**
	 * The boot it was kept in, by the machine's token for it. None in a
	 * will kept before wills named one, or while the token couldn't be
	 * read: its file's time says then which boot it was.
	 */
	readonly boot?: string;
}

/** A wake at its time that came late, a boot having passed over it. */
export interface LateWake {
	/** The time the session named, as an ISO time. */
	readonly wakesAt: string;
	/** How long after that time it started, in milliseconds. */
	readonly byMs: number;
}

/** A start that is a wake at the time the session named. */
export interface Woken {
	/** Set where a boot passed over the time, and the start came after. */
	readonly late?: LateWake;
}

/** The line of the fallow record a wake at its time is kept as. */
export interface WakeLine {
	readonly kind: "wake";
	readonly session: string;
	readonly cell: string;
	readonly at: string;
	readonly why: typeof ITS_TIME;
	readonly wakes_at: string;
	readonly parked_at: string;
}

/** What a look needs of parking, so this file reads no marker itself. */
export interface ParkDoor {
	/** What the marker of `session` says, or nothing while it isn't parked. */
	parked(
		session: string,
	): { readonly parkedAt: string; readonly wake: string } | undefined;
	/** Ask its holder to wake it, saying why; whether it was asked. */
	wake(session: string, why: string): boolean;
	/**
	 * Whether restore still offers `session` back: a boot ended its
	 * park, and it has not started since. Left out, none is.
	 */
	offered?(session: string): boolean;
}

/** A name a session's files may be kept under. */
const SESSION = /^[A-Za-z0-9][A-Za-z0-9_-]{0,127}$/u;

const WILL = ".json";
const WOKEN = ".woken";

/** The folder of `dir` the wills are kept in. */
const willsIn = (dir: string) => join(dir, "wakes");

/** The file of `session` ending `ending`, or none for no session's name. */
function fileOf(
	dir: string,
	session: string,
	ending: string,
): string | undefined {
	return SESSION.test(session)
		? join(willsIn(dir), `${session}${ending}`)
		: undefined;
}

/** Keep `will` in `dir` for whoever looks once its time has come; whether it was kept. */
export function keepWill(dir: string, will: Will): boolean {
	const file = fileOf(dir, will.session, WILL);
	if (file === undefined) return false;
	try {
		writeWhole(file, `${JSON.stringify(will)}\n`);
		return true;
	} catch {
		// A folder that can't be written keeps no will, and the session
		// rests until something else wakes it, as it did before.
		return false;
	}
}

/** The will `session` kept in `dir`, or nothing where none reads whole. */
export function willOf(dir: string, session: string): Will | undefined {
	const file = fileOf(dir, session, WILL);
	if (file === undefined) return undefined;
	let kept: unknown;
	try {
		kept = JSON.parse(readFileSync(file, "utf8"));
	} catch {
		// None kept, or a torn file: no time was named.
		return undefined;
	}
	if (!isRecord(kept) || kept.session !== session) return undefined;
	const { cell, since, wakes_at, boot } = kept;
	if (typeof cell !== "string" || typeof since !== "number") return undefined;
	if (typeof wakes_at !== "string" || Number.isNaN(Date.parse(wakes_at))) {
		return undefined;
	}
	return {
		session,
		cell,
		since,
		wakes_at,
		...(typeof boot === "string" && boot !== "" ? { boot } : {}),
	};
}

/** Let go the will `session` kept in `dir`, as it does once it starts. */
export function dropWill(dir: string, session: string): void {
	const file = fileOf(dir, session, WILL);
	if (file !== undefined) rmSync(file, { force: true });
}

/**
 * The wake at its time that `session` starts on at `now`, or nothing
 * where its start is no such wake; asked once: the note of that wake
 * is taken as it is read, so no start after it reads as one. Where
 * its node wakes it (`byNode`, on a worker machine) no note is
 * written here, and the holder says nothing of why it starts a
 * program: there a start at or after the time its own will names is
 * read as that wake, and the will is spent. A start something else
 * made after that time reads so too, and what it brought is read as
 * flow since the wake.
 *
 * A start in a later boot than its will was kept in, at or after the
 * time the will names, is that wake too, on any machine, and `late`:
 * the boot ended its park and no look could wake it, so whatever
 * starts it first, as restore does, carries the will out. The will is
 * spent by it, so it is made once. Which boot the will was kept in is
 * judged `by` this boot as a park's marker is: by the token it names,
 * or, naming none, by its file's time against the boot's.
 */
export function takeWoken(
	dir: string,
	session: string,
	now: number,
	byNode = false,
	by: JudgedBy = machineBooted,
): Woken | undefined {
	if (noted(dir, session, now)) return {};
	const will = willOf(dir, session);
	if (will === undefined) return undefined;
	const time = Date.parse(will.wakes_at);
	if (time > now) return undefined;
	const passed = passedOver(dir, session, by);
	if (!passed && !byNode) return undefined;
	dropWill(dir, session);
	return passed ? { late: { wakesAt: will.wakes_at, byMs: now - time } } : {};
}

/** Whether the will `session` kept in `dir` was kept in a boot before this one. */
function passedOver(dir: string, session: string, by: JudgedBy): boolean {
	const file = fileOf(dir, session, WILL);
	if (file === undefined) return false;
	try {
		return madeIn(file, by) === "another";
	} catch {
		// A will that can't be looked at is judged by no boot.
		return false;
	}
}

const MINUTE_MS = 60_000;
const HOUR_MS = 60 * MINUTE_MS;
const DAY_MS = 24 * HOUR_MS;

/** A stretch of time in its two largest whole parts, as a person says it. */
function stretchSaid(ms: number): string {
	if (ms < MINUTE_MS) return "under a minute";
	if (ms < HOUR_MS) return count(Math.floor(ms / MINUTE_MS), "minute");
	const days = Math.floor(ms / DAY_MS);
	const hours = Math.floor((ms % DAY_MS) / HOUR_MS);
	return [
		...(days > 0 ? [count(days, "day")] : []),
		...(hours > 0 ? [count(hours, "hour")] : []),
	].join(" ");
}

/**
 * What a session is told, beside its flow reading, of a wake that
 * came `late`: when it was due, by how much it is late and why, so it
 * doesn't take the machine's stop for a quiet of its own.
 */
export function lateSaid(late: LateWake): string {
	return `This reading was due at ${late.wakesAt}, the time this session named as it parked, and comes ${stretchSaid(late.byMs)} late: the machine stopped before then, and this is the session's first start since. The quiet counted above holds that stop.`;
}

/** Whether a note of a wake at its time stood for `session`; taken. */
function noted(dir: string, session: string, now: number): boolean {
	const file = fileOf(dir, session, WOKEN);
	if (file === undefined) return false;
	let at: number;
	try {
		at = Number(readFileSync(file, "utf8"));
	} catch {
		// No note is no wake at its time.
		return false;
	}
	rmSync(file, { force: true });
	return Number.isFinite(at) && now - at >= 0 && now - at < WOKEN_WITHIN_MS;
}

/** Whether `entry` was written to a session from outside it. */
function cameFromOutside(
	entry: Record<string, unknown>,
	own: readonly string[],
): boolean {
	if (entry.type === "message") {
		return isRecord(entry.message) && entry.message.role === "user";
	}
	if (entry.type !== "custom_message" || !broughtWork(entry, own)) return false;
	if (entry.customType !== "mesh") return true;
	// The mesh's own note that news waited names no message.
	const details = entry.details;
	return (
		isRecord(details) &&
		Array.isArray(details.messages) &&
		details.messages.length > 0
	);
}

/**
 * The `entries` a session woken at `wokenAt` to read its flow is
 * read on, going by `own` addresses: those written before the wake,
 * where nothing was written to it from outside since. A wake hands
 * over the news that waited while it was parked and the mesh has it
 * read them, and that turn of its own would read as flow, so the wake
 * would tell it nothing. A person's line, a word put to it or a job's
 * result since the wake is flow, and the whole log is read.
 */
export function readAtWake(
	entries: readonly unknown[],
	wokenAt: number,
	own: readonly string[],
): readonly unknown[] {
	const since = (entry: unknown): entry is Record<string, unknown> =>
		isRecord(entry) &&
		typeof entry.timestamp === "string" &&
		Date.parse(entry.timestamp) >= wokenAt;
	const reached = entries.some(
		(entry) => since(entry) && cameFromOutside(entry, own),
	);
	return reached ? entries : entries.filter((entry) => !since(entry));
}

/** How many wakes at their time the day of `at` already holds in `dir`. */
function wokenThatDay(dir: string, at: string): number {
	try {
		return readFileSync(flowFile(dir, at), "utf8")
			.split("\n")
			.filter((line) => line.includes('"kind":"wake"')).length;
	} catch {
		// No file yet is a day with none.
		return 0;
	}
}

/** The sessions that kept a will in `dir`. */
function willed(dir: string): string[] {
	try {
		return readdirSync(willsIn(dir))
			.filter((name) => name.endsWith(WILL))
			.map((name) => name.slice(0, -WILL.length));
	} catch {
		// No folder is no will kept.
		return [];
	}
}

/**
 * Wake, at `now`, the parked session whose time in `dir` came first,
 * through `door`; answers the line it was kept as, or nothing where
 * none was woken. None is woken whose time has not come, that is not
 * parked, that parked within {@link NO_SOONER_MS}, or whose seat
 * names no file to wake it by; and none where the pace's turn is
 * taken or the day has had its most. A will a day past its time whose
 * session is not parked is let go, unless restore still offers the
 * session back: a boot ended its park, and its first start after is
 * the wake ({@link takeWoken}).
 */
export function wakeDue(
	dir: string,
	now: number,
	door: ParkDoor,
): WakeLine | undefined {
	let first: { will: Will; time: number; parkedAt: string } | undefined;
	for (const session of willed(dir)) {
		const will = willOf(dir, session);
		if (will === undefined) continue;
		const time = Date.parse(will.wakes_at);
		if (time > now) continue;
		const parked = door.parked(session);
		if (parked === undefined) {
			if (now - time > WILL_KEPT_MS && !door.offered?.(session)) {
				dropWill(dir, session);
			}
			continue;
		}
		const rested = now - Date.parse(parked.parkedAt);
		if (parked.wake === "" || !(rested >= NO_SOONER_MS)) continue;
		if (first === undefined || time < first.time) {
			first = { will, time, parkedAt: parked.parkedAt };
		}
	}
	if (first === undefined) return undefined;
	const at = new Date(now).toISOString();
	if (wokenThatDay(dir, at) >= MOST_TIMED_WAKES_A_DAY) return undefined;
	if (!takeTurn(dir, now)) return undefined;
	const { will } = first;
	const note = fileOf(dir, will.session, WOKEN);
	if (note === undefined) return undefined;
	try {
		mkdirSync(willsIn(dir), { recursive: true });
		writeFileSync(note, `${now}\n`);
		if (!door.wake(will.session, ITS_TIME)) throw new Error("not asked");
	} catch {
		// Unwoken, it keeps its will, and a later look asks again.
		rmSync(note, { force: true });
		return undefined;
	}
	dropWill(dir, will.session);
	const line: WakeLine = {
		kind: "wake",
		session: will.session,
		cell: will.cell,
		at,
		why: ITS_TIME,
		wakes_at: will.wakes_at,
		parked_at: first.parkedAt,
	};
	keepFlow(dir, line);
	return line;
}
