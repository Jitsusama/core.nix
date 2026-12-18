/**
 * The archive of a scratch that landed after its arrival came on
 * without it: laid by `pi-carry lays`, which the session's own pi
 * asks as a run begins.
 *
 * An arrival that lacks only its scratch's archive waits a minute,
 * however slowly its other files came, then starts its session
 * without, told the size it lacks (crossing.ts). A slow
 * share brings the archive minutes later, and nothing looked for it
 * after: the session worked on without its notes and labs, and its
 * arrival's word said for good that its scratch wasn't laid.
 *
 * So the session's pi looks, as a run of it begins: where its newest
 * arrival here came whole but for an archive that wasn't there, and
 * that archive now stands beside its done file, it asks `pi-carry
 * lays` for the session and holds the run two seconds for it at the
 * most. A run that goes on while the laying still writes is told,
 * once, that its scratch isn't whole yet and where it reads that the
 * laying has ended (scratch-late-parts.ts): gigabytes are laid over
 * many seconds, and a run that listed them meanwhile found a part.
 * The laying is a program of its own because it reads and
 * writes on its caller's thread, up to the bounds a scratch crosses
 * within, and a pi's thread is every conversation's under a host.
 *
 * `pi-carry lays` reads the record and the done file afresh, so what
 * another pi or a later arrival wrote since is what it acts on, and
 * lays by the laying the arrival would have run (scratch-laid.ts).
 * The arrival's record is then written anew: its `scratch` as that
 * laying said, and `scratchLate`, a time, where the archive was laid
 * to its end, or `scratchTried` where it wasn't. The two are told
 * apart because whoever empties a machine ends its hold on `laid`
 * and `scratchLate` together. On a room, known to a laying by its
 * node's socket or by the arrival's word home (late-says-home.ts),
 * the same goes home by the node's outbox, as that word did
 * (arrival-home.ts); until it has, the record says `scratchOwed`,
 * and the next asking says it home again, so a word home that
 * failed, or a program killed before it, is not lost for good. The
 * same asking then takes away an archive the scratch was laid whole
 * from, once each file it holds is found standing there
 * (scratch-taken.ts); a run is held for a laying or a word home,
 * never for a taking.
 *
 * The session is told from the record, once for each time it names,
 * by the run that begins once the laying has ended: a pi that died
 * meanwhile, or another that laid it, leaves a record the next pi
 * tells from. It is told as the record's word, since the record, the
 * done file and the archive all lie in a hypha's scratch, where a
 * fenced command can write, under any hypha's and for any session.
 * What such a command gains by it: a laying into its own hypha's
 * scratch, within the laying's bounds and through no link, which it
 * could write itself; a word home under that hypha's outbox; and a
 * line in the named session's run, hedged, its names quoted and cut.
 *
 * The pi asks only for an archive that wasn't there, once for each
 * pi. One that was read and didn't hold up is not asked for again by
 * itself, since a second reading of the same bytes says the same,
 * but the fault may have been this machine's, a full disk among
 * them: `pi-carry lays --session ID` by hand reads any archive the
 * record says wasn't laid, and what is laid already stays.
 *
 * An arrival that never looked for the archive is taken the same
 * way. Machines hold different harnesses for days, and one from
 * before a scratch was laid starts its session with the archive
 * lying beside its done file and a record that says it came whole
 * and nothing of a scratch (17 December: the sessions emptied off
 * one room onto another each unpacked theirs by hand). So a record
 * that says nothing of a scratch, beside a done file that names
 * this session's archive, awaits it as one that says it wasn't
 * there, where that done file was written no later than the arrival
 * came, so a carry that has since left again and is coming back is
 * not laid by the record of the one before it. A file standing in
 * the scratch stays where it is newer than the one that comes, as at
 * any laying (scratch-laid.ts). Such an arrival may be days old, so
 * its scratch has been worked in: a file removed or moved there
 * since is laid again as it left, and one put back with its old
 * time kept is written over. The session is told so.
 *
 * A scratch that went in parts is awaited the same way, and laid
 * once every part has landed (scratch-late-parts.ts): its node
 * sends them after the session started, so an arrival finds none.
 *
 * What it doesn't do: look while the session takes no run, so an
 * idle session's archive lies unlaid until its next; lay for a
 * session whose pi runs a harness from before this, or on a machine
 * whose `pi-carry` is; tell a landed archive from one still being
 * written where its done file gives it no size, which is a hand's
 * copy, since a share lands a file whole or not at all; lay one for
 * an arrival that wasn't the session's newest here; or keep two pis
 * of one session from asking at once, where the second lays over
 * the first what the first laid. The row that keeps the machine left
 * from being stopped is not this file's to end: the machine that
 * emptied it reads `laid` and `scratchLate` and ends its own.
 */

