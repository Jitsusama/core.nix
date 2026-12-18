/**
 * One pass of the machine's sweep over the folders a start made
 * sessions under a room's trees.
 *
 * A session's end takes its own folder (`lane-goes.ts`), but the
 * folders of sessions that ended before a harness holding that rule
 * ran on their machine still stand: 135 of them on 30 machines on 17
 * December 2026. Nothing listed them, so nobody could say which were
 * an ended session's, and nothing took one.
 *
 * A pass lists every folder of a lane's shape there, a line each:
 * its sessions and how each stands by the node's and the harness's
 * records (`lanes-listed.ts`), what stands in it, and its bytes. The
 * list is written before anything is taken and again once the pass
 * has taken, each line then saying what came of its folder. Then:
 *
 * - an ended session's folder that nobody stands in is taken as a
 *   session's end takes one, moved aside whole and captured first
 *   (`lane-goes.ts`), a few a pass;
 * - one of those that holds more than a capture keeps, which a take
 *   would leave at every pass, is set aside whole with a note of
 *   where it stood and whose it was, and from then on is listed among
 *   the folders set aside: the work its repositories hold that no
 *   remote has is kept whole and read back at the first pass that
 *   finds it with none kept, and it goes whole once its quiet days
 *   have passed and that work is kept afresh, a few a pass, its days
 *   begun again where something stands in it, and a living session
 *   that asks gets it back (`lane-aside.ts`);
 * - a keep of that work past the days nothing takes it for is named,
 *   and taken by a pass a day or more after, a few a pass
 *   (`lane-aside-keep-goes.ts`), and the rows of who asked a folder
 *   back are dropped once the folder lies nowhere
 *   (`lane-asked-back.ts`): neither by a pass that stands down;
 * - a living session's folder is left, and that session is told so
 *   by its address, once, kept in a file beside the list: of several
 *   living sessions that began in one, the one the folder is named
 *   for, else the oldest (`lanes-pass-told.ts`);
 * - a folder whose sessions can't be told, or whose records or node
 *   couldn't be read whole, is left and listed as not known;
 * - one of those that no record speaks for, which no record ever
 *   will, is set aside whole with a note once nothing was written
 *   in it for seven days and nothing stands in it, on a pass whose
 *   node answered (`lane-unrecorded.ts`), a few a pass, and only
 *   once a pass on an earlier day said that it would be
 *   (`lanes-pass-unrecorded.ts`). One so set aside doesn't go
 *   while a folder lies at its name again.
 *
 * No ended or living session's folder goes by its age or its size.
 * A folder no record speaks for is set aside by the age of its
 * newest write, and a folder set aside and noted goes by the days
 * its note counts. Every reading that fails keeps: processes that couldn't be read stand in every folder, a
 * list that couldn't be written takes nothing and is said in the
 * pass's line whatever else it says, and a line a session didn't get
 * is said at the next pass. A pass whose records or node couldn't be
 * read whole says why in its line, counts no bytes, since it can take
 * nothing and so holds its runner no longer than the reading took,
 * and tells no session, leaving the file of who was told as it is.
 *
 * Known wrong: of several living sessions that began in a folder
 * only one is told, which may not be the one that still works there;
 * and a session that began in a folder under it, not in the folder
 * itself, is no session of the folder's, and keeps it only while it
 * lives or is held for its restore.
 */

import { lstatSync, readdirSync, renameSync, rmSync } from "node:fs";
import { join } from "node:path";
import type { Standing } from "../../core/work/node-stands.ts";
import { oneLine } from "../../mesh/one-line.ts";
import { messageOf } from "../carry/message.ts";
import { removeNamedIn } from "../files/remove-tree.ts";
import { writeWhole } from "../write-whole.ts";
import { laneShaped, liesAt } from "./lane.ts";
import {
	type AsideKept,
	type AsideRow,
	type AsideWent,
	asidesRead,
	GOES_MARK,
	keptSaid,
	notesAloneCleared,
	quietAgain,
	quietDayCounted,
	UNKEPT_CAME,
} from "./lane-aside.ts";
import { LINKED_WITHIN } from "./lane-aside-door.ts";
import { type KeepsWent, keepsSaid } from "./lane-aside-keep-goes.ts";
import { type RowsDropped, rowsSaid } from "./lane-asked-back.ts";
import type { LaneWent } from "./lane-goes.ts";
import { owedAllBack } from "./lane-unrecorded.ts";
import {
	type LaneJudged,
	type LaneRow,
	laneJudged,
	laneLine,
	type SessionRead,
} from "./lanes-listed.ts";
import { tellLiving } from "./lanes-pass-told.ts";
import {
	type UnrecordedCounted,
	type UnrecordedPassing,
	unrecordedBegun,
	unrecordedCounted,
	unrecordedPassed,
	unrecordedSaid,
} from "./lanes-pass-unrecorded.ts";

