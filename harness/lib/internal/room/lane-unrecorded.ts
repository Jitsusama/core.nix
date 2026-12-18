/**
 * A folder under a room's trees that no record speaks for, set aside
 * whole once nothing was written in it for seven days.
 *
 * The sweep's pass judges a folder by its sessions' records
 * (`lanes-listed.ts`), and one no record speaks for is not known at
 * every pass: no record on the machine names a session that began in
 * it, or the node says nothing for good of the sessions that did and
 * no hypha's record names them. No record ever will, so nothing took
 * one: on 18 December 2026 three of the four folders on one machine
 * stood so, 1.4 GB of them from 3 December. The person's word is
 * that every bit of used space has meaning, and theirs had none
 * anybody could state.
 *
 * Such a folder is set aside whole with a note, by the road an ended
 * session's folder that holds more than a capture keeps goes
 * (`lane-aside.ts`): moved on its own disk into the sweep's place,
 * its git work kept whole first, taken only after the quiet days its
 * note counts, and given back whole to a living session that asks.
 * Nothing is deleted where it stands. It is set aside only where
 * every one of these was read and holds, and whatever wasn't read
 * keeps it:
 *
 * - the records and the node were read whole that pass, and the node
 *   answered it: asked of the folders' sessions, or, where the
 *   records name none to ask of, asked all the same
 *   (`lanes-pass-unrecorded.ts`);
 * - it is a real folder of this account's right under the room's
 *   trees, of a lane's shape, that no link leads to;
 * - the work tool's records, each one read that pass, name no
 *   session holding a tree in it (`lanes-here.ts`);
 * - no record speaks for a session that began in a folder under
 *   it, which is no session of the folder's as the pass judges one:
 *   a session's own record never closed or parked, or a hypha not
 *   sealed that names it;
 * - the newest write anywhere in it, the folder's own included, is
 *   over seven days old: the later of the time each entry was last
 *   written and last changed, so a file moved in or renamed counts
 *   as written, read by a walk of the whole folder through no link;
 * - nothing stands in it by the machine's records, processes and
 *   mounts, read strictly, asked after the walk and again once it is
 *   moved, where it stood and where it lies;
 * - the node, asked of the folder itself, says of no session that
 *   it runs, is parked or was carried: of each session a record
 *   names with a folder under it, and of each session whose id
 *   ends as the folder's name does, as the id of the session a
 *   folder was made for does, that the node lists or this machine
 *   keeps a log of, whatever the records hold; it lists no such
 *   session as anything but ended; and no handover here marks
 *   one it says nothing of as carried from this machine and not
 *   come back (`lane-unrecorded-node.ts`);
 * - a pass on an earlier day said that it would be set aside, and
 *   every pass since found it so (`lanes-pass-unrecorded.ts`): the
 *   first pass
 *   that finds a folder so only says it, with its path, its bytes
 *   and why.
 *
 * Once it is moved, where no name reaches it, it is walked once
 * more, so a write that landed after the first walk passed its
 * entry is read too, and any puts it back. Until those readings
 * are made its note says it is still to be put back, and so it
 * says where it couldn't be, as when a folder has come to lie at
 * its name: it is then said and counted as set aside, each pass
 * after tries to put it back before it reads anything else
 * ({@link owedAllBack}), only at its own name under the trees,
 * and its quiet days never run while its note says so, nor while
 * a folder lies at its name (`lanes-pass.ts`). A pass stopped
 * between the move and those readings leaves it so, for the next
 * to put back, and one put back has no saying kept of it.
 *
 * What a pass read of each folder is kept beside its list
 * ({@link knownRead}): the newest write it found, so a folder written
 * inside the seven days isn't walked again until they could have
 * passed, and when a pass first said it would be set aside. That
 * file not reading says nothing was read or said before, which only
 * ever keeps a folder a pass longer.
 *
 * Known wrong: a folder the walk can't finish in its time stays, and
 * is walked once a day; one a session's tree record names stays
 * until the tree sweep has taken that tree, whatever became of the
 * session, and those records are read once a pass, so a tree taken
 * hold of since is seen a pass late, and one of them that doesn't
 * read keeps every such folder until it reads or is gone; a
 * session that comes to stand in the folder between the
 * last asking and the move finds it gone from its name, whole where
 * it was set aside, and gets it back by asking; the sweep's own
 * move and putting back count as a write, so a folder put back is
 * read again only once seven more days have passed; the seven days
 * are the clock's, so a machine stopped for them reads every such
 * folder as unwritten at its first pass, which only says so; and a
 * session whose records this machine lost, parked or carried with
 * no process, is one the node can't be asked of and reads as
 * nobody here where its id doesn't end as its folder's name does,
 * or where the node lists it no longer and says nothing of it,
 * and this machine keeps no log or no handover of it; the
 * node is read where every socket that stands answers, so a realm
 * whose node is down with its socket gone isn't missed; and what a
 * pass read is kept at its end, so a pass stopped before it walks
 * the same folders again.
 */

