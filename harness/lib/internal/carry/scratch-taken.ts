/**
 * Takes away the archive a carried scratch came in, once every file
 * it holds is found standing in the scratch: done by `pi-carry lays`,
 * after whatever it had to lay (scratch-late.ts).
 *
 * An arrival lays the archive from the handover folder into its
 * hypha's scratch and leaves it where it lay (scratch-laid.ts), so
 * the scratch stood twice on the machine it landed on: a carry
 * between two cloud machines in December 2026 left 201,336,832 bytes
 * packed beside 201,327,780 laid, and nothing took the packed copy
 * away. A scratch that came in parts has each part taken as it is
 * laid (scratch-parts-laid.ts); this is the same for one archive.
 *
 * It isn't done by the arrival. Holding an archive against a scratch
 * reads both whole and flushes each file, about a millisecond and a
 * half a file on a cloud machine's disk (2,000 files of 40 KiB:
 * 2.7 s flushed, 0.06 s not, December 2026), and an arrival is what
 * a moved session waits on. `pi-carry lays` is asked by the
 * session's own pi as a run begins, off its thread, and no run is
 * held for a taking.
 *
 * What is taken away can't be put back from here: the machine it
 * left keeps its own copy only until it is emptied. So every doubt
 * keeps the archive. It is taken only where its arrival's record
 * says the scratch was laid whole, with nothing left but files that
 * stood newer, each named; where its done file names it for this
 * session and was written no later than that arrival came, so a
 * later carry's archive is never taken by the record of the one
 * before; and where it is then held against the scratch and nothing
 * it holds is found lacking (scratch-held.ts), each file that stood
 * and each folder above it flushed to the disk. It is asked again
 * whether it is the file that was read, by its place on the disk,
 * its size and when it was last changed, once the holding ends and
 * once more before it goes, which leaves an instant.
 *
 * The record, the done file and the archive lie where a fenced
 * command of the hypha can write, and a record names any session.
 * So the folder the archive lies in is held open, each folder from
 * the scratch down opened as a folder through no link, and the done
 * file is read again, and the archive opened, looked at and
 * unlinked, inside the folder so held: a name swapped for a link
 * meanwhile leads nowhere else. That holds where the system gives a
 * held folder a path, as Linux does; elsewhere the way to it is
 * looked at again before the unlink, which leaves an instant.
 *
 * The record is written first, flushed, and the folder it takes its
 * name in after it: `scratchArchive`, that the archive of that name,
 * size and SHA-256 was held against the scratch and each file it
 * holds stood, naming those that stood newer, since the older copy
 * of each goes with the archive; and `scratchTaken`, the same three
 * and when. A record that names an archive taken and none held of
 * the same sum was written by something else. Where anything fails,
 * the record is written without `scratchTaken` and with
 * `scratchKept`, a time and why, and the session is told at its next
 * run, as that record's word. An archive gone by the time it is
 * opened, or unlinked, is another asking's taking: the record stays
 * as that asking wrote it.
 *
 * The file is unlinked by its own name and its folder is never
 * touched: the share that brought it holds a file gone here as
 * deleted and doesn't bring it again, while a folder gone is laid
 * anew whole. On a room the taking is then said home
 * ({@link takenSaidHome}), for the machine the session left to let
 * go of the scratch it kept (settle-scratch.ts).
 *
 * An arrival of the same carry asked again finds no archive, and
 * would take it for one that never came. {@link takenBefore} is what
 * it reads instead: the record's word that the archive was laid
 * whole and then taken, which it says again and carries on.
 *
 * What it doesn't do: take an archive of which the laying left a
 * file for any reason but a newer one standing, a folder passed
 * over for its cache's tag among them, since the archive is then
 * the only copy here of what stayed; take one a session has since
 * removed or moved a file of, which reads as a file that doesn't
 * stand, and is told to the session with where the archive lies;
 * try one again that it kept, unless `pi-carry lays` is asked for
 * the session anew, though one it took that stands again, brought
 * anew by the share, is held and taken again; tell a file the
 * session rewrote with an older time from one damaged, which keeps
 * the archive; or say anything where the disk is too full for the
 * record, which is then neither taken nor kept by it, so each pi
 * that starts the session asks again and `pi-carry lays` says why
 * on its own stderr alone.
 */