import { execFile } from "node:child_process";
import { lstatSync } from "node:fs";
import { join } from "node:path";
import { count as counted } from "../../ui/count.ts";
import { isRecord } from "../record.ts";
import { awaitedSaid } from "./archive-stands.ts";
import { type Arrived, newestArrival } from "./arrival-from.ts";
import { carryOf } from "./arrival-holds.ts";
import { CLOCKS_DIFFER_MS, sayArrivalHome } from "./arrival-home.ts";
import {
	type ArrivalRecord,
	arrivalRecordOf,
	recordArrival,
	recordRead,
	scratchSaid,
} from "./arrival-record.ts";
import { doneOf, type Handover, sizeIn } from "./handover.ts";
import { ASKED_WRONGLY, LAYS_AWAITS } from "./help.ts";
import { owesHome } from "./late-says-home.ts";
import { messageOf } from "./message.ts";
import { PI_CARRY } from "./ordered.ts";
import { layCarried } from "./scratch-ahead-placed.ts";
import {
	archiveNamedIn,
	type ScratchLaid,
	withPacked,
} from "./scratch-laid.ts";
import { lacksArchive, placedAlone } from "./scratch-late-lacks.ts";
import {
	lacksParts,
	lateNamed,
	layingSaid,
	partsBytes,
	partsLaidLate,
	partsLaidWithin,
	partsStand,
} from "./scratch-late-parts.ts";
import { scratchArchiveOf } from "./scratch-packed.ts";
import { type Part, partsFolderOf, partsNamedIn } from "./scratch-parts.ts";
import { keptSaid, standsLaid, takesLaid } from "./scratch-taken.ts";
import { scratchLacks, scratchLacksSaid } from "./scratch-told.ts";
import { unreadHere } from "./scratch-unzipped.ts";

/** What a note of a scratch's archive read late is typed as in a session's log. */
export const LAID_LATE_TOLD = "carry-scratch-laid-late";

/** What a note of a scratch still being laid as a run goes on is typed as there. */
export const LAYING_TOLD = "carry-scratch-laying";

/**
 * How long a run's beginning is held for `pi-carry lays`: a scratch
 * of notes is laid within it and told to the run that begins; a
 * larger one runs on, and a later run is told.
 */
const HELD_FOR_MS = 2_000;

/**
 * How long `pi-carry lays` is given before it is stopped: a scratch
 * at its bounds, 448 MiB in 16,384 files, on a loaded room's disk.
 * One stopped leaves what it laid and a record that still awaits,
 * which the next pi to start the session asks for again.
 */
const LAYS_WITHIN_MS = 10 * 60_000;