import { lstatSync, readFileSync, realpathSync, rmSync } from "node:fs";
import { lstat } from "node:fs/promises";
import { basename, dirname, join, sep } from "node:path";
import { entriesUnder } from "../../core/work/set-aside/folders.ts";
import { oneLine } from "../../mesh/one-line.ts";
import { messageOf } from "../carry/message.ts";
import { isRecord } from "../record.ts";
import { writeWhole } from "../write-whole.ts";
import { laneShaped, tailOf } from "./lane.ts";
import {
	type AsideRow,
	asideUndone,
	type LaneNote,
	noteAt,
	noteKept,
	quietAgain,
	setAside,
} from "./lane-aside.ts";
import type { HeldTree } from "./lane-goes.ts";
import type { LaneRow } from "./lanes-listed.ts";

/** How long nothing must have been written in such a folder before it is set aside. */
export const UNWRITTEN_FOR_MS = 7 * 24 * 60 * 60 * 1000;

/** How long one folder's walk for its newest write may take. */
const WALKED_WITHIN_MS = 10 * 60 * 1000;

const DAY_MS = 24 * 60 * 60 * 1000;

/** The calendar day (UTC) a time falls on. */
export const dayOf = (at: number | string): string =>
	new Date(at).toISOString().slice(0, 10);

const iso = (ms: number): string => new Date(ms).toISOString();

/** What a walk for a folder's newest write found. */
export type NewestRead =
	/**
	 * The newest write found; `whole` where the walk reached every
	 * entry, and not where it stopped at the first write after the
	 * time it was asked since.
	 */
	| { readonly at: number; readonly whole: boolean }
	/** Why it wasn't read, and whether for running past its time. */
	| { readonly unread: string; readonly slow?: true };

/** When an entry was last written or changed, whichever is later. */
const writtenAt = (seen: { mtimeMs: number; ctimeMs: number }): number =>
	Math.max(seen.mtimeMs, seen.ctimeMs);

/**
 * The newest write anywhere in `folder`, itself included: the later
 * of when each entry was last written and last changed, through no
 * link. It stops at the first entry written at `since` or after,
 * which is all a caller asking whether anything was needs. Why it wasn't
 * read, where the walk couldn't list a folder, look at an entry or
 * end within its time: a walk cut short is never a whole one.
 */
export async function newestWrite(
	folder: string,
	asking: {
		readonly since: number;
		readonly now?: () => number;
		readonly withinMs?: number;
		/**
		 * That the sweep itself just moved `folder`, which changed the
		 * folder's own entry and wrote nothing in it: its own time is
		 * then read by when it was last written alone.
		 */
		readonly moved?: boolean;
	},
): Promise<NewestRead> {
	const now = asking.now ?? Date.now;
	const within = asking.withinMs ?? WALKED_WITHIN_MS;
	const began = now();
	try {
		const top = await lstat(folder);
		let at = asking.moved === true ? top.mtimeMs : writtenAt(top);
		if (at >= asking.since) return { at, whole: false };
		for await (const entry of entriesUnder(folder)) {
			at = Math.max(at, writtenAt(entry.seen));
			if (at >= asking.since) return { at, whole: false };
			if (now() - began > within) {
				return {
					unread: `its newest write wasn't read within the ${Math.round(within / 60_000)} minutes a pass walks one folder for`,
					slow: true,
				};
			}
		}
		return { at, whole: true };
	} catch (error) {
		return {
			unread: `its newest write couldn't be read (${oneLine(messageOf(error))})`,
		};
	}
}