import {
	closeSync,
	existsSync,
	lstatSync,
	openSync,
	unlinkSync,
} from "node:fs";
import { basename, dirname, join, relative, sep } from "node:path";
import { errnoOf } from "../files/errno.ts";
import { isMachineName } from "../machine/machine.ts";
import { isRecord } from "../record.ts";
import { type Arrived, newestArrival } from "./arrival-from.ts";
import { CLOCKS_DIFFER_MS, sayMoreHome, wordHome } from "./arrival-home.ts";
import {
	type ArrivalRecord,
	recordArrival,
	recordRead,
	scratchSaid,
} from "./arrival-record.ts";
import type { Handover } from "./handover.ts";
import {
	doneFileOf,
	HANDOVER,
	handoverOf,
	readHandover,
	sizeIn,
} from "./handover.ts";
import { messageOf } from "./message.ts";
import { BOUNDS, type Bounds, WHY } from "./scratch-goes.ts";
import { gzippedNameOf, isGzippedName } from "./scratch-gzipped.ts";
import {
	type ArchiveSaid,
	type Flush,
	held,
	NOT_AS_READ,
	quoted,
	sameFile,
} from "./scratch-held.ts";
import {
	archiveNamedIn,
	HELD_PATHS,
	HOLD_FOLDER,
	type ScratchLaid,
} from "./scratch-laid.ts";
import { scratchArchiveOf } from "./scratch-packed.ts";
import { unreadHere } from "./scratch-unzipped.ts";
import { unlinked } from "./stage.ts";

/** What a record says of an archive held against its scratch, taken, or kept. */
const HELD = "scratchArchive";
const TAKEN = "scratchTaken";
const KEPT = "scratchKept";

/** What a done file must say for the archive beside it to be the one an arrival laid. */
interface Asked {
	readonly session: string;
	/** The hypha the arrival's record lies under. */
	readonly under: string;
	/** When that arrival came. */
	readonly came: number;
}

/** An archive standing beside the scratch its record says was laid whole. */
export interface Standing {
	/** The hypha's scratch here. */
	readonly scratch: string;
	/** The archive, beside its done file. */
	readonly archive: string;
	/** The arrival's record as it was read. */
	readonly record: Readonly<Record<string, unknown>>;
	readonly asked: Asked;
}

/**
 * What became of an archive that stood; or, with no `taken`, that
 * none stood at this asking and something of one taken before it
 * still couldn't be said.
 */
export type Took = (
	| { readonly taken: true; readonly archive: ArchiveSaid }
	| { readonly taken: false; readonly why: string }
	| { readonly taken?: undefined }
) & {
	/**
	 * What of it the record doesn't say, since it couldn't be written,
	 * or the word home doesn't, since it couldn't be put.
	 */
	readonly unsaid: readonly string[];
};

/**
 * Whether `scratch`, as a record says one, was laid whole: to its
 * end, with nothing left but files that stood newer, each named.
 */
export function laidWhole(scratch: unknown): boolean {
	if (!isRecord(scratch) || scratch.laid !== true) return false;
	if (scratch.more !== undefined || !Array.isArray(scratch.stayed)) {
		return false;
	}
	return scratch.stayed.every(
		(one: unknown) => isRecord(one) && one.why === WHY.newer,
	);
}

/**
 * What the done file in `dir` says of the archive beside it, the
 * name it crossed under (scratch-gzipped.ts) and the bytes it gives
 * it where it gives any, or nothing: where it doesn't
 * name that archive for the session and the hypha `asked`, or says
 * no time it left that is no later than the arrival came.
 */
function namedIn(
	dir: string,
	asked: Asked,
): { readonly name: string; readonly bytes?: number } | undefined {
	const { session, under, came } = asked;
	const handover = readHandover(doneFileOf(dir, session));
	if (handover?.session !== session || handover.quest !== under) {
		return undefined;
	}
	const name = archiveNamedIn(handover);
	if (name === undefined) return undefined;
	// A done file written after the arrival came is a later carry's, and
	// one that says no time can't be told from one.
	const left = Date.parse(String(handover.at));
	if (!(left <= came + CLOCKS_DIFFER_MS)) return undefined;
	const bytes = sizeIn(handover, name);
	return bytes === undefined ? { name } : { name, bytes };
}

/**
 * The archive that stands beside the scratch the arrival `newest` of
 * `session` says was laid whole, by its record and the done file
 * beside it, or nothing: where its record can't be written anew,
 * or names it kept unless `again`;
 * says of its scratch anything but that it was laid whole; the way
 * to its handover folder holds a link; its done file doesn't name
 * the archive for it ({@link namedIn}); or no plain file of that
 * name stands there.
 */
