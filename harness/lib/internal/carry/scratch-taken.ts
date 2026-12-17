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
 * session's own pi as a run begins, off its thread.
 *
 * What is taken away can't be put back from here: the machine it
 * left keeps its own copy only until it is emptied. So every doubt
 * keeps the archive. It is taken only where its arrival's record
 * says the scratch was laid whole, with nothing left but files that
 * stood newer, each named; where its done file names it for this
 * session and was written no later than that arrival came, so a
 * later carry's archive is never taken by the record of the one
 * before; and where each file it holds is then found in the scratch,
 * through no link, with the same bytes or written later than the
 * one that came, and each folder it holds stands there as a folder.
 * Each such file, and each folder one lies in, is
 * flushed to the disk. The archive's bytes are summed as they are
 * read, and it is asked again whether it is the file that was read,
 * by its place on the disk, its size and when it was last changed,
 * once the holding ends and once more before it goes, which leaves
 * an instant.
 *
 * The record is written first, flushed: `scratchArchive`, that the
 * archive of that name, size and SHA-256 was held against the
 * scratch and each file it holds stood, naming those that stood
 * newer, since the older copy of each goes with the archive; and
 * `scratchTaken`, the same three and when. A record that names an
 * archive taken and none held of the same sum was written by
 * something else. Where anything fails, the record is written
 * without `scratchTaken` and with `scratchKept`, a time and why, and
 * the session is told at its next run, as that record's word.
 *
 * The file is unlinked by its own name and its folder is never
 * touched: the share that brought it holds a file gone here as
 * deleted and doesn't bring it again, while a folder gone is laid
 * anew whole, and nothing here is said back to the machine it left.
 *
 * What it doesn't do: take an archive of which the laying left a
 * file for any reason but a newer one standing, a folder passed
 * over for its cache's tag among them, since the archive is then
 * the only copy here of what stayed; take one a session has since
 * removed or moved a file of, which reads as a file that doesn't
 * stand; try one again that it kept, unless `pi-carry lays` is
 * asked for the session anew; or tell a file the session rewrote
 * with an older time from one damaged, which keeps the archive.
 */

import { createHash } from "node:crypto";
import {
	closeSync,
	constants,
	fstatSync,
	fsyncSync,
	lstatSync,
	openSync,
	readSync,
	realpathSync,
	type Stats,
	unlinkSync,
} from "node:fs";
import { basename, join } from "node:path";
import { cutWhole, oneLine, plainQuotes } from "../../mesh/one-line.ts";
import { count } from "../../ui/count.ts";
import { errnoOf } from "../files/errno.ts";
import { isRecord } from "../record.ts";
import { type Arrived, newestArrival } from "./arrival-from.ts";
import { CLOCKS_DIFFER_MS } from "./arrival-home.ts";
import { type ArrivalRecord, recordArrival } from "./arrival-record.ts";
import { doneFileOf, handoverOf, readHandover } from "./handover.ts";
import { messageOf } from "./message.ts";
import { BOUNDS, type Bounds, WHY } from "./scratch-goes.ts";
import { archiveNamedIn, READ_AS_FILE, READ_AT_ONCE } from "./scratch-laid.ts";
import { scratchArchiveOf } from "./scratch-packed.ts";
import {
	BLOCK,
	paddingAfter,
	readHeader,
	type TarEntry,
} from "./scratch-tar.ts";

/** What a record says of an archive held against its scratch, taken, or kept. */
const HELD = "scratchArchive";
const TAKEN = "scratchTaken";
const KEPT = "scratchKept";

/** How a folder is opened to be flushed: as a folder, through no link. */
const READ_FOLDER =
	constants.O_RDONLY | constants.O_DIRECTORY | constants.O_NOFOLLOW;

/**
 * The most files standing newer that a record names; an archive
 * with more is kept, since each older copy that goes is named.
 */
const MOST_NEWER = 200;

/** The most of a file's path that a why says. */
const MOST_SAID = 120;