/** What a pass before this one read and said of such a folder. */
export interface UnrecordedKnown {
	/** The newest write a pass found in it; it holds none older. */
	readonly newest?: string;
	/** When a pass first said it would be set aside, and found it so at each pass since. */
	readonly said?: string;
	/** The day (UTC) a pass last walked it past its time. */
	readonly slowOn?: string;
}

const time = (value: unknown): value is string =>
	typeof value === "string" && !Number.isNaN(Date.parse(value));

/**
 * What the file at `path` keeps of each folder, by its path. None
 * where no file is there or it doesn't read: nothing was then read
 * or said before, which keeps every folder a pass longer.
 */
export function knownRead(path: string): Map<string, UnrecordedKnown> {
	const known = new Map<string, UnrecordedKnown>();
	let kept: unknown;
	try {
		kept = JSON.parse(readFileSync(path, "utf8"));
	} catch {
		// None kept, or none this reads: nothing was said before.
		return known;
	}
	if (!isRecord(kept)) return known;
	for (const [folder, of] of Object.entries(kept)) {
		if (!isRecord(of)) continue;
		known.set(folder, {
			...(time(of.newest) ? { newest: of.newest } : {}),
			...(time(of.said) ? { said: of.said } : {}),
			...(typeof of.slowOn === "string" ? { slowOn: of.slowOn } : {}),
		});
	}
	return known;
}

/**
 * Writes what a pass read and said of each folder; answers why it
 * couldn't, or nothing. A file that can't be written is removed,
 * since what it kept from a pass before would let a folder be set
 * aside on a saying this pass meant to forget.
 */
export function knownWritten(
	path: string,
	known: ReadonlyMap<string, UnrecordedKnown>,
): string | undefined {
	try {
		writeWhole(path, `${JSON.stringify(Object.fromEntries(known))}\n`, {
			durable: true,
		});
		return undefined;
	} catch (error) {
		const unkept = `what this pass read and said of the folders no record speaks for couldn't be kept in ${path} (${oneLine(messageOf(error))})`;
		try {
			rmSync(path, { force: true });
			return `${unkept}, so a pass after this one says each anew before any is set aside`;
		} catch (stands) {
			return `${unkept}, nor could that file be removed (${oneLine(messageOf(stands))}), so what a pass before this one said still stands in it, and a folder it said may be set aside without being said anew`;
		}
	}
}

/** What setting such a folder aside reads of its machine. */
export interface UnrecordedAsking {
	/** The room's folder of trees. */
	readonly trees: string;
	/** The place folders are set aside in, on the trees' own disk. */
	readonly place: string;
	/** This machine, as a line names it. */
	readonly machine: string;
	/** Where this machine keeps the record of a hypha a line of the folder is written in, or nothing. */
	readonly record: (lane: LaneRow) => string | undefined;
	/** Why something stands in a folder, read strictly, or nothing. */
	readonly standsIn: (folder: string) => Promise<string | undefined>;
	/** The trees the work tool's record names on this machine, read whole; a throw is why they weren't. */
	readonly held: () => Promise<readonly HeldTree[]>;
	/**
	 * Why a record speaks for a session that began in a folder under
	 * this one, or nothing where none does; a throw is why the records
	 * weren't read.
	 */
	readonly spokenUnder: (folder: string) => string | undefined;
	/**
	 * Why the node speaks for a session of the folder, asked of the
	 * folder itself, or nothing where it speaks for none
	 * (`lane-unrecorded-node.ts`): each of `own`, the sessions a
	 * record names for the folder, each a record names with a folder
	 * under it, and each the node lists or this machine keeps a log
	 * of whose id ends as the folder's name does. A throw is why the
	 * node wasn't read.
	 */
	readonly nodeSpeaks: (
		folder: string,
		own: readonly string[],
	) => Promise<string | undefined>;
	/**
	 * The newest write in a folder, stopping at the first at `since` or
	 * after; `moved` where the sweep itself just moved the folder, whose
	 * own entry that changed.
	 */
	readonly newest: (
		folder: string,
		since: number,
		moved?: boolean,
	) => Promise<NewestRead>;
	/** Writes a line in the Journey of the hypha whose record is given. */
	readonly journal: (record: string, line: string) => boolean;
	/** When a folder set aside goes, as a line ends "It goes whole". */
	readonly goes: string;
	/** How a living session asks for the folder of this name back, in a sentence. */
	readonly back: (name: string) => string;
	readonly now: () => number;
	readonly unwrittenMs?: number;
}