/** An arrival that came on without its scratch's archive, still waited on. */
export interface Awaited {
	/** The hypha's scratch here, which the archive is laid into. */
	readonly scratch: string;
	/** The machine the session came from. */
	readonly from: string;
	/**
	 * Where the archive lands, beside its done file; the folder its
	 * parts land in, where it went in parts.
	 */
	readonly archive: string;
	/** The bytes its done file gives it, or its parts, where it says. */
	readonly bytes?: number;
	/** The parts it went in, as its done file names them, where it did. */
	readonly parts?: readonly Part[];
	readonly handover: Handover;
	/** The arrival's record as it was read. */
	readonly record: Readonly<Record<string, unknown>>;
	/**
	 * Set where its carry brought no archive and its scratch is placed
	 * from the passes sent ahead alone (scratch-late-lacks.ts): nothing
	 * is to land, and `archive` is where one would have.
	 */
	readonly placed?: true;
}

/** An archive that landed late, read. */
export interface LaidLate {
	readonly laid: ScratchLaid;
	/** Where the arrival's record was written anew, or nothing where it wasn't. */
	readonly record?: string;
	/** Why the record wasn't written anew, or the same wasn't said home. */
	readonly unsaid: readonly string[];
}

/**
 * The archive the arrival `newest` of `session` still waits on, by
 * its record and the done file beside it, or nothing: where it
 * didn't come whole; its record holds no lines to write anew; it
 * says of its scratch that it lacked no archive and no parts, or
 * lacked them for another reason unless `any` (one that says nothing
 * of a scratch is awaited); its done file no longer names the
 * archive or the parts for this session and the hypha its record
 * lies under; or, the record saying nothing of a scratch, that done
 * file was written after it came.
 */
function awaitedBy(
	newest: Arrived,
	workspaces: string,
	session: string,
	any: boolean,
): Awaited | undefined {
	const { under, from, record } = newest;
	const name = scratchArchiveOf(session);
	// A record with no lines can't be written anew (arrival-record.ts),
	// so a laying for it would be asked again by every pi.
	if (record.whole !== true || !Array.isArray(record.said)) return undefined;
	const inParts = lacksParts(record.scratch, from, any);
	// One that says nothing of a scratch is a harness's from before any
	// was laid: its archive was never looked at, so it is lacked too.
	if (
		record.scratch !== undefined &&
		!inParts &&
		!lacksArchive(record.scratch, name, any)
	) {
		return undefined;
	}
	const done = doneOf(workspaces, under, from, session);
	if (done === undefined) return undefined;
	const { dir, handover } = done;
	const scratch = join(workspaces, under);
	if (inParts) {
		const parts = partsNamedIn(handover);
		if (parts === undefined || typeof parts === "string") return undefined;
		if (archiveNamedIn(handover) !== undefined) return undefined;
		const archive = partsFolderOf(scratch, from);
		const bytes = partsBytes(parts);
		return { scratch, from, archive, bytes, handover, record, parts };
	}
	const placed = placedAlone(handover);
	const crossed = placed ? name : archiveNamedIn(handover);
	if (crossed === undefined) return undefined;
	// A record that named the archive absent was written by the arrival
	// that read this done file. One that says nothing is tied to it by
	// time alone: a done file written after it came is a later carry's.
	if (record.scratch === undefined) {
		const left = Date.parse(String(handover.at));
		if (left > newest.at + CLOCKS_DIFFER_MS) return undefined;
	}
	const bytes = sizeIn(handover, crossed);
	return {
		scratch,
		from,
		archive: join(dir, crossed),
		...(bytes === undefined ? {} : { bytes }),
		handover,
		record,
		...(placed && { placed }),
	};
}

/**
 * The archive `session`'s newest arrival here still waits on, under
 * one of `workspaces`, or nothing ({@link awaitedBy}): one that
 * wasn't there, or with `any` one its record says wasn't laid for
 * whatever reason, as a hand asks.
 */
export function awaitsArchive(
	workspaces: string,
	session: string,
	now: number = Date.now(),
	any = false,
): Awaited | undefined {
	const newest = newestArrival(session, workspaces, now);
	return newest && awaitedBy(newest, workspaces, session, any);
}

/** Where the parts `awaited` names land, and which carry brought them. */
const landingOf = (awaited: Awaited) => ({
	machine: awaited.from,
	scratch: awaited.scratch,
	session: awaited.handover.session,
	carry: carryOf(awaited.handover.at),
});