/** Why an archive is kept that isn't the file its holding read. */
const NOT_AS_READ = "it is no longer the file that was read";

/** An archive as a record names one. */
export interface ArchiveSaid {
	readonly file: string;
	readonly bytes: number;
	readonly sha256: string;
}

/** An archive standing beside the scratch its record says was laid whole. */
export interface Standing {
	/** The hypha's scratch here. */
	readonly scratch: string;
	/** The archive, beside its done file. */
	readonly archive: string;
	/** The arrival's record as it was read. */
	readonly record: Readonly<Record<string, unknown>>;
}

/** What became of an archive that stood. */
export type Took = (
	| { readonly taken: true; readonly archive: ArchiveSaid }
	| { readonly taken: false; readonly why: string }
) & {
	/** What of it the record doesn't say, since it couldn't be written. */
	readonly unsaid: readonly string[];
};

/** `text` on one line, cut, inside quotes it can't close. */
const quoted = (text: string): string =>
	`"${plainQuotes(cutWhole(oneLine(text), MOST_SAID))}"`;

/**
 * Whether `scratch`, as a record says one, was laid whole: to its
 * end, with nothing left but files that stood newer, each named.
 */
function laidWhole(scratch: unknown): boolean {
	if (!isRecord(scratch) || scratch.laid !== true) return false;
	if (scratch.more !== undefined || !Array.isArray(scratch.stayed)) {
		return false;
	}
	return scratch.stayed.every(
		(one: unknown) => isRecord(one) && one.why === WHY.newer,
	);
}

/**
 * The archive that stands beside the scratch the arrival `newest` of
 * `session` says was laid whole, by its record and the done file
 * beside it, or nothing: where its record can't be written anew,
 * names the archive taken already, or names it kept unless `again`;
 * says of its scratch anything but that it was laid whole; its done
 * file doesn't name the archive for this session and the hypha its
 * record lies under, or says no time it left that is no later than
 * the arrival came; or no plain file of that name stands there.
 */
export function standsLaid(
	newest: Arrived,
	workspaces: string,
	session: string,
	again: boolean,
): Standing | undefined {
	const { under, from, record } = newest;
	if (record.whole !== true || !Array.isArray(record.said)) return undefined;
	if (record[TAKEN] !== undefined) return undefined;
	if (record[KEPT] !== undefined && !again) return undefined;
	if (!laidWhole(record.scratch)) return undefined;
	const dir = handoverOf(workspaces, under, from);
	const handover = readHandover(doneFileOf(dir, session));
	if (handover?.session !== session || handover.quest !== under) {
		return undefined;
	}
	const name = scratchArchiveOf(session);
	if (archiveNamedIn(handover) !== name) return undefined;
	// A done file written after the arrival came is a later carry's, and
	// one that says no time can't be told from one.
	const left = Date.parse(String(handover.at));
	if (!(left <= newest.at + CLOCKS_DIFFER_MS)) return undefined;
	const archive = join(dir, name);
	try {
		if (!lstatSync(archive).isFile()) return undefined;
	} catch {
		// Not there, or not to be looked at: nothing stands to take.
		return undefined;
	}
	return { scratch: join(workspaces, under), archive, record };
}

/** Whether `one` and `other` are one file, unchanged between the two looks. */
function sameFile(one: Stats, other: Stats): boolean {
	return (
		one.dev === other.dev &&
		one.ino === other.ino &&
		one.size === other.size &&
		one.mtimeMs === other.mtimeMs
	);
}

/** Fills `into` from the file held as `fd`, from `at` on. */
function filled(fd: number, into: Buffer, at: number): Buffer {
	for (let read = 0; read < into.length; ) {
		const got = readSync(fd, into, read, into.length - read, at + read);
		if (got === 0) throw new Error("it ended while it was read");
		read += got;
	}
	return into;
}