/** Whether such a folder may be set aside now, as one pass read it. */
export type UnrecordedRead =
	| {
			readonly due: true;
			/** The newest write in it, from a walk that reached every entry. */
			readonly newest: number;
			readonly why: string;
	  }
	| {
			readonly due: false;
			readonly why: string;
			/** The newest write found, where the walk found one or a pass before did. */
			readonly newest?: number;
			/** That the walk ran past its time. */
			readonly slow?: true;
	  };

/** Whether `folder` is a real folder of this account's right in `trees`, of a lane's shape, at that very path. */
function ownLane(folder: string, trees: string): boolean {
	if (dirname(folder) !== trees || !laneShaped(basename(folder))) return false;
	try {
		const at = lstatSync(folder);
		if (!at.isDirectory()) return false;
		if (process.getuid !== undefined && at.uid !== process.getuid()) {
			return false;
		}
		return realpathSync(folder) === folder;
	} catch {
		// Gone, or not to be looked at: no folder of this account's to move.
		return false;
	}
}

/** `path` as the disk has it, or as it is written where it can't be asked. */
function onDisk(path: string): string {
	try {
		return realpathSync(path);
	} catch {
		// Gone or out of reach: compared as written.
		return path;
	}
}

/** Why a tree a session holds keeps `folder`, or why the trees weren't read; nothing where none lies in it. */
async function heldIn(
	asking: UnrecordedAsking,
	folder: string,
): Promise<string | undefined> {
	let trees: readonly HeldTree[];
	try {
		trees = await asking.held();
	} catch (error) {
		return `who holds a tree in it wasn't read (${oneLine(messageOf(error))})`;
	}
	for (const tree of trees) {
		const path = onDisk(tree.path);
		if (path !== folder && !path.startsWith(folder + sep)) continue;
		const [session] = tree.sessions;
		if (session !== undefined) {
			return `the work tool's record says session ${session} holds the tree at ${tree.path}, which lies in it; once that tree is released or taken, a pass reads the folder afresh`;
		}
	}
	return undefined;
}

/** The newest write in the folder at `path`, a walk that throws being one that wasn't read. */
async function newestIn(
	asking: UnrecordedAsking,
	path: string,
	since: number,
	moved?: boolean,
): Promise<NewestRead> {
	try {
		return await asking.newest(path, since, moved);
	} catch (error) {
		return {
			unread: `its newest write couldn't be read (${oneLine(messageOf(error))})`,
		};
	}
}

/** Why the node speaks for a session of `folder`, a reading that fails speaking for one. */
async function nodeSpoken(
	asking: UnrecordedAsking,
	lane: LaneRow,
): Promise<string | undefined> {
	try {
		return await asking.nodeSpeaks(
			lane.folder,
			lane.sessions.map((one) => one.id),
		);
	} catch (error) {
		return `the node wasn't read of the sessions that may be its own (${oneLine(messageOf(error))})`;
	}
}