/**
 * How many folders one pass takes unless told. One a take left where
 * it stood counts for none, so those a capture refuses at every pass
 * never keep the pass from the folders listed after them.
 */
const TAKEN_A_PASS = 6;

/** How long from its start a pass goes on starting takes unless told. */
const TAKES_WITHIN_MS = 20 * 60 * 1000;

/** What a pass did with what outlasts a folder set aside. */
export interface KeptPassed {
	/** The place keeps are made in, and what came of those in it. */
	readonly place: string;
	readonly keeps: KeepsWent;
	/** The rows dropped of who asked back a folder that lies nowhere now. */
	readonly rows: RowsDropped;
}

/** A session a folder's records name, before the node is asked of it. */
export type SessionNamed = Omit<SessionRead, "node">;

/** What a pass is given. A string in a reading's place is why it wasn't read whole. */
export interface LanesPassAsk {
	/** The room's folder of trees. */
	readonly trees: string;
	/** The file the list is written to, beside the sweep's log. */
	readonly listAt: string;
	/** The file that keeps which sessions were told of which folders. */
	readonly toldAt: string;
	/** This machine, as a line names it. */
	readonly machine: string;
	/** The sessions the records name as having begun in each folder. */
	readonly sessions: (
		folders: readonly string[],
	) => Promise<ReadonlyMap<string, readonly SessionNamed[]> | string>;
	/** How the node says each session stands, every one asked of answered. */
	readonly node: (
		ids: readonly string[],
	) => Promise<ReadonlyMap<string, Standing> | string>;
	/** The folders a process or a session on the mesh stands in, or nothing where that can't be read. */
	readonly busy: (
		folders: readonly string[],
	) => Promise<ReadonlySet<string> | undefined>;
	/** Why something stands in a folder by the machine's records, read strictly, or nothing. */
	readonly standsIn: (folder: string) => Promise<string | undefined>;
	/** The bytes a folder holds, and whether it holds more than were counted. */
	readonly measured: (
		folder: string,
	) => Promise<{ readonly bytes: number; readonly more: boolean }>;
	/** Takes an ended session's folder, after its capture, or sets it aside whole. */
	readonly take: (lane: LaneRow) => Promise<LaneWent>;
	/** The folders set aside for holding more than a capture keeps; none are read where left out. */
	readonly asides?: {
		readonly place: string;
		/** Keeps the git work of one whose note names none kept; none is kept early where left out. */
		readonly keeps?: (row: AsideRow) => Promise<AsideKept>;
		/** Takes one whose quiet days have passed, or finishes a removal begun. */
		readonly goes: (row: AsideRow) => Promise<AsideWent>;
		/**
		 * Names and takes the keeps past their days and drops the rows
		 * of folders that lie nowhere, asked only of a pass that doesn't
		 * stand down and given how it is asked whether it does, before
		 * each take; neither where left out.
		 */
		readonly kept?: (
			standsDown: LanesPassAsk["standsDown"],
		) => Promise<KeptPassed>;
		readonly quietMs?: number;
	};
	/**
	 * What setting aside a folder no record speaks for reads of the
	 * machine; none is read, said or set aside where left out.
	 */
	readonly unrecorded?: UnrecordedPassing;
	/** Says `text` to the session at `address`; answers why it wasn't said, or nothing. */
	readonly say: (address: string, text: string) => Promise<string | undefined>;
	/** Why no folder is taken now, or nothing where one may be. */
	readonly standsDown: () => Promise<string | undefined>;
	readonly most?: number;
	readonly withinMs?: number;
	readonly now?: () => number;
}

