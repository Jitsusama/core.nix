/**
 * The archive of a scratch that landed after its arrival came on
 * without it, laid by the session's own pi.
 *
 * An arrival that lacks only its scratch's archive waits a minute,
 * or as long as the pace of its other files gives it, then starts
 * its session without, told the size it lacks (crossing.ts). A slow
 * share brings the archive minutes later, and nothing looked for it
 * after: the session worked on without its notes and labs, and its
 * arrival's record said for good that its scratch wasn't laid, which
 * keeps the machine it left from being stopped, since whoever would
 * stop it reads that record.
 *
 * So the session's pi looks, as a run of it begins: where its newest
 * arrival here came whole but for an archive that wasn't there, and
 * the done file beside it still names that archive for this session
 * and this hypha, the archive is laid once it has landed, by the
 * laying the arrival would have run (scratch-laid.ts). The arrival's
 * record is then written anew with what that laying said, the same
 * goes home by the node's outbox on a room, as the arrival's own word
 * did (arrival-home.ts), and the session is told in the run that
 * begins.
 *
 * It is read once. One that doesn't hold up is recorded with its own
 * why, which is no longer that it isn't there, so nothing tries it
 * again; one laid in part stays as far as it was laid.
 *
 * The record, the done file and the archive all lie in a hypha's
 * scratch, where a fenced command can write. This adds no reach to
 * that: what is laid is laid into the same scratch, through no link
 * and within the laying's bounds, and a record a command could write
 * to start it, it could as well write to say the scratch was laid.
 *
 * What it doesn't do: look while the session takes no run, so an
 * idle session's archive lies unlaid, and its machine unstopped,
 * until its next run; lay for a session whose pi runs a harness from
 * before this; tell a landed archive from one a share is still
 * writing where its done file gives it no size; or lay one for an
 * arrival that wasn't the session's newest here.
 */

import { lstatSync } from "node:fs";
import { join } from "node:path";
import { count as counted } from "../../ui/count.ts";
import { isRecord } from "../record.ts";
import { newestArrival } from "./arrival-from.ts";
import { sayArrivalHome } from "./arrival-home.ts";
import {
	type ArrivalRecord,
	arrivalRecordOf,
	recordArrival,
} from "./arrival-record.ts";
import {
	doneFileOf,
	type Handover,
	handoverOf,
	readHandover,
	sizeIn,
} from "./handover.ts";
import { messageOf } from "./message.ts";
import {
	ARCHIVE_ABSENT,
	archiveNamedIn,
	layScratch,
	type ScratchLaid,
	withPacked,
} from "./scratch-laid.ts";
import { scratchArchiveOf } from "./scratch-packed.ts";
import { scratchLacks, scratchLacksSaid } from "./scratch-told.ts";

/** What a note of a scratch laid late is typed as in a session's log. */
export const LAID_LATE_TOLD = "carry-scratch-laid-late";

/** An arrival that came on without its scratch's archive, still waited on. */
export interface Awaited {
	/** The hypha's scratch here, which the archive is laid into. */
	readonly scratch: string;
	/** The machine the session came from. */
	readonly from: string;
	/** Where the archive lands, beside its done file. */
	readonly archive: string;
	/** The bytes its done file gives it, where it says. */
	readonly bytes?: number;
	readonly handover: Handover;
	/** The arrival's record as it was read. */
	readonly record: Readonly<Record<string, unknown>>;
}

/** An archive that landed late, read. */
export interface LaidLate {
	readonly laid: ScratchLaid;
	/** Where the arrival's record was written anew, or nothing where it wasn't. */
	readonly record?: string;
	/** Why the record wasn't written anew, or the same wasn't said home. */
	readonly unsaid: readonly string[];
}

/** Whether `scratch`, as a record says one, lacks only an archive that wasn't there. */
function lacksAbsent(scratch: unknown, archive: string): boolean {
	if (!isRecord(scratch) || scratch.laid !== false) return false;
	if (!Array.isArray(scratch.stayed)) return false;
	return scratch.stayed.some(
		(one: unknown) =>
			isRecord(one) &&
			one.path === archive &&
			typeof one.why === "string" &&
			one.why.startsWith(ARCHIVE_ABSENT),
	);
}

/**
 * The archive `session`'s newest arrival here still waits on, by its
 * record under one of `workspaces` and the done file beside it, or
 * nothing: where that arrival didn't come whole, lacked no archive
 * or lacked it for another reason, or its done file no longer names
 * the archive for this session and the hypha its record lies under.
 */