/** Who stands in the folder at `path`, a reading that fails standing for somebody. */
async function standing(
	asking: UnrecordedAsking,
	path: string,
): Promise<string | undefined> {
	try {
		return await asking.standsIn(path);
	} catch (error) {
		return `this machine couldn't say who stands in it (${oneLine(messageOf(error))})`;
	}
}

/**
 * Whether the folder `lane` names, which no record speaks for, may
 * be set aside now: every reading of {@link UnrecordedAsking} made
 * afresh, but for a newest write a pass before found inside the
 * seven days, which is taken as read until they could have passed.
 * It never throws, and what wasn't read keeps the folder, with why.
 */
export async function unrecordedRead(
	asking: UnrecordedAsking,
	lane: LaneRow,
	known: UnrecordedKnown = {},
): Promise<UnrecordedRead> {
	const kept = (why: string, more: { newest?: number; slow?: true } = {}) => ({
		due: false as const,
		why,
		...more,
	});
	const { folder } = lane;
	if (lane.unrecorded !== true || lane.is !== "not known") {
		return kept("a record speaks for it");
	}
	if (!ownLane(folder, asking.trees)) {
		return kept(
			"it is no real folder of this account's right under the room's trees at that path",
		);
	}
	const held = await heldIn(asking, folder);
	if (held !== undefined) return kept(held);
	let spoken: string | undefined;
	try {
		spoken = asking.spokenUnder(folder);
	} catch (error) {
		spoken = `whether a record speaks for a session that began under it wasn't read (${oneLine(messageOf(error))})`;
	}
	if (spoken !== undefined) return kept(spoken);
	const now = asking.now();
	const unwritten = asking.unwrittenMs ?? UNWRITTEN_FOR_MS;
	const days = Math.round(unwritten / DAY_MS);
	const since = now - unwritten;
	const written = (at: number, how: string) =>
		kept(
			`something was written in it on ${iso(at)}, ${how}, and it is set aside only once nothing was written in it for over ${days} days`,
			{ newest: at },
		);
	const before =
		known.newest === undefined ? Number.NaN : Date.parse(known.newest);
	// A time after now is no reading to rest on: the entry that bore it
	// may be gone or mended, and it would keep the folder unread for as
	// long as it is dated ahead.
	if (before >= since && before <= now) {
		return written(before, "as a pass before this one read");
	}
	if (known.slowOn === dayOf(now)) {
		return kept(
			"a pass walked it past its time today already, and it is walked once a day",
			{ slow: true, ...(Number.isNaN(before) ? {} : { newest: before }) },
		);
	}
	const read = await newestIn(asking, folder, since);
	if ("unread" in read) {
		return kept(read.unread, {
			...(read.slow === true ? { slow: true as const } : {}),
			...(Number.isNaN(before) ? {} : { newest: before }),
		});
	}
	if (!Number.isFinite(read.at)) {
		return kept("its newest write read as no time at all");
	}
	if (read.at >= since) return written(read.at, "as this pass read");
	if (!read.whole) {
		return kept("the walk for its newest write stopped before its end", {
			newest: read.at,
		});
	}
	const stood = await standing(asking, folder);
	if (stood !== undefined) return kept(stood, { newest: read.at });
	const spoke = await nodeSpoken(asking, lane);
	if (spoke !== undefined) return kept(spoke, { newest: read.at });
	return {
		due: true,
		newest: read.at,
		why: `no record on this machine speaks for it (${lane.why}), nothing was written in it since ${iso(read.at)}, over ${days} days, and nothing stands in it`,
	};
}

/** What came of setting such a folder aside. */
export type UnrecordedWent =
	| {
			readonly kind: "aside";
			readonly at: string;
			readonly note: string;
			readonly why: string;
			/** Whether a hypha's Journey says so; not where this machine keeps no record to say it in. */
			readonly said: boolean;
			/**
			 * Why it should have been put back, and why it couldn't be:
			 * it lies aside all the same.
			 */
			readonly unput?: { readonly why: string; readonly since: string };
	  }
	| { readonly kind: "stays"; readonly why: string };