/** What one pass counted, those of the folders not known that no record speaks for among it. */
export interface LanesPassed extends UnrecordedCounted {
	readonly listAt: string;
	readonly listed: number;
	/** The folders of ended sessions, those something stands in among them. */
	readonly ended: number;
	readonly taken: number;
	/** The bytes the folders taken held, as far as they were counted. */
	readonly takenBytes: number;
	/** The ended sessions' folders set aside whole this pass, and the bytes they held. */
	readonly asided: number;
	readonly asidedBytes: number;
	/** The folders that lay set aside as the pass began, and those of them that went now. */
	readonly asideStood: number;
	readonly asideGone: number;
	readonly asideGoneBytes: number;
	/** Those whose git work was kept whole now, the bytes kept, and those whose couldn't be. */
	readonly asideKept: number;
	readonly asideKeptBytes: number;
	readonly asideUnkept: number;
	/**
	 * Those of them kept aside for a tree linked to a store in the same
	 * folder, which no pass reads until the folder is given back: the
	 * one kind that never goes by its days.
	 */
	readonly asideUnkeptForGood: number;
	/** Why the folders set aside couldn't be listed. */
	readonly asideUnread?: string;
	/** What came of the keeps and of the rows of who asked a folder back, or why neither was judged. */
	readonly keeps?: KeptPassed | string;
	/** The ended sessions' folders a take left, and why the first was. */
	readonly kept: number;
	/** The bytes those hold, and whether any holds more than were counted. */
	readonly keptBytes: number;
	readonly keptOver: boolean;
	readonly firstKept?: string;
	/** The ended sessions' folders something stands in. */
	readonly stood: number;
	readonly lives: number;
	/** The living sessions told this pass. */
	readonly told: number;
	readonly unknown: number;
	/** Why the records or the node weren't read whole, which leaves every folder not known. */
	readonly unread?: string;
	/** Why the list couldn't be written, which takes nothing. */
	readonly unwritten?: string;
	/** Why the pass took no more, where folders that may go were left. */
	readonly notTaken?: string;
}

/** What a list says stands in a folder nobody stands in. */
const NOBODY = "nobody";

/** The folders of a lane's shape right in `trees`, real folders alone. */
function lanesIn(trees: string): string[] {
	return readdirSync(trees)
		.filter(laneShaped)
		.sort()
		.map((name) => join(trees, name))
		.filter((path) => {
			try {
				return lstatSync(path).isDirectory();
			} catch {
				// Gone since it was listed: no folder to say anything of.
				return false;
			}
		});
}

/** `read`'s answer, a throw read as why it wasn't read. */
async function whole<T>(read: () => Promise<T | string>): Promise<T | string> {
	try {
		return await read();
	} catch (error) {
		return oneLine(messageOf(error));
	}
}

/**
 * Each folder judged by what the records and the node say of its
 * sessions, and why those weren't read whole, where they weren't.
 */
async function judgedAll(
	ask: LanesPassAsk,
	folders: readonly string[],
): Promise<{
	readonly lanes: LaneJudged[];
	readonly unread?: string;
	/** Whether the node was asked of any session. */
	readonly asked: boolean;
}> {
	const named = await whole(() => ask.sessions(folders));
	const of = (folder: string) =>
		typeof named === "string" ? [] : (named.get(folder) ?? []);
	const ids = [...new Set(folders.flatMap((one) => of(one).map((s) => s.id)))];
	const node =
		ids.length === 0
			? new Map<string, Standing>()
			: await whole(() => ask.node(ids));
	const unsaid =
		typeof node === "string" ? undefined : ids.find((id) => !node.has(id));
	const unread =
		typeof named === "string"
			? named
			: typeof node === "string"
				? node
				: unsaid === undefined
					? undefined
					: `the node's answer says nothing of session ${unsaid}, which it was asked of`;
	const lanes = folders.map((folder) =>
		laneJudged(
			folder,
			of(folder).map((one) => {
				const said = typeof node === "string" ? undefined : node.get(one.id);
				return { ...one, ...(said === undefined ? {} : { node: said }) };
			}),
			unread,
		),
	);
	return {
		lanes,
		asked: ids.length > 0,
		...(unread === undefined ? {} : { unread }),
	};
}

/** What a list says stands in `lane`. */
async function standsSaid(
	ask: LanesPassAsk,
	lane: LaneJudged,
	busy: ReadonlySet<string> | undefined,
): Promise<string> {
	if (busy === undefined) return "not read";
	if (busy.has(lane.folder)) return "a process, or a session on the mesh";
	if (lane.is === "lives") return "a living session";
	if (lane.is !== "ended") return "no process or session on the mesh";
	try {
		return (await ask.standsIn(lane.folder)) ?? NOBODY;
	} catch {
		// Who stands there couldn't be asked, which is no nobody.
		return "not read";
	}
}