export function awaitsArchive(
	workspaces: string,
	session: string,
	now: number = Date.now(),
): Awaited | undefined {
	const newest = newestArrival(session, workspaces, now);
	if (newest === undefined) return undefined;
	const { under, from, record } = newest;
	const name = scratchArchiveOf(session);
	if (record.whole !== true || !lacksAbsent(record.scratch, name)) {
		return undefined;
	}
	const dir = handoverOf(workspaces, under, from);
	const handover = readHandover(doneFileOf(dir, session));
	if (handover?.session !== session || handover.quest !== under) {
		return undefined;
	}
	if (archiveNamedIn(handover) !== name) return undefined;
	const bytes = sizeIn(handover, name);
	return {
		scratch: join(workspaces, under),
		from,
		archive: join(dir, name),
		...(bytes === undefined ? {} : { bytes }),
		handover,
		record,
	};
}

/** Whether the archive `awaited` names has landed, as far as can be told. */
function landed(awaited: Awaited): boolean {
	try {
		const stood = lstatSync(awaited.archive);
		return awaited.bytes === undefined || stood.size >= awaited.bytes;
	} catch {
		// Not there yet, or not to be looked at: either way not landed.
		return false;
	}
}

/**
 * Lays the archive `awaited` names for `session`, once it has landed:
 * nothing while it hasn't, by the size its done file gives it where
 * it gives one. Laid or not, the arrival's record is written anew
 * with what the laying said and, on a `room`, the same is said home;
 * what of that couldn't be done is answered and fails nothing, and
 * nothing is said home that the record here doesn't bear out.
 */
export function layLanded(
	awaited: Awaited,
	session: string,
	at: { readonly now: number; readonly room: boolean },
): LaidLate | undefined {
	if (!landed(awaited)) return undefined;
	const laid = withPacked(
		layScratch({
			archive: awaited.archive,
			scratch: awaited.scratch,
			now: at.now,
		}),
		awaited.handover,
	);
	// As it was read, but for the scratch: what else it says, and what
	// a later harness wrote there, is the arrival's still.
	const anew = {
		...awaited.record,
		scratch: laid,
		scratchLate: new Date(at.now).toISOString(),
	} as unknown as ArrivalRecord;
	try {
		recordArrival(awaited.scratch, session, anew);
	} catch (error) {
		return {
			laid,
			unsaid: [
				`Its arrival's record still says the archive wasn't laid, since it couldn't be written anew: ${messageOf(error)}`,
			],
		};
	}
	const record = arrivalRecordOf(awaited.scratch, session);
	if (!at.room) return { laid, record, unsaid: [] };
	try {
		sayArrivalHome(awaited.scratch, session, anew, []);
		return { laid, record, unsaid: [] };
	} catch (error) {
		return {
			laid,
			record,
			unsaid: [
				`The machine it left still reads that the archive wasn't laid, since the same couldn't be said home: ${messageOf(error)}`,
			],
		};
	}
}

/**
 * One pi's look for its sessions' late archives: answers, as a run of
 * `session` begins, what that run is told, or nothing. The arrival's
 * record is read once for each session the pi runs, and the archive
 * looked for at each run until it is read; nothing here fails a run.
 */
export function lateArchives(at: {
	readonly workspaces: () => string;
	readonly now: () => number;
	readonly room: () => boolean;
}): (session: string) => string | undefined {
	let looked: string | undefined;
	let awaited: Awaited | undefined;
	return (session) => {
		try {
			if (looked !== session) {
				looked = session;
				awaited = awaitsArchive(at.workspaces(), session, at.now());
			}
			if (awaited === undefined) return undefined;
			const late = layLanded(awaited, session, {
				now: at.now(),
				room: at.room(),
			});
			if (late === undefined) return undefined;
			const said = laidLateSaid(session, awaited, late);
			awaited = undefined;
			return said;
		} catch {
			// A scratch that can't be looked for is no reason to fail a run:
			// the record still says it wasn't laid, and this pi looks no more.
			awaited = undefined;
			return undefined;
		}
	};
}

/**
 * What `session` is told of the archive `awaited` named, now read as
 * `late` says: what was laid, or what it still lacks and where that
 * is, as its arrival would have told it (scratch-told.ts), and what
 * of the record or the word home couldn't be written.
 */
export function laidLateSaid(
	session: string,
	awaited: Awaited,
	late: LaidLate,
): string {
	const { laid, record, unsaid } = late;
	const opening =
		"The archive of this session's hypha's scratch landed on this machine after the session started here";
	const parts = scratchLacks(laid)
		? [
				`${opening}, and was read now.`,
				scratchLacksSaid(session, laid, awaited.from, record),
			]
		: [
				`${opening}, and is laid now: ${counted(laid.files, "file")}, ${counted(laid.bytes, "byte")}. What the session kept there and found missing since is in place.`,
				...(record === undefined
					? []
					: [`Its arrival's record says so now, ${JSON.stringify(record)}.`]),
			];
	return [...parts, ...unsaid].join(" ");
}