/** Whether the Journey of the hypha at `record` took `lines` as one, a throw being that it didn't. */
function saidOrNot(
	asking: UnrecordedAsking,
	record: string,
	lines: readonly string[],
): boolean {
	try {
		return asking.journal(record, lines.join(" "));
	} catch {
		// Unsaid: the answer says the Journey holds no line of it.
		return false;
	}
}

/** What a note says is owed while the readings made once a folder is moved aren't finished. */
const OWED_READINGS =
	"the readings a pass makes once it is moved, of its writes and of who stands in it, weren't finished";

/** How the row of a folder a pass put back begins. */
const PUT_BACK = "put back where it stood";

/**
 * What came of a folder set aside whose note says it is still to be
 * put back where it stood, or nothing for any other: a pass puts it
 * back, and where it can't be its quiet days begin again, so it
 * never goes while its note says so. A pass stopped between the
 * move and its readings leaves such a note, as does a putting back
 * that failed. It goes back only to its own name right under
 * `trees`, where a pass moved it from: a note that says it stood
 * anywhere else is no note a pass wrote, and moves nothing.
 */
export function owedBack(
	place: string,
	trees: string,
	row: AsideRow,
	now: number,
): string | undefined {
	const { note } = row;
	if (note?.unrecorded !== true || note.owed === undefined) return undefined;
	if (row.is === "going") return undefined;
	const since =
		note.stood === join(trees, row.name)
			? asideUndone(row.at, noteAt(place, row.name), note.stood)
			: `its note says it stood at ${note.stood}, which is not its own name under ${trees}`;
	if (since === undefined) {
		return `${PUT_BACK} at ${note.stood}: ${note.owed}`;
	}
	const unsaid = quietAgain(place, row, now);
	return `kept aside: it is to be put back where it stood (${note.owed}) and ${since}, ${unsaid === undefined ? "so its quiet days begin again" : `and its note couldn't be written to begin its quiet days again (${unsaid})`}`;
}

/**
 * Puts back each folder of `asides` whose note says it is still to
 * be ({@link owedBack}), saying in its row what came of it, and
 * answers which rows those were, and where each one it put back
 * stands again. A pass does this before anything
 * else it does with a folder, whatever it can read of the machine
 * then and however many it has moved: such a folder was moved
 * before the readings that let it go were finished. A pass that
 * stands down for `down` moves none, and its rows say so: the
 * rows it answers are the pass's to leave as they are, whatever
 * the machine says later in it.
 */
export function owedAllBack(
	at: {
		readonly place: string | undefined;
		readonly trees: string;
		readonly down: string | undefined;
	},
	asides: AsideRow[],
	now: number,
): { readonly rows: ReadonlySet<number>; readonly back: readonly string[] } {
	const settled = new Set<number>();
	const back: string[] = [];
	const { place, trees, down } = at;
	if (place === undefined) return { rows: settled, back };
	for (const [index, row] of asides.entries()) {
		const { note } = row;
		if (note?.unrecorded !== true || note.owed === undefined) continue;
		if (row.is === "going") continue;
		const came =
			down === undefined
				? owedBack(place, trees, row, now)
				: `kept aside: it is to be put back where it stood (${note.owed}), and this pass moves none (${down})`;
		if (came === undefined) continue;
		asides[index] = { ...row, came };
		settled.add(index);
		if (came.startsWith(PUT_BACK)) back.push(note.stood);
	}
	return { rows: settled, back };
}

/**
 * Sets the folder `lane` names aside whole with its note, for what
 * `read` found due; answers where it lies, or why it stays where it
 * stood. Once it is moved it is walked again for a write since the
 * seven days, and who stands in it is asked again, where it stood
 * and where it lies: either puts it back, as does a Journey that
 * doesn't take the line, where this machine keeps the record of a
 * hypha to say it in. Until those are made its note says it is
 * still to be put back, so a pass stopped among them leaves a
 * folder the next puts back ({@link owedBack}). Where it can't be
 * put back it lies aside, its note saying why it was to be, and
 * the answer says so. It never throws.
 */