/** The line of a folder set aside, its parts apart by tabs. */
function asideLine(row: AsideRow): string {
	const { note } = row;
	const bytes =
		note?.bytes === undefined
			? "bytes not counted"
			: `${note.more ? "over " : ""}${note.bytes} bytes`;
	return [
		row.at,
		"set aside",
		bytes,
		note === undefined
			? "whose: not told"
			: `whose: ${note.session === "" ? "no session's that a record names" : `session ${note.session}'s`}, stood at ${note.stood}, moved ${note.movedAt} since ${note.why}`,
		row.says,
		...(note === undefined ? [] : [keptSaid(note)]),
		...(row.came === undefined ? [] : [row.came]),
	].join("\t");
}

/** The list as a file's text: what it is, then a line a folder. */
function listText(
	ask: LanesPassAsk,
	rows: readonly LaneRow[],
	asides: readonly AsideRow[],
	at: number,
): string {
	return `${[
		`# ${ask.machine}: the folders a start made sessions under ${ask.trees}, as a sweep's pass read them at ${new Date(at).toISOString()}.`,
		"# A line a folder, its parts apart by tabs: the folder; ended, lives or not known; its bytes; the sessions its records name and how each stands; what stands in it; why it is so; and what came of it this pass. A folder not known that no record speaks for is kept with why, would be set aside, or is set aside whole.",
		...rows.map(laneLine),
		...(ask.asides === undefined
			? []
			: [
					`# The folders set aside whole in ${ask.asides.place}, an ended session's for holding more than a capture keeps and one no record speaks for for lying unwritten seven days: the folder; set aside; its bytes as its note says; whose it was; how its quiet days stand; how its git work is kept; and what came of it this pass.`,
					...asides.map(asideLine),
				]),
	].join("\n")}\n`;
}

/** Writes the list; answers why it couldn't be written, or nothing. */
function listWritten(
	ask: LanesPassAsk,
	rows: readonly LaneRow[],
	asides: readonly AsideRow[],
	at: number,
): string | undefined {
	try {
		writeWhole(ask.listAt, listText(ask, rows, asides, at));
		return undefined;
	} catch (error) {
		return `its list couldn't be written to ${ask.listAt} (${oneLine(messageOf(error))})`;
	}
}

/** What a list says came of a folder a take was asked of. */
function cameOf(went: LaneWent): string {
	if (went.kind === "went") {
		return `taken: what was only in it is kept at ${went.capture}`;
	}
	if (went.kind === "aside") {
		return `set aside whole at ${went.at}, its note at ${went.note}: ${went.why}`;
	}
	return `kept: ${went.kind === "stays" ? went.why : "it is no real folder of this account's at that path"}`;
}

/** The folders set aside as a pass begins, or why they couldn't be listed. */
function asidesNow(
	ask: LanesPassAsk,
	at: number,
): { readonly rows: AsideRow[]; readonly unread?: string } {
	if (ask.asides === undefined) return { rows: [] };
	try {
		return { rows: asidesRead(ask.asides.place, at, ask.asides.quietMs) };
	} catch (error) {
		return { rows: [], unread: oneLine(messageOf(error)) };
	}
}

/** What a list says of a folder set aside that a process, or a session on the mesh, stands in. */
const ASIDE_STOOD_IN = "a process, or a session on the mesh, stands in it";

/** What a list says of a folder set aside as one no record spoke for, while a folder lies at its name. */
const NAME_TAKEN =
	"a folder lies where it stood, and whoever made that one may ask for this one back";

/**
 * One pass: lists every session folder under the room's trees and
 * every one set aside, takes the ended sessions' that nobody stands
 * in or sets them aside, takes those set aside whose quiet days have
 * passed, tells the living sessions of theirs, and answers what it
 * counted. It throws only where the trees can't be listed.
 */