/**
 * Whether the archive `awaited` names has landed, as far as can be
 * told, or every part it names that is still to lay: an archive by
 * a file of the very size its done file gives it, where it gives
 * one, since a file of fewer bytes is part of it and one of more is
 * an earlier carry's, kept under its name (archive-stands.ts).
 */
export function landed(awaited: Awaited): boolean {
	if (awaited.parts !== undefined) {
		return partsStand(awaited.parts, landingOf(awaited));
	}
	if (awaited.placed) return true;
	try {
		const stood = lstatSync(awaited.archive);
		return awaited.bytes === undefined || stood.size === awaited.bytes;
	} catch {
		// Not there yet, or not to be looked at: either way not landed.
		return false;
	}
}

/** What a late reading writes of itself in an arrival's record. */
const OWED = "scratchOwed";
const OF_LATE = ["scratchLate", "scratchTried", "scratchParts", OWED];

/** `record` without its fields named in `names`. */
function without(
	record: Readonly<Record<string, unknown>>,
	names: readonly string[],
): Record<string, unknown> {
	return Object.fromEntries(
		Object.entries(record).filter(([name]) => !names.includes(name)),
	);
}

/**
 * Says home what the record `anew` of `session` under `scratch` now
 * says of its scratch, then writes that record without its mark of a
 * word still owed. Answers why the word didn't go, where it didn't;
 * a record whose mark then stays is said home again, which costs a
 * file written over with the same.
 */
function saidHome(
	scratch: string,
	session: string,
	anew: Record<string, unknown>,
): readonly string[] {
	const record = anew as unknown as ArrivalRecord;
	try {
		sayArrivalHome(scratch, session, record, []);
	} catch (error) {
		return [
			`The machine it left hasn't been told the archive was read, since the same couldn't be said home: ${messageOf(error)}`,
		];
	}
	try {
		recordArrival(scratch, session, record);
	} catch {
		// Its mark stays, so the next asking says the same home again.
	}
	return [];
}

/**
 * Lays the archive `awaited` names for `session`, once it has landed:
 * nothing while it hasn't, by the size its done file gives it where
 * it gives one. Parts it names are laid once every one has landed,
 * and the record then says how many, as `scratchParts`. Laid or
 * not, the arrival's record is written anew with what the laying
 * said, under `scratchLate` where it was laid to its end and
 * `scratchTried` where not, each the second the laying ended by
 * `at.ended`, since gigabytes are laid over many seconds and the
 * session is told that time; and, on a `room`, the
 * same is said home; what of that couldn't be done is answered and
 * fails nothing, and nothing is said home that the record here
 * doesn't bear out.
 */
export function layLanded(
	awaited: Awaited,
	session: string,
	at: {
		readonly now: number;
		readonly room: boolean;
		readonly ended?: () => number;
	},
): LaidLate | undefined {
	if (!landed(awaited) || unreadHere(awaited)) return undefined;
	const { parts } = awaited;
	const archive = awaited.placed ? undefined : awaited.archive;
	const laid = withPacked(
		parts === undefined
			? layCarried({ ...awaited, archive, now: at.now })
			: partsLaidLate(parts, { ...landingOf(awaited), now: at.now }),
		awaited.handover,
	);
	const when = new Date(at.ended?.() ?? at.now).toISOString();
	// As it was read, but for the scratch: what else it says, and what
	// a later harness wrote there, is the arrival's still.
	const anew = {
		...without(awaited.record, OF_LATE),
		scratch: laid,
		...(laid.laid ? { scratchLate: when } : { scratchTried: when }),
		...(parts === undefined ? {} : { scratchParts: parts.length }),
	};
	try {
		recordArrival(
			awaited.scratch,
			session,
			(at.room ? { ...anew, [OWED]: true } : anew) as unknown as ArrivalRecord,
		);
	} catch (error) {
		return {
			laid,
			unsaid: [
				`Its arrival's record doesn't say the archive was read, since it couldn't be written anew: ${messageOf(error)}`,
			],
		};
	}
	const record = arrivalRecordOf(awaited.scratch, session);
	if (!at.room) return { laid, record, unsaid: [] };
	return { laid, record, unsaid: saidHome(awaited.scratch, session, anew) };
}