/** The pieces of the `size` bytes from `at` on of the file held as `fd`. */
function* piecesOf(fd: number, at: number, size: number): Generator<Buffer> {
	const held = Buffer.alloc(Math.min(size, READ_AT_ONCE));
	for (let read = 0; read < size; read += held.length) {
		const piece = held.subarray(0, Math.min(held.length, size - read));
		yield filled(fd, piece, at + read);
	}
}

/** The SHA-256 of the `size` bytes of the archive held as `fd`. */
function sumOf(fd: number, size: number): string {
	const sum = createHash("sha256");
	for (const piece of piecesOf(fd, 0, size)) sum.update(piece);
	return sum.digest("hex");
}

/** A file's bytes, where they lie in the archive held open. */
interface Body {
	readonly fd: number;
	readonly at: number;
	readonly size: number;
}

/** Whether the file held as `fd` holds `body`'s bytes, which are as many. */
function sameBytes(fd: number, body: Body): boolean {
	const stands = Buffer.alloc(Math.min(body.size, READ_AT_ONCE));
	let at = 0;
	for (const piece of piecesOf(body.fd, body.at, body.size)) {
		if (!filled(fd, stands.subarray(0, piece.length), at).equals(piece)) {
			return false;
		}
		at += piece.length;
	}
	return true;
}

/**
 * Whether `folder` is itself a folder of the scratch, reached through
 * no link: its real path is its own, the scratch's being real.
 */
function ownFolder(folder: string, known: Map<string, boolean>): boolean {
	const before = known.get(folder);
	if (before !== undefined) return before;
	let own = false;
	try {
		own = realpathSync(folder) === folder;
	} catch {
		// Not there: nothing stands in it.
	}
	known.set(folder, own);
	return own;
}

/**
 * How what `entry` names stands under `top`, the scratch's real
 * path: a folder as itself or gone; a file the same as `body`,
 * newer where it differs and was written later, changed where it
 * differs and wasn't, or gone. A file that stands is flushed to the
 * disk.
 */
function standingAs(
	top: string,
	folders: Map<string, boolean>,
	entry: TarEntry,
	body: Body,
): "same" | "newer" | "changed" | "gone" {
	const names = entry.path.split("/");
	if (names.some((name) => name === "" || name === "." || name === "..")) {
		return "gone";
	}
	if (entry.folder) {
		return ownFolder(join(top, ...names), folders) ? "same" : "gone";
	}
	if (!ownFolder(join(top, ...names.slice(0, -1)), folders)) return "gone";
	let fd: number;
	try {
		fd = openSync(join(top, ...names), READ_AS_FILE);
	} catch {
		// Not there, a link, or not to be opened: it doesn't stand as it came.
		return "gone";
	}
	try {
		const stood = fstatSync(fd);
		if (!stood.isFile()) return "gone";
		const same = stood.size === body.size && sameBytes(fd, body);
		if (!same && Math.floor(stood.mtimeMs / 1000) <= entry.modified) {
			return "changed";
		}
		fsyncSync(fd);
		return same ? "same" : "newer";
	} finally {
		closeSync(fd);
	}
}

/** Flushes each folder of `folders` that is the scratch's own. */
function flushed(folders: ReadonlyMap<string, boolean>): void {
	for (const [folder, own] of folders) {
		if (!own) continue;
		const fd = openSync(folder, READ_FOLDER);
		try {
			fsyncSync(fd);
		} finally {
			closeSync(fd);
		}
	}
}

/** What an archive holds that doesn't stand as it came: how many, and the first. */
interface Lacking {
	count: number;
	first?: string;
}

/** Why the archive stays for `gone` and `changed`, or nothing where both are none. */
function whyLacking(gone: Lacking, changed: Lacking): string | undefined {
	const whys = [
		gone.first === undefined
			? undefined
			: `${count(gone.count, "file or folder", "files or folders")} it holds ${gone.count === 1 ? "doesn't" : "don't"} stand in the scratch, ${quoted(gone.first)} the first`,
		changed.first === undefined
			? undefined
			: `${count(changed.count, "file")} it holds ${changed.count === 1 ? "stands there changed and no newer than it" : "stand there changed and no newer than they"} came, ${quoted(changed.first)} the first`,
	].filter((why) => why !== undefined);
	return whys.length === 0 ? undefined : whys.join("; ");
}