export async function lanesPass(ask: LanesPassAsk): Promise<LanesPassed> {
	const now = ask.now ?? Date.now;
	const began = now();
	const down = await whole(ask.standsDown);
	const aside = asidesNow(ask, began);
	const asides = aside.rows;
	// First of all, before a reading that may fail or take the pass's
	// minutes: a folder still to be put back goes back, so it is listed
	// where it stood, and the sayings leave the file.
	const owed = owedAllBack(
		{ place: ask.asides?.place, trees: ask.trees, down },
		asides,
		began,
	);
	const begun = unrecordedBegun(ask.unrecorded, down, owed.back);
	const {
		lanes: judged,
		unread,
		asked,
	} = await judgedAll(ask, lanesIn(ask.trees));
	const read = unread === undefined;
	const busy = await ask
		.busy([...judged.map((one) => one.folder), ...asides.map((one) => one.at)])
		.catch(() => undefined);
	for (const [at, row] of asides.entries()) {
		if (busy === undefined) {
			asides[at] = {
				...row,
				says: `${row.says}; who stands in it wasn't read`,
			};
		} else if (busy.has(row.at)) {
			asides[at] = { ...row, says: `${row.says}; ${ASIDE_STOOD_IN}` };
		}
	}
	const rows: LaneRow[] = [];
	for (const lane of judged) {
		const size = read
			? await ask.measured(lane.folder).catch(() => undefined)
			: undefined;
		rows.push({
			...lane,
			stands: await standsSaid(ask, lane, busy),
			...(size === undefined ? {} : size),
		});
	}
	const ended = rows.filter((one) => one.is === "ended");
	const may = ended.filter((one) => one.stands === NOBODY);
	const unlisted = listWritten(ask, rows, asides, began);
	/** Why a pass that has taken `done` begins no other take now, or nothing. */
	const mayNot = async (done: number): Promise<string | undefined> => {
		const most = ask.most ?? TAKEN_A_PASS;
		if (done >= most) {
			return `a pass takes ${most} at most, and a pass after this one goes on`;
		}
		if (now() - began > (ask.withinMs ?? TAKES_WITHIN_MS)) {
			return "this pass ran past the minutes it takes in, and a pass after this one goes on";
		}
		return whole(ask.standsDown);
	};
	let notTaken = unlisted;
	let taken = 0;
	let takenBytes = 0;
	let asided = 0;
	let asidedBytes = 0;
	let kept = 0;
	let keptBytes = 0;
	let keptOver = false;
	let firstKept: string | undefined;
	for (const lane of may) {
		if (notTaken !== undefined) break;
		notTaken = await mayNot(taken + asided);
		if (notTaken !== undefined) break;
		const went = await ask.take(lane).catch(
			(error: unknown): LaneWent => ({
				kind: "stays",
				why: oneLine(messageOf(error)),
				said: false,
			}),
		);
		const came = cameOf(went);
		rows[rows.indexOf(lane)] = { ...lane, came };
		if (went.kind === "went") {
			taken += 1;
			takenBytes += lane.bytes ?? 0;
		} else if (went.kind === "aside") {
			asided += 1;
			asidedBytes += lane.bytes ?? 0;
		} else {
			kept += 1;
			keptBytes += lane.bytes ?? 0;
			keptOver ||= lane.more === true || lane.bytes === undefined;
			firstKept ??= came.slice("kept: ".length);
		}
	}
	// A list not written takes nothing, and says nothing would go either.
	const unrecorded = await unrecordedPassed(ask, rows, {
		busy,
		nodeAsked: asked,
		began,
		withinMs: ask.withinMs ?? TAKES_WITHIN_MS,
		mayNot,
		unlisted,
		begun,
	});
	let asideGone = 0;
	let asideGoneBytes = 0;
	let asideKept = 0;
	let asideKeptBytes = 0;
	let asideUnkept = 0;
	let asideUnkeptForGood = 0;
	let keptPassed: KeptPassed | string | undefined;
	/** Counts a folder whose git work couldn't be kept, by why its row says. */
	const unkept = (came: string | undefined) => {
		asideUnkept += 1;
		if (came?.includes(LINKED_WITHIN)) asideUnkeptForGood += 1;
	};
	for (const [at, listed] of asides.entries()) {
		let row = listed;
		if (ask.asides === undefined || unlisted !== undefined) break;
		if (row.is === "unnoted" || busy === undefined || owed.rows.has(at)) {
			continue;
		}
		if ((await mayNot(asideGone)) !== undefined) break;
		// A folder no record spoke for was set aside on the reading that
		// nobody's work is in it; a folder at its name again says somebody
		// began there since, who can't be given it back while that one lies
		// there. One that can't be looked at counts as lying there.
		const nameTaken =
			row.note?.unrecorded === true && liesAt(row.note.stood) !== false;
		if (busy.has(row.at) || nameTaken) {
			// Its days begin again from this pass, whether or not they had passed.
			const unsaid = quietAgain(ask.asides.place, row, began);
			const came = `kept aside: ${busy.has(row.at) ? ASIDE_STOOD_IN : NAME_TAKEN}, ${unsaid === undefined ? "so its quiet days begin again" : `and its note couldn't be written to begin its quiet days again (${unsaid})`}`;
			asides[at] = { ...row, came };
			continue;
		}
		// Its git work is kept as soon as a pass finds it with none kept,
		// well before its days have passed. Where they already have, it
		// still doesn't go at the pass that first keeps it: the line that
		// says where its work is kept stands a pass before the folder goes.
		let keptNow = false;
		if (
			ask.asides.keeps !== undefined &&
			row.is !== "going" &&
			row.note?.kept === undefined
		) {
			const kept = await ask.asides.keeps(row).catch(
				(error: unknown): AsideKept => ({
					row: { ...row, came: `kept aside: ${oneLine(messageOf(error))}` },
				}),
			);
			row = kept.row;
			asides[at] = row;
			keptNow = true;
			if (kept.work === undefined) unkept(row.came);
			if (kept.fresh) {
				asideKept += 1;
				asideKeptBytes += kept.work?.keep?.bytes ?? 0;
			}
		}
		// A day this pass found nothing standing in it is counted in its
		// note, once a calendar day: only counted days make it due.
		const counted = quietDayCounted(
			ask.asides.place,
			row,
			began,
			ask.asides.quietMs,
		);
		asides[at] =
			row.came === undefined ? counted : { ...counted, came: row.came };
		// One whose work this pass couldn't keep is asked again by the next.
		if (counted.is === "waits" || row.came?.startsWith("kept aside")) continue;
		if (keptNow) {
			asides[at] = {
				...counted,
				came: `${row.came === undefined ? "" : `${row.came}; `}its quiet days have passed, and it goes at a pass after this one, the first to ask for its git work`,
			};
			continue;
		}
		const went = await ask.asides.goes(counted).catch(
			(error: unknown): AsideWent => ({
				went: false,
				came: `kept aside: ${oneLine(messageOf(error))}`,
			}),
		);
		asides[at] = { ...counted, came: went.came };
		if (went.came.startsWith(UNKEPT_CAME)) unkept(went.came);
		if (went.went) {
			asideGone += 1;
			asideGoneBytes += row.note?.bytes ?? 0;
		}
	}
	if (
		ask.asides !== undefined &&
		unlisted === undefined &&
		(await whole(ask.standsDown)) === undefined
	) {
		notesAloneCleared(ask.asides.place);
		keptPassed = await whole<KeptPassed | undefined>(
			async () => await ask.asides?.kept?.(ask.standsDown),
		);
	}
	// Read in part, the records name no living session to tell, and the
	// file of who was told stays as it is.
	const told = read ? await tellLiving(ask, rows) : 0;
	const unwritten = unlisted ?? listWritten(ask, rows, asides, began);
	return {
		listAt: ask.listAt,
		listed: rows.length,
		ended: ended.length,
		taken,
		takenBytes,
		asided,
		asidedBytes,
		asideStood: asides.length,
		asideGone,
		asideGoneBytes,
		asideKept,
		asideKeptBytes,
		asideUnkept,
		asideUnkeptForGood,
		...(aside.unread === undefined ? {} : { asideUnread: aside.unread }),
		...(keptPassed === undefined ? {} : { keeps: keptPassed }),
		kept,
		keptBytes,
		keptOver,
		...(firstKept === undefined ? {} : { firstKept }),
		stood: ended.length - may.length,
		lives: rows.filter((one) => one.is === "lives").length,
		told,
		unknown: rows.filter((one) => one.is === "not known").length,
		...unrecordedCounted(rows, unrecorded, ask.unrecorded, unwritten),
		...(unread === undefined ? {} : { unread }),
		...(unwritten === undefined ? {} : { unwritten }),
		...(notTaken !== undefined && taken + asided + kept < may.length
			? { notTaken }
			: {}),
	};
}