/** What one asking of `pi-carry lays` did. */
export type Lays =
	| { readonly did: "read"; readonly late: LaidLate }
	| { readonly did: "home"; readonly unsaid: readonly string[] }
	/**
	 * What its record lacks hasn't all landed, so nothing was read;
	 * `stands` says so of a file of another size under its name.
	 */
	| { readonly did: "awaits"; readonly stands?: string };

/**
 * What `pi-carry lays` does for `session`, by its newest arrival
 * under `workspaces` as its record reads now: says home a late
 * reading whose word is still owed ({@link owesHome}), on a room; or
 * lays the archive that record says wasn't laid, whatever its why,
 * once it has landed ({@link layLanded}), and says it awaits it until
 * then. Nothing where there is neither.
 */
export function laysLate(at: {
	readonly workspaces: string;
	readonly session: string;
	readonly now: number;
	readonly room: boolean;
	/** The clock a laying's end is read from; `now` where none is given. */
	readonly ended?: () => number;
}): Lays | undefined {
	const { workspaces, session, now, room } = at;
	const newest = newestArrival(session, workspaces, now);
	if (newest === undefined) return undefined;
	if (owesHome(newest, workspaces, session)) {
		if (!room) return undefined;
		const anew = without(newest.record, [OWED]);
		const scratch = join(workspaces, newest.under);
		return { did: "home", unsaid: saidHome(scratch, session, anew) };
	}
	const awaited = awaitedBy(newest, workspaces, session, true);
	if (awaited === undefined) return undefined;
	const late = layLanded(awaited, session, at);
	if (late) return { did: "read", late };
	const stands = awaitedSaid(awaited.archive, awaited.bytes);
	return { did: "awaits", ...(stands === undefined ? {} : { stands }) };
}

/** How `pi-carry lays` is asked. */
const HOW = "Say which session's, alone: pi-carry lays --session <id>.";

/** A session's id, as a carry names one. */
const SESSION_ID = /^[A-Za-z0-9_][A-Za-z0-9._-]*$/;

/**
 * Answers `pi-carry lays`, asked by `positionals` and the flags
 * `values`, for the scratch under `workspaces` on a machine that is
 * a `room` or not, and exits: 0 with a line where it read an archive
 * or said one home, and with none where there was nothing to do; 1
 * where the record or the word home couldn't be written, each said
 * on stderr, or the archive was read and not laid; 75 where what it
 * lacks hasn't all landed; and what an asking that is wrong gets,
 * with its line. Ending in 1 or 75, its last line on stderr says
 * which in under 240 bytes, for a node that logs one line.
 * An archive the scratch was laid whole from is then taken away, or
 * kept, with a line of its own (scratch-taken.ts). `before` is what
 * a laying ahead of this one, of the session's parent
 * (parent-late.ts), couldn't write or say home: said on stderr with
 * the rest, and counted as they are.
 */
