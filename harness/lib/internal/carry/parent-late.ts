/**
 * The parent of a rolled log that landed after its session started:
 * laid by `pi-carry lays`, which the session's own pi asks as it
 * starts the session and as a run begins.
 *
 * A session leaves with its log rolled, and its whole log follows
 * as its parent, waited for by nothing (log-rolled.ts, crossing.ts).
 * A parent that has landed by the time the arrival places the log
 * is laid by the arrival (parent-laid.ts). Between machines no pace
 * holds apart it lands a moment after, and from a machine whose
 * node paces what it sends, minutes after; the arrival's record
 * then names it and says of no laying. So the session's pi looks,
 * as it starts the session here and as each run of it
 * begins: where its newest arrival here names a parent it hasn't
 * laid, and that parent now stands beside its done file with the
 * bytes the done file gives it, it asks `pi-carry lays` for the
 * session. No run is held for it and no run is told: until it is
 * laid, `session_recall` says the whole log has yet to land
 * (../logs/parent-awaited.ts), and after, it reads it.
 *
 * `pi-carry lays` reads the record and the done file afresh, lays
 * the parent whole or not at all, and writes the record anew: with
 * `parentLaid`, a time, where it was laid, or `parentTried` where
 * it was read and didn't hold up. On a room the same goes home by
 * the node's outbox, as a scratch's late laying does and under the
 * same mark of a word still owed (scratch-late.ts), so a word home
 * that failed is said again at the next asking. Whoever let the
 * machine it left go reads `parentLaid` there: until it says a
 * time, that machine holds the only whole log.
 *
 * What a record's word of a parent is held to before anything is
 * read or written by it: the done file beside it still names that
 * parent for this session and hypha, by its name, bytes and sum,
 * and its place is a log's of this session in pi's store
 * (parent-laid.ts's `placeHolds`).
 *
 * One pi asks one laying at a time ({@link oneAtATime}): a
 * scratch's late laying and a parent's each write the arrival's
 * record anew from what they read, so two at once would each write
 * over the other's word.
 *
 * What it doesn't do: look between a session's start and its next
 * run, so a parent that lands after the start of a session that
 * takes no run lies unlaid, and the machine it left held, until
 * that run; ask again by itself for one that was read and
 * didn't hold up, which `pi-carry lays --session ID` by hand does;
 * or keep two pis of one session from asking at once, where the
 * second lays the same bytes over the first's.
 */

import { lstatSync } from "node:fs";
import { join } from "node:path";
import { sessionsDir } from "../paths.ts";
import { isRecord } from "../record.ts";
import { newestArrival } from "./arrival-from.ts";
import { sayArrivalHome } from "./arrival-home.ts";
import { type ArrivalRecord, recordArrival } from "./arrival-record.ts";
import { doneOf } from "./handover.ts";
import { parentNamedIn } from "./log-rolled.ts";
import { messageOf } from "./message.ts";
import {
	cameAs,
	layParent,
	type ParentRecorded,
	placeHolds,
} from "./parent-laid.ts";

/** An arrival's parent that hasn't been laid, still waited on. */
export interface ParentAwaited {
	/** The hypha's scratch here, which the arrival's record lies in. */
	readonly scratch: string;
	/** The handover folder the parent lands in, beside its done file. */
	readonly dir: string;
	readonly parent: ParentRecorded;
	/** The arrival's record as it was read. */
	readonly record: Readonly<Record<string, unknown>>;
}

/** What a late laying of a parent did. */
export interface ParentLate {
	readonly laid: boolean;
	readonly bytes: number;
	/** Why the record wasn't written anew, or the same wasn't said home. */
	readonly unsaid: readonly string[];
}

/** A session's id, as a carry names one. */
const SESSION_ID = /^[A-Za-z0-9_][A-Za-z0-9._-]*$/;

/** What a late laying writes of itself in an arrival's record. */
const OF_LATE = ["parentLaid", "parentTried", "scratchOwed"];

/**
 * The parent `session`'s newest arrival here, under one of
 * `workspaces`, names and hasn't laid, or nothing: where it didn't
 * come whole, its record holds no lines to write anew, names no
 * parent or says one was laid; where the done file beside it no
 * longer names that parent for this session and the hypha the record
 * lies under; or where the place it names is no log's of this
 * session in pi's store `sessions`.
 */
export function awaitsParent(
	workspaces: string,
	session: string,
	now: number = Date.now(),
	sessions: string = sessionsDir(),
): ParentAwaited | undefined {
	const newest = newestArrival(session, workspaces, now);
	if (newest === undefined) return undefined;
	const { under, from, record } = newest;
	if (record.whole !== true || !Array.isArray(record.said)) return undefined;
	if (!isRecord(record.parent) || record.parentLaid !== undefined) {
		return undefined;
	}
	const done = doneOf(workspaces, under, from, session);
	if (done === undefined) return undefined;
	const { dir, handover } = done;
	const named = parentNamedIn(handover);
	const { file, bytes, sha256, place } = record.parent;
	if (
		named === undefined ||
		named.file !== file ||
		named.bytes !== bytes ||
		named.sha256 !== sha256 ||
		!placeHolds(place, session, sessions)
	) {
		return undefined;
	}
	const scratch = join(workspaces, under);
	return { scratch, dir, parent: { ...named, place }, record };
}