/** What a pass's line says of the keeps and the rows of who asked a folder back: nothing where neither was asked. */
function keptLine(kept: LanesPassed["keeps"]): string[] {
	if (kept === undefined) return [];
	if (typeof kept === "string") {
		return [`the keeps of their git work couldn't be judged (${kept})`];
	}
	return [`${keepsSaid(kept.keeps, kept.place)}; ${rowsSaid(kept.rows)}`];
}

/** The line a pass gives its runner's journal. */
export function lanesLine(passed: LanesPassed): string {
	const kept =
		passed.firstKept === undefined
			? ""
			: `, holding ${passed.keptOver ? "over " : ""}${passed.keptBytes} bytes, the first since ${passed.firstKept}`;
	const unread =
		passed.unread === undefined ? "" : `, every one since ${passed.unread}`;
	// A list not written is said once: as why no more was taken, where it is.
	const unwritten =
		passed.unwritten === undefined || passed.notTaken === passed.unwritten
			? ""
			: `; ${passed.unwritten}`;
	const asideUnread =
		passed.asideUnread === undefined
			? ""
			: `, which couldn't be listed (${passed.asideUnread})`;
	return [
		`session folders: ${passed.listed} listed in ${passed.listAt}: ${passed.ended} of ended sessions (${passed.taken} taken, holding ${passed.takenBytes} bytes; ${passed.asided} set aside whole with a note, holding ${passed.asidedBytes} bytes; ${passed.kept} kept by their take${kept}; ${passed.stood} with something standing in them)`,
		`${passed.asideStood} set aside before this pass (${passed.asideKept} with git work kept whole now, in ${passed.asideKeptBytes} bytes; ${passed.asideUnkept} whose git work couldn't be kept, ${passed.asideUnkeptForGood} of them for a tree no git reads until the folder is given back; ${passed.asideGone} gone now after their quiet days, holding ${passed.asideGoneBytes} bytes)${asideUnread}`,
		...keptLine(passed.keeps),
		`${passed.lives} of living sessions (${passed.told} told now)`,
		`${passed.unknown} not known${unrecordedSaid(passed)}${unread}${passed.notTaken === undefined ? "" : `; took no more: ${passed.notTaken}`}${unwritten}`,
	].join(", ");
}