export function laysAsked(
	positionals: readonly string[],
	values: Readonly<Record<string, string | undefined>>,
	at: { readonly workspaces: string; readonly room: boolean },
	before: readonly string[] = [],
): never {
	const { session, ...others } = values;
	const more = Object.values(others).some((word) => word !== undefined);
	if (
		positionals.length > 1 ||
		more ||
		session === undefined ||
		!SESSION_ID.test(session)
	) {
		process.stdout.write(`${JSON.stringify({ kind: "failed", why: HOW })}\n`);
		process.exit(ASKED_WRONGLY);
	}
	const did = laysLate({ ...at, session, now: Date.now(), ended: Date.now });
	const took = takesLaid({ ...at, session, now: Date.now() });
	const awaits = did?.did === "awaits";
	const unlaid = did?.did === "read" && !did.late.laid.laid;
	const lines = [
		did === undefined || did.did === "awaits"
			? undefined
			: did.did === "home"
				? { kind: "said-home", session }
				: {
						kind: "scratch",
						session,
						laid: did.late.laid.laid,
						files: did.late.laid.files,
						bytes: did.late.laid.bytes,
					},
		took?.taken === undefined
			? undefined
			: took.taken
				? { kind: "archive", session, taken: true, bytes: took.archive.bytes }
				: { kind: "archive", session, taken: false, why: took.why },
	].filter((line) => line !== undefined);
	const unsaid = [
		...before,
		...(did?.did === "home" ? did.unsaid : []),
		...(did?.did === "read" ? did.late.unsaid : []),
		...(took?.unsaid ?? []),
	];
	const failed = unlaid || unsaid.length > 0;
	const last = unlaid
		? `its scratch was read and not laid whole; arrivals/${session}.json says what stayed`
		: failed
			? "something of it couldn't be written or said home, as the lines before this say"
			: ((did?.did === "awaits" ? did.stands : undefined) ??
				"what its scratch lacks hasn't all landed yet, so nothing was laid");
	for (const line of lines) process.stdout.write(`${JSON.stringify(line)}\n`);
	for (const why of unsaid) process.stderr.write(`pi-carry: ${why}\n`);
	if (failed || awaits) {
		process.stderr.write(`pi-carry: lays ${session}: ${last}\n`);
	}
	process.exit(failed ? 1 : awaits ? LAYS_AWAITS : 0);
}

/**
 * Asks this machine's `pi-carry` to lay what has landed for
 * `session`, off this thread, and answers once it ended, however it
 * did: a machine with none, one that knows no `lays`, and one
 * stopped at `withinMs`, {@link LAYS_WITHIN_MS} unless said, all
 * leave the record as it was.
 * What it said aside goes to this process's own stderr.
 */
export function laysByName(
	session: string,
	withinMs: number = LAYS_WITHIN_MS,
): Promise<void> {
	return new Promise((ended) => {
		execFile(
			PI_CARRY,
			["lays", "--session", session],
			{ timeout: withinMs },
			(_error, _printed, aside) => {
				if (aside !== "") process.stderr.write(aside);
				ended();
			},
		);
	});
}

/** A late reading as a record names it: when, and whether it laid the archive. */
interface Late {
	readonly at: string;
	readonly laid: boolean;
}

/**
 * The time `said` names, where it is one, written as this harness
 * writes one: a record is a file a command can write, and a time is
 * read past whatever stands in brackets after it, so said as it was
 * read it would carry a stranger's words into the session's run.
 */
const timeIn = (said: unknown): string | undefined =>
	typeof said === "string" && Number.isFinite(Date.parse(said))
		? new Date(Date.parse(said)).toISOString()
		: undefined;

/** The late reading `record` names, the laying before the one that didn't lay. */
function lateOf(record: Readonly<Record<string, unknown>>): Late | undefined {
	const laid = timeIn(record.scratchLate);
	if (laid !== undefined) return { at: laid, laid: true };
	const tried = timeIn(record.scratchTried);
	return tried === undefined ? undefined : { at: tried, laid: false };
}

/**
 * What `session` is told of the late reading the `record` of its
 * arrival from `from`, under `scratch`, names, as that record's word
 * and never the machine's own, or nothing where it names none: what
 * was laid, or what it still lacks and where that is, as its arrival
 * would have told it (scratch-told.ts); what a hand does where it
 * wasn't laid; and that the same is still owed home, where it is.
 */