/** Whether the parent `awaited` names has landed, by the bytes its done file gives it. */
export function parentLanded(awaited: ParentAwaited): boolean {
	try {
		const stood = lstatSync(join(awaited.dir, awaited.parent.file));
		return stood.isFile() && stood.size === awaited.parent.bytes;
	} catch {
		// Not there yet, or not to be looked at: either way not landed.
		return false;
	}
}

/**
 * Lays the parent `session`'s newest arrival under `workspaces`
 * names and hasn't laid, once it has landed; nothing where it names
 * none or that one hasn't. Laid or not, the arrival's record is
 * written anew with what the laying said, and on a `room` the same
 * is said home; what of that couldn't be done is answered and fails
 * nothing.
 */
export async function parentLays(at: {
	readonly workspaces: string;
	readonly session: string;
	readonly now: number;
	readonly room: boolean;
	readonly sessions?: string;
}): Promise<ParentLate | undefined> {
	const { workspaces, session, now, room } = at;
	const awaited = awaitsParent(workspaces, session, now, at.sessions);
	if (awaited === undefined || !parentLanded(awaited)) return undefined;
	const { scratch, parent } = awaited;
	const laying = await layParent(awaited.dir, session, parent);
	if (!laying.laid && !laying.landed) return undefined;
	const rest = Object.fromEntries(
		Object.entries(awaited.record).filter(([name]) => !OF_LATE.includes(name)),
	);
	// As it was read, but for the parent: what else it says, and what
	// a later harness wrote there, is the arrival's still.
	const anew = {
		...rest,
		...cameAs(parent, laying, now),
	} as unknown as ArrivalRecord;
	const late = { laid: laying.laid, bytes: parent.bytes };
	try {
		recordArrival(scratch, session, room ? owing(anew) : anew);
	} catch (error) {
		return {
			...late,
			unsaid: [
				`Its arrival's record doesn't say its whole log was laid, since it couldn't be written anew: ${messageOf(error)}`,
			],
		};
	}
	if (!room) return { ...late, unsaid: [] };
	try {
		sayArrivalHome(scratch, session, anew, []);
	} catch (error) {
		return {
			...late,
			unsaid: [
				`The machine it left hasn't been told its whole log was laid, since the same couldn't be said home: ${messageOf(error)}`,
			],
		};
	}
	try {
		recordArrival(scratch, session, anew);
	} catch {
		// Its mark stays, so the next asking says the same home again.
	}
	return { ...late, unsaid: [] };
}

/** `record` with the mark of a word home still owed (scratch-late.ts). */
const owing = (record: ArrivalRecord): ArrivalRecord => ({
	...record,
	scratchOwed: true,
});

/**
 * What `pi-carry lays` does of a parent for the session the flags
 * `values` name, before it looks to a scratch: lays one that has
 * landed and says so in a line, answering what couldn't be written
 * or said home, each to be said aside. Nothing where the asking
 * names no session, which its caller refuses.
 */
export async function parentLaysAsked(
	values: Readonly<Record<string, string | undefined>>,
	at: { readonly workspaces: string; readonly room: boolean },
): Promise<readonly string[]> {
	const { session } = values;
	if (session === undefined || !SESSION_ID.test(session)) return [];
	const late = await parentLays({ ...at, session, now: Date.now() });
	if (late === undefined) return [];
	const { laid, bytes } = late;
	process.stdout.write(
		`${JSON.stringify({ kind: "parent", session, laid, bytes })}\n`,
	);
	return late.unsaid;
}

/** How a pi asks this machine's `pi-carry` to lay what has landed for a session. */
export type Lays = (session: string, withinMs?: number) => Promise<void>;

/**
 * `lays`, asked one at a time: each asking begins once the one
 * before it has ended, however that ended.
 */
export function oneAtATime(lays: Lays): Lays {
	let last: Promise<void> = Promise.resolve();
	return (session, withinMs) => {
		const asked = last.then(() => lays(session, withinMs));
		// How one asking ended is its asker's to hear: the next only waits
		// for it to end.
		last = asked.catch(() => {});
		return asked;
	};
}

/**
 * One pi's look for its sessions' late parents: each time it is
 * called for `session`, as the pi starts it and as a run of it
 * begins, asks `lays` for it where its newest arrival names a
 * parent it hasn't laid and that one has landed, once for each
 * session the pi runs. The arrival's record is read once for each
 * session; the parent is looked for at each call until it is
 * asked for. Nothing here holds or fails a start or a run.
 */
export function lateParents(at: {
	readonly workspaces: () => string;
	readonly now: () => number;
	readonly lays: Lays;
	readonly sessions?: string;
}): (session: string) => void {
	let looked: string | undefined;
	let awaited: ParentAwaited | undefined;
	return (session) => {
		try {
			if (looked !== session) {
				looked = session;
				awaited = awaitsParent(at.workspaces(), session, at.now(), at.sessions);
			}
			if (awaited === undefined || !parentLanded(awaited)) return;
			awaited = undefined;
			// A laying that failed wrote why in the arrival's record, and a
			// run isn't failed for it.
			void at.lays(session).catch(() => {});
		} catch {
			// A parent that can't be looked for is no reason to fail a run:
			// the record says what it said, and this pi looks no more.
			awaited = undefined;
		}
	};
}