/** Removes `name` from `folder`, what a build left read-only included. */
function removeHere(folder: string, name: string): void {
	removeNamedIn(folder, name, undefined, { evenReadOnly: true });
}

/**
 * Settles what a pass that was cut short left in `aside`, where
 * folders are moved before they are taken, and answers a line for
 * each: a folder marked as going, which a line in its hypha's Journey
 * said and whose capture is kept, has its removal finished; one not
 * marked was never captured whole, and is put back under its name in
 * `trees`, or left where something lies there now. Nothing where no
 * folder was ever moved aside.
 */
export function asideSettled(
	aside: string,
	trees: string,
	remove: (folder: string, name: string) => void = removeHere,
): string[] {
	let names: string[];
	try {
		names = readdirSync(aside);
	} catch {
		// No such folder: nothing was ever moved aside here.
		return [];
	}
	const lines: string[] = [];
	for (const name of names.filter((one) => !one.endsWith(GOES_MARK))) {
		const at = join(aside, name);
		const mark = `${at}${GOES_MARK}`;
		try {
			if (names.includes(`${name}${GOES_MARK}`)) {
				remove(aside, name);
				rmSync(mark, { force: true });
				lines.push(
					`session folders: finished the removal of ${at}, which a pass before this one captured and was cut short in`,
				);
			} else if (lstatSync(join(trees, name), { throwIfNoEntry: false })) {
				lines.push(
					`session folders: ${at} stays where a pass before this one moved it, since something lies at ${join(trees, name)} now; moving either away lets a pass put it back`,
				);
			} else {
				renameSync(at, join(trees, name));
				lines.push(
					`session folders: put ${join(trees, name)} back from ${at}, where a pass before this one was cut short before its capture was kept`,
				);
			}
		} catch (error) {
			lines.push(
				`session folders: ${at} couldn't be settled (${oneLine(messageOf(error))}), and a pass after this one tries again`,
			);
		}
	}
	for (const mark of names.filter((one) => one.endsWith(GOES_MARK))) {
		const of = mark.slice(0, -GOES_MARK.length);
		// A mark whose folder went whole, the pass ending before it took the mark.
		if (!names.includes(of)) rmSync(join(aside, mark), { force: true });
	}
	return lines;
}