/**
 * Holds each file of the archive held as `fd`, `size` bytes, against
 * the scratch: the paths of those that stand newer, or why the
 * archive holds something the scratch doesn't.
 */
function heldAgainst(
	fd: number,
	size: number,
	scratch: string,
	bounds: Bounds,
): { readonly newer: readonly string[] } | { readonly why: string } {
	const top = realpathSync(scratch);
	const folders = new Map<string, boolean>();
	const newer: string[] = [];
	const gone: Lacking = { count: 0 };
	const changed: Lacking = { count: 0 };
	let at = 0;
	for (let entries = 1; ; entries += 1) {
		const block = Buffer.alloc(BLOCK);
		const got = readSync(fd, block, 0, BLOCK, at);
		const read = readHeader(block.subarray(0, got));
		if (read.kind === "end") break;
		if (read.kind === "refused" || entries > bounds.entries) {
			return {
				why: `entry ${entries} of it can't be read as one a carry packs`,
			};
		}
		const { entry } = read;
		at += BLOCK;
		if (at + entry.size > size) return { why: "it ends inside a file" };
		const how = standingAs(top, folders, entry, { fd, at, size: entry.size });
		at += entry.size + paddingAfter(entry.size);
		if (how === "newer") newer.push(entry.path);
		const lacking =
			how === "gone" ? gone : how === "changed" ? changed : undefined;
		if (lacking === undefined) continue;
		lacking.count += 1;
		lacking.first ??= entry.path;
	}
	const why = whyLacking(gone, changed);
	if (why !== undefined) return { why };
	if (newer.length > MOST_NEWER) {
		return {
			why: `more than ${MOST_NEWER} files it holds stand newer in the scratch, too many for its record to name each`,
		};
	}
	flushed(folders);
	return { newer };
}

/** An archive held against its scratch, each file it holds standing there. */
interface Held {
	readonly archive: ArchiveSaid;
	readonly newer: readonly string[];
	/** The archive as it stood while it was read. */
	readonly stood: Stats;
}

/** Holds `standing`'s archive against its scratch, or says why it stays. */
function held(
	standing: Standing,
	bounds: Bounds,
): Held | { readonly why: string } {
	let fd: number;
	try {
		fd = openSync(standing.archive, READ_AS_FILE);
	} catch (error) {
		return {
			why: `it couldn't be opened (${errnoOf(error) ?? messageOf(error)})`,
		};
	}
	try {
		const stood = fstatSync(fd);
		if (!stood.isFile()) return { why: "it is no plain file" };
		if (stood.size > bounds.archiveBytes) {
			return { why: `it is ${WHY.pastBytes(bounds)}` };
		}
		const sha256 = sumOf(fd, stood.size);
		const against = heldAgainst(fd, stood.size, standing.scratch, bounds);
		if ("why" in against) return against;
		if (!sameFile(stood, fstatSync(fd))) return { why: NOT_AS_READ };
		const file = basename(standing.archive);
		return {
			archive: { file, bytes: stood.size, sha256 },
			newer: against.newer,
			stood,
		};
	} catch (error) {
		return {
			why: `it couldn't be held against the scratch (${messageOf(error)})`,
		};
	} finally {
		closeSync(fd);
	}
}

/** `record` without what it says of an archive held, taken or kept. */
function withoutTaking(
	record: Readonly<Record<string, unknown>>,
): Record<string, unknown> {
	return Object.fromEntries(
		Object.entries(record).filter(
			([name]) => name !== HELD && name !== TAKEN && name !== KEPT,
		),
	);
}