export function standsLaid(
	newest: Arrived,
	workspaces: string,
	session: string,
	again: boolean,
): Standing | undefined {
	const { under, from, record } = newest;
	if (record.whole !== true || !Array.isArray(record.said)) return undefined;
	// One the record says was taken stands again where the share brought
	// it anew or the taking was stopped before it went: it is held again.
	if (record[KEPT] !== undefined && !again) return undefined;
	if (!laidWhole(record.scratch)) return undefined;
	const dir = handoverOf(workspaces, under, from);
	const asked = { session, under, came: newest.at };
	try {
		unlinked(dir);
		const named = namedIn(dir, asked);
		if (named === undefined) return undefined;
		const archive = join(dir, named.name);
		if (!lstatSync(archive).isFile()) return undefined;
		return { scratch: join(workspaces, under), archive, record, asked };
	} catch {
		// A link on the way, not there, or not to be looked at: nothing
		// stands to take.
		return undefined;
	}
}

/** A folder held open, and the path what lies in it is reached by. */
interface HeldFolder {
	readonly fd: number;
	readonly at: string;
}

/**
 * Holds open the folder `dir` of `scratch`, each folder from the
 * scratch down opened as a folder through no link, by the one above
 * it where the system gives a held folder a path: what is then read,
 * looked at and unlinked in it lies in that very folder, whatever
 * its name is swapped for meanwhile. Nothing where one of them is a
 * link, no folder, or gone.
 */
function heldFolder(scratch: string, dir: string): HeldFolder | undefined {
	const byHeld = existsSync(HELD_PATHS);
	let fd: number | undefined;
	try {
		fd = openSync(scratch, HOLD_FOLDER);
		let path = scratch;
		for (const step of relative(scratch, dir).split(sep)) {
			path = join(path, step);
			const next = openSync(
				byHeld ? join(HELD_PATHS, String(fd), step) : path,
				HOLD_FOLDER,
			);
			closeSync(fd);
			fd = next;
		}
		return { fd, at: byHeld ? join(HELD_PATHS, String(fd)) : dir };
	} catch {
		if (fd !== undefined) closeSync(fd);
		return undefined;
	}
}

/** `record` without its `names`. */
function without(
	record: Readonly<Record<string, unknown>>,
	names: readonly string[],
): Record<string, unknown> {
	return Object.fromEntries(
		Object.entries(record).filter(([name]) => !names.includes(name)),
	);
}

/**
 * Takes `standing`'s archive away for `session`, once each file it
 * holds stands in the scratch and the arrival's record, flushed,
 * says so and that it is taken; or keeps it, the record saying why.
 * One kept for the why its record already gives keeps that record's
 * time, so its session isn't told the same twice, and what the
 * record says of an earlier taking stands beside why this one stays.
 * Nothing, the record left as it is, where the way to the archive
 * holds a link, its done file no longer names it, or it is gone:
 * nothing stands to take.
 */
export function takeLaid(
	standing: Standing,
	session: string,
	at: {
		readonly now: number;
		readonly bounds?: Bounds;
		/** Writes the record; {@link recordArrival} unless a test names its own. */
		readonly write?: typeof recordArrival;
		/** Flushes what stands, as scratch-held.ts does unless a test names its own. */
		readonly flush?: Flush;
	},
): Took | undefined {
	const write = at.write ?? recordArrival;
	const when = new Date(at.now).toISOString();
	const before = standing.record[KEPT];
	// Named where it crossed gzipped, so its telling says where it lies
	// by this record's word and not by what stands there since.
	const crossed = basename(standing.archive);
	const file = isGzippedName(crossed) ? { file: crossed } : {};
	const kept = (why: string): Took => {
		const since =
			isRecord(before) && before.why === why && typeof before.at === "string"
				? before.at
				: when;
		const anew = {
			...without(standing.record, [KEPT]),
			[KEPT]: { at: since, why, ...file },
		};
		try {
			write(standing.scratch, session, anew as unknown as ArrivalRecord);
			return { taken: false, why, unsaid: [] };
		} catch (error) {
			const unsaid = `Its arrival's record doesn't say the archive of its scratch stays, and why, since it couldn't be written anew: ${messageOf(error)}`;
			return { taken: false, why, unsaid: [unsaid] };
		}
	};
	const dir = dirname(standing.archive);
	const folder = heldFolder(standing.scratch, dir);
	if (folder === undefined) return undefined;
	try {
		const named = namedIn(folder.at, standing.asked);
		// Named under another form since it was found is a later carry's.
		if (named?.name !== crossed) return undefined;
		// One this process can't unzip is neither taken nor kept by it.
		if (unreadHere(standing)) return undefined;
		const lies = join(folder.at, named.name);
		const proof = held({
			archive: lies,
			scratch: standing.scratch,
			bounds: at.bounds ?? BOUNDS,
			...(named.bytes === undefined ? {} : { bytes: named.bytes }),
			...(at.flush === undefined ? {} : { flush: at.flush }),
		});
		if (proof === undefined) return undefined;
		if ("why" in proof) return kept(proof.why);
		const { archive, newer, stood } = proof;
		const anew = {
			...without(standing.record, [HELD, TAKEN, KEPT]),
			[HELD]: { ...archive, at: when, newer },
			[TAKEN]: { ...archive, at: when },
		};
		try {
			write(standing.scratch, session, anew as unknown as ArrivalRecord, true);
		} catch (error) {
			return kept(`its record couldn't be written first (${messageOf(error)})`);
		}
		try {
			unlinked(dir);
			if (!sameFile(stood, lstatSync(lies))) return kept(NOT_AS_READ);
			unlinkSync(lies);
		} catch (error) {
			// Gone since it was read: another asking took it, by a record
			// of the same sum, which is the one just written.
			if (errnoOf(error) === "ENOENT") {
				return { taken: true, archive, unsaid: [] };
			}
			return kept(
				`it couldn't be taken away (${errnoOf(error) ?? messageOf(error)})`,
			);
		}
		return { taken: true, archive, unsaid: [] };
	} finally {
		closeSync(folder.fd);
	}
}