export async function unrecordedAside(
	asking: UnrecordedAsking,
	lane: LaneRow,
	read: Extract<UnrecordedRead, { due: true }>,
): Promise<UnrecordedWent> {
	const { folder } = lane;
	const name = basename(folder);
	const stays = (why: string): UnrecordedWent => ({ kind: "stays", why });
	try {
		if (!ownLane(folder, asking.trees)) {
			return stays(
				"it is no real folder of this account's right under the room's trees at that path",
			);
		}
		const record = asking.record(lane);
		const session =
			lane.sessions.find((one) => tailOf(one.id) === tailOf(name)) ??
			lane.sessions[0];
		const at = iso(asking.now());
		const note: LaneNote = {
			stood: folder,
			machine: asking.machine,
			session: session?.id ?? "",
			whose:
				lane.sessions.length === 0
					? lane.why
					: lane.sessions
							.map((one) => `${one.id} ${one.is} (${one.by})`)
							.join("; "),
			...(record === undefined ? {} : { record }),
			why: read.why,
			movedAt: at,
			quietSince: at,
			...(lane.bytes === undefined ? {} : { bytes: lane.bytes }),
			...(lane.more === true ? { more: true } : {}),
			back: asking.back(name),
			unrecorded: true,
		};
		const set = setAside(folder, asking.place, name, {
			...note,
			owed: OWED_READINGS,
		});
		if ("why" in set) return stays(set.why);
		const back = (why: string): UnrecordedWent => {
			const since = asideUndone(set.at, set.note, folder);
			if (since === undefined) return stays(why);
			try {
				noteKept(asking.place, name, { ...note, owed: why });
			} catch {
				// Its note says it is owed all the same, for the readings.
			}
			// It lies aside though it shouldn't: said where it can be, and
			// answered as what it is, never as a folder kept where it stood.
			const said =
				record !== undefined &&
				saidOrNot(asking, record, [
					`The folder ${folder} on ${asking.machine} is moved aside whole to ${set.at}, on the same disk, with a note beside it at ${set.note} of where it stood: ${read.why}.`,
					`It was to be put back (${why}) and couldn't be (${since}), so it lies there. Nothing of it is captured in this record. Each pass of the sweep tries to put it back, and it never goes while it is to be. ${asking.back(name)}`,
				]);
			return {
				kind: "aside",
				...set,
				why: read.why,
				said,
				unput: { why, since },
			};
		};
		// From here it lies aside: whatever fails puts it back.
		try {
			if (!lstatSync(set.at).isDirectory()) {
				return back("what stood there when it was moved was no real folder");
			}
			// No name reaches it now, so what this walk reads is all that
			// was written in it: a write since the first walk passed its
			// entry shows here.
			const since = asking.now() - (asking.unwrittenMs ?? UNWRITTEN_FOR_MS);
			const again = await newestIn(asking, set.at, since, true);
			if ("unread" in again) {
				return back(`once it was moved, ${again.unread}`);
			}
			if (!(again.at < since) || !again.whole) {
				return back(
					`something was written in it on ${iso(again.at)}, as a walk made once it was moved read`,
				);
			}
			const stood =
				(await standing(asking, folder)) ?? (await standing(asking, set.at));
			if (stood !== undefined) return back(stood);
			// Its readings are made: its note says it is owed no longer.
			noteKept(asking.place, name, note);
			if (record === undefined) {
				return { kind: "aside", ...set, why: read.why, said: false };
			}
			const said = asking.journal(
				record,
				`The folder ${folder} on ${asking.machine} is moved aside whole to ${set.at}, on the same disk, with a note beside it at ${set.note} of where it stood: ${read.why}. Nothing of it is captured in this record. It goes whole ${asking.goes}. ${asking.back(name)}`,
			);
			if (!said) {
				return back(
					"its hypha's Journey didn't take the line that it is moved aside",
				);
			}
			return { kind: "aside", ...set, why: read.why, said: true };
		} catch (error) {
			return back(oneLine(messageOf(error)));
		}
	} catch (error) {
		return stays(oneLine(messageOf(error)));
	}
}