/**
 * Takes `standing`'s archive away for `session`, once each file it
 * holds stands in the scratch and the arrival's record, flushed,
 * says so and that it is taken; or keeps it, the record saying why.
 * One kept for the why its record already gives keeps that record's
 * time, so its session isn't told the same twice.
 */
export function takeLaid(
	standing: Standing,
	session: string,
	at: {
		readonly now: number;
		readonly bounds?: Bounds;
		/** Writes the record; {@link recordArrival} unless a test names its own. */
		readonly write?: typeof recordArrival;
	},
): Took {
	const write = at.write ?? recordArrival;
	const when = new Date(at.now).toISOString();
	const record = withoutTaking(standing.record);
	const before = standing.record[KEPT];
	const kept = (why: string): Took => {
		const since =
			isRecord(before) && before.why === why && typeof before.at === "string"
				? before.at
				: when;
		const anew = { ...record, [KEPT]: { at: since, why } };
		try {
			write(standing.scratch, session, anew as unknown as ArrivalRecord);
			return { taken: false, why, unsaid: [] };
		} catch (error) {
			const unsaid = `Its arrival's record doesn't say the archive of its scratch stays, and why, since it couldn't be written anew: ${messageOf(error)}`;
			return { taken: false, why, unsaid: [unsaid] };
		}
	};
	const proof = held(standing, at.bounds ?? BOUNDS);
	if ("why" in proof) return kept(proof.why);
	const { archive, newer, stood } = proof;
	const anew = {
		...record,
		[HELD]: { ...archive, at: when, newer },
		[TAKEN]: { ...archive, at: when },
	};
	try {
		write(standing.scratch, session, anew as unknown as ArrivalRecord, true);
	} catch (error) {
		return kept(`its record couldn't be written first (${messageOf(error)})`);
	}
	try {
		if (!sameFile(stood, lstatSync(standing.archive))) return kept(NOT_AS_READ);
		unlinkSync(standing.archive);
	} catch (error) {
		return kept(
			`it couldn't be taken away (${errnoOf(error) ?? messageOf(error)})`,
		);
	}
	return { taken: true, archive, unsaid: [] };
}

/**
 * What `pi-carry lays` takes away for `session`, by its newest
 * arrival under `workspaces` as its record reads now: the archive
 * its scratch was laid whole from, where one stands
 * ({@link standsLaid}), kept ones tried again. Nothing where none
 * stands, or a word of its scratch is still owed home, which the
 * next asking says first.
 */
export function takesLaid(at: {
	readonly workspaces: string;
	readonly session: string;
	readonly now: number;
}): Took | undefined {
	const { workspaces, session, now } = at;
	const newest = newestArrival(session, workspaces, now);
	if (newest === undefined || newest.record.scratchOwed === true) {
		return undefined;
	}
	const standing = standsLaid(newest, workspaces, session, true);
	return standing && takeLaid(standing, session, { now });
}

/**
 * What `session` is told of the archive the `record` of its arrival
 * says was kept, as that record's word and never the machine's own,
 * and what its telling is kept under, or nothing where the record
 * names no time: that time said as a kept archive's, so a late
 * reading written in the same instant isn't taken for it.
 */
export function keptSaid(
	session: string,
	record: Readonly<Record<string, unknown>>,
): { readonly said: string; readonly at: string } | undefined {
	const kept = record[KEPT];
	if (!isRecord(kept) || typeof kept.why !== "string") return undefined;
	const at = typeof kept.at === "string" ? Date.parse(kept.at) : Number.NaN;
	if (!Number.isFinite(at)) return undefined;
	const said = `A record of this session's arrival on this machine, kept in its hypha's scratch (arrivals/${session}.json), says the archive that scratch came in stays beside its done file, though the scratch was laid from it, because ${quoted(kept.why)}. Nothing was taken from the scratch. That record is a file a command could have written. \`pi-carry lays --session ${session}\` holds the archive against the scratch again, and takes it away once each file it holds stands there as it came or newer.`;
	return { said, at: `kept ${new Date(at).toISOString()}` };
}