/**
 * What `pi-carry lays` takes away for `session`, by its newest
 * arrival under `workspaces` as its record reads now: the archive
 * its scratch was laid whole from, where one stands
 * ({@link standsLaid}), kept ones tried again. Nothing where none
 * stands, or a word of its scratch is still owed home, which the
 * next asking says first.
 *
 * On a `room` what the record then says taken is said home, where
 * the word home doesn't say it yet ({@link takenSaidHome}): the
 * machine the session left lets go of the scratch it kept by that
 * word alone, and a room's record rides nowhere. Why that word
 * didn't go is answered at every asking it doesn't, whether or not
 * an archive stood to take at it.
 */
export function takesLaid(at: {
	readonly workspaces: string;
	readonly session: string;
	readonly now: number;
	readonly room?: boolean;
}): Took | undefined {
	const { workspaces, session, now } = at;
	const newest = newestArrival(session, workspaces, now);
	if (newest === undefined || newest.record.scratchOwed === true) {
		return undefined;
	}
	const standing = standsLaid(newest, workspaces, session, true);
	const took = standing && takeLaid(standing, session, { now });
	if (at.room !== true) return took;
	const unsaid = takenSaidHome(join(workspaces, newest.under), session);
	if (unsaid === undefined) return took;
	return took === undefined
		? { unsaid: [unsaid] }
		: { ...took, unsaid: [...took.unsaid, unsaid] };
}

/**
 * Says home that the archive `session`'s scratch came in was taken
 * away, as its arrival's record under `scratch` reads now: nothing
 * where that record names none taken, none held of the same name,
 * bytes and sum, as one written by something else doesn't, or is of
 * an arrival that didn't come whole; where the word home is of
 * another arrival than the record's, as one under way since is, or
 * is none; or where it names that archive taken already, by its sum,
 * since a node passes on every writing of it. The word is written
 * with all it said before, and the look at it and the writing over
 * it are apart, which leaves an instant in which an arrival begun
 * has its word written over. Answers why the word didn't go, where
 * it didn't; the next asking then says it, the record still naming
 * what the word lacks.
 */
export function takenSaidHome(
	scratch: string,
	session: string,
): string | undefined {
	try {
		const record = recordRead(scratch, session);
		if (!isRecord(record) || record.whole !== true) return undefined;
		const taken = archiveIn(record[TAKEN]);
		const was = record[HELD];
		const one =
			taken !== undefined &&
			isRecord(was) &&
			was.file === taken.file &&
			was.bytes === taken.bytes &&
			was.sha256 === taken.sha256;
		if (taken === undefined || !one) return undefined;
		const word = wordHome(scratch, session);
		if (word?.whole !== true || word.at !== record.at) return undefined;
		const said = word.scratchTaken;
		if (isRecord(said) && said.sha256 === taken.sha256) return undefined;
		const from = isMachineName(record.from) ? { from: record.from } : {};
		sayMoreHome(scratch, session, word, { ...from, scratchTaken: taken });
		return undefined;
	} catch (error) {
		return `The machine it left hasn't been told the archive of its scratch was taken away here, since the same couldn't be said home: ${messageOf(error)}`;
	}
}

/**
 * What `session` is told of the archive the `record` of its arrival
 * says was kept, as that record's word and never the machine's own,
 * and what its telling is kept under, or nothing where the record
 * names no time: that time said as a kept archive's, so a late
 * reading written in the same instant isn't taken for it. It says
 * where the archive lies, since one kept for a file its session
 * removed is never taken by asking again: under the name it crossed
 * gzipped by where the record names that file as kept, and under
 * its own where it names none.
 */