export function laidLateSaid(
	session: string,
	from: string,
	scratch: string,
	record: Readonly<Record<string, unknown>>,
): { readonly said: string; readonly at: string } | undefined {
	const late = lateOf(record);
	const laid = scratchSaid(record.scratch);
	if (late === undefined || laid === undefined) return undefined;
	const { what, was, wasnt, unlaid } = lateNamed(record.scratchParts);
	const opening = `A record of this session's arrival on this machine, kept in its hypha's scratch (arrivals/${session}.json), says ${what} of that scratch ${wasnt} laid as the session started here`;
	const lacks = scratchLacks(laid)
		? [scratchLacksSaid(session, laid, from, arrivalRecordOf(scratch, session))]
		: [];
	const parts = late.laid
		? [
				`${opening} and ${was} laid at ${late.at}: ${counted(laid.files, "file")}, ${counted(laid.bytes, "byte")}, those that stood there the same among them. A file removed or moved in that scratch since the session arrived is back as it left, and one that is newer there stays. That record is a file a command could have written, so look that what the session kept there is in place before relying on it.`,
				...lacks,
			]
		: [
				`${opening} and ${was} read at ${late.at}, and ${unlaid}. That record is a file a command could have written.`,
				...lacks,
				`Once what kept it is mended, \`pi-carry lays --session ${session}\` reads it again; nothing else does.`,
			];
	const owed =
		record.scratchOwed === true
			? [
					`The same is still to be said to the machine it left: \`pi-carry lays --session ${session}\` says it again, as the next pi to start this session does.`,
				]
			: [];
	return { said: [...parts, ...owed].join(" "), at: late.at };
}

/** What one pi watches of a session's late archive. */
interface Watched {
	readonly scratch: string;
	readonly from: string;
	/** The archive still to land, until it was asked for. */
	awaited: Awaited | undefined;
	/** Whether a word home is owed, until it was asked for. */
	owed: boolean;
	/** Whether a laid archive stands to be taken away, until it was asked for. */
	stands: boolean;
	/** The asking under way. */
	laying: Promise<void> | undefined;
	/** What that asking lays, by its parts if any, until a run is told so. */
	untold: { readonly parts?: number } | undefined;
	/** Whether a run is held for that asking: for one that lays or says home. */
	held: boolean;
	/** Whether the record may name a late reading not yet looked at. */
	fresh: boolean;
	/** What the record said as it was last looked at, still to be told. */
	tells: readonly Said[];
}

/** What a run is told, and the time it is told of. */
interface Said {
	readonly said: string;
	readonly at: string;
}

/** What `session`'s newest arrival under `workspaces` gives a pi to watch, if anything. */
function watchedOf(
	workspaces: string,
	session: string,
	now: number,
): Watched | undefined {
	const newest = newestArrival(session, workspaces, now);
	if (newest === undefined) return undefined;
	const watched: Watched = {
		scratch: join(workspaces, newest.under),
		from: newest.from,
		awaited: awaitedBy(newest, workspaces, session, false),
		owed: owesHome(newest, workspaces, session),
		stands: standsLaid(newest, workspaces, session, false) !== undefined,
		laying: undefined,
		untold: undefined,
		held: false,
		fresh:
			lateOf(newest.record) !== undefined ||
			keptSaid(session, newest.record) !== undefined,
		tells: [],
	};
	const { awaited, owed, stands, fresh } = watched;
	return awaited !== undefined || owed || stands || fresh ? watched : undefined;
}

/** `asked`, waited on for `forMs` at the most. */
async function within(asked: Promise<void>, forMs: number): Promise<void> {
	let timer: ReturnType<typeof setTimeout> | undefined;
	const waited = new Promise<void>((done) => {
		timer = setTimeout(done, forMs);
	});
	try {
		await Promise.race([asked, waited]);
	} finally {
		clearTimeout(timer);
	}
}