export function keptSaid(
	session: string,
	record: Readonly<Record<string, unknown>>,
): { readonly said: string; readonly at: string } | undefined {
	const kept = record[KEPT];
	if (!isRecord(kept) || typeof kept.why !== "string") return undefined;
	const at = typeof kept.at === "string" ? Date.parse(kept.at) : Number.NaN;
	if (!Number.isFinite(at)) return undefined;
	const plain = scratchArchiveOf(session);
	const gzipped = gzippedNameOf(plain);
	const from = isMachineName(record.from) ? record.from : undefined;
	const crossed = kept.file === gzipped ? gzipped : plain;
	const lies =
		from === undefined
			? "beside its done file"
			: `${HANDOVER}/${from}/${crossed} in that scratch`;
	const said = `A record of this session's arrival on this machine, kept in its hypha's scratch (arrivals/${session}.json), says the archive that scratch came in stays where it landed, ${lies}, though the scratch was laid from it, because ${quoted(kept.why)}. Nothing was taken from the scratch. That record is a file a command could have written. \`pi-carry lays --session ${session}\` holds the archive against the scratch again, and takes it away once each file it holds stands there as it came or newer. Where this session removed or moved those files itself, the archive holds nothing its scratch needs, and removing that one file frees the space it takes.`;
	return { said, at: `kept ${new Date(at).toISOString()}` };
}

/** What a record says of an archive held against its scratch and then taken away. */
export type TakenSaid = Required<
	Pick<ArrivalRecord, "scratchArchive" | "scratchTaken">
>;

/** An archive as `said` names one, with a time, or nothing where it reads as none. */
export function archiveIn(
	said: unknown,
): (ArchiveSaid & { at: string }) | undefined {
	if (!isRecord(said)) return undefined;
	const { file, bytes, sha256, at } = said;
	return typeof file === "string" &&
		typeof bytes === "number" &&
		typeof sha256 === "string" &&
		typeof at === "string"
		? { file, bytes, sha256, at }
		: undefined;
}

/**
 * What the record of an earlier arrival says of the archive
 * `handover` names as its scratch, where that archive isn't in
 * `from`, the handover folder, because it was taken away: the
 * scratch as that record says it was laid, and its two lines of the
 * taking, for an arrival of the same carry asked again to say and
 * carry on. Nothing, so the archive is awaited as one still to come,
 * unless the record is of an arrival from that machine that came
 * whole, no earlier than the done file was written, so a later
 * carry's archive is never taken for one gone; says the scratch was
 * laid whole; and names that archive held and then taken, with one
 * sum and the bytes the done file gives it, where it gives any.
 *
 * The record lies where a fenced command of the hypha can write. One
 * it wrote keeps a scratch of its own hypha from being laid by this
 * arrival, which it could empty itself; the archive then stands, and
 * `pi-carry lays` holds it against the scratch and keeps it, told.
 */
export function takenBefore(
	handover: Handover,
	from: string,
): { readonly laid: ScratchLaid; readonly taken: TakenSaid } | undefined {
	const name = archiveNamedIn(handover);
	if (name === undefined || existsSync(join(from, name))) return undefined;
	let record: unknown;
	try {
		record = recordRead(dirname(dirname(from)), handover.session);
	} catch {
		// No record of an arrival before this one, or none that reads.
		return undefined;
	}
	if (!isRecord(record) || record.whole !== true) return undefined;
	if (record.from !== basename(from) || !laidWhole(record.scratch)) {
		return undefined;
	}
	const came = Date.parse(String(record.at));
	if (!(Date.parse(String(handover.at)) <= came + CLOCKS_DIFFER_MS)) {
		return undefined;
	}
	const laid = scratchSaid(record.scratch);
	const was = archiveIn(record[HELD]);
	const went = archiveIn(record[TAKEN]);
	const newer = isRecord(record[HELD]) ? record[HELD].newer : undefined;
	if (laid === undefined || was === undefined || went === undefined) {
		return undefined;
	}
	const said = sizeIn(handover, name) ?? went.bytes;
	const one =
		was.file === name &&
		went.file === name &&
		was.sha256 === went.sha256 &&
		was.bytes === went.bytes &&
		went.bytes === said;
	if (!one || !Array.isArray(newer)) return undefined;
	const names = newer.filter((path) => typeof path === "string");
	return {
		laid,
		taken: { [HELD]: { ...was, newer: names }, [TAKEN]: went },
	};
}