/**
 * One pi's look for its sessions' late archives: answers, as a run
 * of `session` begins or goes on to another turn, what that run is
 * told and the time it is told of, or nothing. The arrival's record
 * is read once for each session the pi runs and again as an asking
 * ends; the archive is looked for at each look until it is asked
 * for, which is once; and the run is held {@link HELD_FOR_MS} at the
 * most, `heldMs` where said, the look's own before the pi's, for an
 * asking under way that lays an archive or says a word home; the
 * first look to go on past that while one is laid is told so, with
 * no time. `told` says whether the session's log already holds the
 * telling of a time. An archive the scratch was laid whole from is asked for the
 * same way, to be taken away, which holds no run: it tells one
 * nothing where it goes well, and a run that begins meanwhile is
 * told what the record already says. One the record says was kept
 * is told as a late reading is, a run each, from the one reading of
 * the record after its asking ended (scratch-taken.ts). Nothing
 * here fails a run.
 */
export function lateArchives(at: {
	readonly workspaces: () => string;
	readonly now: () => number;
	/**
	 * Lays what has landed for a session, off this thread, within a
	 * bound where one is said.
	 */
	readonly lays?: (session: string, withinMs?: number) => Promise<void>;
	readonly heldMs?: number;
}): (
	session: string,
	told: (at: string) => boolean,
	heldMs?: number,
) => Promise<{ readonly said: string; readonly at?: string } | undefined> {
	const lays = at.lays ?? laysByName;
	let looked: string | undefined;
	let watched: Watched | undefined;
	return async (session, told, heldMs) => {
		try {
			if (looked !== session) {
				looked = session;
				watched = watchedOf(at.workspaces(), session, at.now());
			}
			const watch = watched;
			if (watch === undefined) return undefined;
			const lands = watch.awaited !== undefined && landed(watch.awaited);
			if (watch.laying === undefined && (watch.owed || lands || watch.stands)) {
				const { parts } = watch.awaited ?? {};
				watch.held = watch.owed || lands;
				watch.awaited = undefined;
				watch.owed = false;
				watch.stands = false;
				// A word home or a taking away lays nothing to tell a run of.
				if (lands) watch.untold = parts ? { parts: parts.length } : {};
				const ended = () => {
					watch.laying = undefined;
					watch.untold = undefined;
					watch.fresh = true;
				};
				const asked =
					parts === undefined
						? lays(session)
						: lays(session, LAYS_WITHIN_MS + partsLaidWithin(parts));
				watch.laying = asked.then(ended, ended);
			}
			if (watch.laying !== undefined && watch.held) {
				await within(watch.laying, heldMs ?? at.heldMs ?? HELD_FOR_MS);
				if (watch.laying !== undefined) {
					const { untold } = watch;
					watch.untold = undefined;
					return untold && { said: layingSaid(session, untold.parts) };
				}
			}
			if (watch.fresh) {
				watch.fresh = false;
				const record = recordRead(watch.scratch, session);
				watch.tells = isRecord(record)
					? [
							laidLateSaid(session, watch.from, watch.scratch, record),
							keptSaid(session, record),
						].filter((said) => said !== undefined)
					: [];
			}
			// One is told a run, and the next from the same reading: the
			// record is a file a command can write, so it isn't read again
			// for a second telling.
			const untold = watch.tells.filter((said) => !told(said.at));
			watch.tells = untold.slice(1);
			const more = watch.laying !== undefined || watch.tells.length > 0;
			if (watch.awaited === undefined && !more) watched = undefined;
			return untold[0];
		} catch {
			// A scratch that can't be looked for is no reason to fail a run:
			// the record says what it said, and this pi looks no more.
			watched = undefined;
			return undefined;
		}
	};
}

/** The times `entries`, a session's log, already holds a late reading's telling of. */
export function toldLateIn(entries: readonly unknown[]): ReadonlySet<string> {
	const told = new Set<string>();
	for (const entry of entries) {
		if (!isRecord(entry) || entry.type !== "custom_message") continue;
		if (entry.customType !== LAID_LATE_TOLD) continue;
		const at = isRecord(entry.details) ? entry.details.late : undefined;
		if (typeof at === "string") told.add(at);
	}
	return told;
}
