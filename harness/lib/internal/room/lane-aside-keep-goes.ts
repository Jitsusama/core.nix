/**
 * The keeps of folders set aside, taken once they are past the days
 * nothing takes them for, each named a day before it goes.
 *
 * A pass keeps the git work of a folder set aside before the folder
 * may go (`lane-aside-work.ts`), and until 18 December 2026 nothing
 * took a keep, so the place for them only grew. Here a pass reads
 * every keep there: each folder named as a keep's own is, by the
 * time it was made, in a folder named as a session's is. A keep goes
 * by one day:
 *
 * - the day its folder went, which the pass that took the folder
 *   wrote in the keep (`lane-aside.ts`);
 * - the day it was kept, where no pass wrote that: its folder was
 *   given back to a living session and lies nowhere aside;
 * - the time its own name says, where it holds no note of what was
 *   kept: a pass cut short left it;
 * - the latest day any keep beside it goes by, where that is later
 *   than its own: a keep left where a fresher one differs never
 *   goes before the fresher could, nor a fresher one before the
 *   older keep a pass wrote the folder's going in.
 *
 * It may go {@link KEPT_FOR_MS} after that day, and never before the
 * day its own notes promise. While a folder of its name lies set
 * aside, or moved before its capture, no keep of that name goes,
 * whatever its notes say: the folder's note may name it.
 *
 * Nothing goes at the pass that finds it past its days. That pass
 * names it: in the pass's line, in its hypha's Journey, and with a
 * mark in the keep, {@link GOES_NOTE}, saying when it was named and
 * the moment it goes by. A pass takes it only where that mark is
 * {@link NAMED_FOR_MS} old, says the same moment still, and counts
 * as many passes of this machine that found it standing named, one
 * each {@link SEEN_EACH_MS} at most: wall time alone never takes
 * one, so a machine stopped through the day takes none at its
 * first pass after, when no session could have copied it. A
 * mark that says another moment, or stands in a keep no longer past
 * its days, is removed, and the keep is named afresh when it is
 * next due. So the first pass on any machine only names, and a
 * session or a person who reads the Journey has a day, and
 * twenty-four of this machine's passes an hour or more apart, to
 * copy the keep elsewhere. The mark is written before the Journey's
 * line and says whether the Journey took it: a keep named while this
 * machine kept no record of its hypha is named afresh, not taken,
 * once it keeps one, and one whose Journey was told stays where this
 * machine keeps that record no more. The line that it is taken is
 * written in its hypha's Journey before it goes, and names the keep,
 * its bytes and each repository's heads by their commits: once it
 * is gone that line is the only word left of it. Where the
 * removal then fails, the mark goes, a line after says it lies there
 * still, in part or whole, and the pass takes no more. Of two keeps
 * of one name the one by whose day both go is taken last, so the
 * other's day doesn't change under the pass that takes them.
 *
 * Every reading that fails keeps. A note that lies in a keep and
 * doesn't read, or names no day, keeps it and every keep beside it,
 * said in the pass's line; so does a Journey that doesn't take a
 * line, or throws, said with what it threw, where this machine
 * keeps the hypha's record, and records that can't be read to tell
 * whether it does. Only a real folder named as a keep's own is ever
 * removed, with the folder of its session's name once that is
 * empty: anything else lying there is a person's, as a clone made
 * beside a keep to bring it back into, and stays.
 *
 * Its caller holds the pass's lock (`lanes-pass.ts`): a keep is
 * written only under that lock, so none is removed half made.
 *
 * Known wrong: a folder that never goes, as one no git of the sweep
 * reads, holds every keep of its name for as long as it lies aside;
 * a keep whose removal was cut short is named again by what is left
 * of it and goes a day later, and one that can never be removed is
 * named, said taken and said left again each day for good, or,
 * where its mark can't be removed either, tried again unnamed each
 * quarter hour, two lines in its Journey each time; a pass counted
 * is a pass an hour or more after the last, not an hour run, so a
 * machine started twenty-four times for minutes each counts them
 * all; a keep that can't be walked is said with no bytes; a keep
 * whose Journey was told, and whose hypha's record this machine
 * keeps no more, stays for good, said at every pass: the record
 * kept here again, the next pass takes it with no day more, though
 * what came back may not hold the line that named it, and its mark
 * removed by hand, it is named afresh and goes a day later by the
 * pass's line alone; a Journey that throws once its line is written
 * is given the line again at the next pass; where this machine
 * keeps no record of the keep's hypha only the pass's line names
 * it; a note that doesn't read keeps its keep for good, said at
 * every pass; a disk with no room for a mark names no keep, so none
 * past its days goes until a little is freed by hand; the passes
 * counted are those that take, so a machine whose passes stand down
 * counts none; and a line names every head a keep's note lists,
 * however many, so a repository kept with hundreds of branches no
 * remote had makes a long one.
 */

import {
	lstatSync,
	readdirSync,
	readFileSync,
	rmdirSync,
	rmSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { oneLine } from "../../mesh/one-line.ts";
import { lineOf } from "../carry/message.ts";
import { isRecord } from "../record.ts";
import { WRITING, writeWhole } from "../write-whole.ts";
import { laneShaped } from "./lane.ts";
import { WENT_NOTE } from "./lane-aside.ts";
import { KEPT_FOR_MS } from "./lane-aside-keep.ts";
import { folderBytes, keepTidied } from "./lane-aside-sums.ts";
import { KEEP_NOTE, STAMPED } from "./lane-aside-work.ts";

/** The mark a pass writes in a keep as it names it: when, and the moment it goes by. */
export const GOES_NOTE = "goes.json";

/** How long a keep stands named before a pass takes it. */
export const NAMED_FOR_MS = 24 * 60 * 60 * 1000;

/** How long after the last pass counted a pass must come, to count as one more. */
export const SEEN_EACH_MS = 60 * 60 * 1000;

/** The passes so counted that must find a keep named before it goes, named as the mark's key is. */
const HOURS_NAMED = NAMED_FOR_MS / SEEN_EACH_MS;

/** How many keeps one pass takes unless told. */
const TAKEN_A_PASS = 6;

const DAYS = KEPT_FOR_MS / (24 * 60 * 60 * 1000);

/** A keep's day, where it is the day its folder went. */
const BY_WENT = "the day its folder went";

/** A keep's day, where it is the day it was kept. */
const BY_KEPT =
	"the day it was kept, no pass having taken its folder, which lies nowhere aside";

/** A keep's day, where it is the time its own name says. */
const BY_STAMP =
	"the time it is named for, since it holds no note of what was kept";

/** The mark in a keep, where it reads and says the moment the keep goes by now. */
interface KeepMark {
	/** When a pass named the keep. */
	readonly named: string;
	/** When a pass was last counted as finding it named, and how many have been. */
	readonly seen: number;
	readonly hours: number;
	/** Whether its hypha's Journey took the line that named it. */
	readonly told: boolean;
}

/** A keep as a pass reads it. */
export interface KeepRow {
	readonly at: string;
	/** The name of the folder it was kept from. */
	readonly name: string;
	/**
	 * Whether it stands with its folder (`stands`), counts its days
	 * (`waits`), is past them and not named (`due`), stands named
	 * (`named`), may go (`goes`), or holds a note that doesn't read
	 * (`unread`).
	 */
	readonly is: "stands" | "waits" | "due" | "named" | "goes" | "unread";
	/** How it stands, in words. */
	readonly says: string;
	/** The day its days are counted from, in words what day that is, and the moment it may go. */
	readonly from?: string;
	readonly by?: string;
	readonly goesAfter?: string;
	/** What a pass that named it marked, where its mark says the moment it goes by still. */
	readonly mark?: KeepMark;
	/** Whether a mark lies in it, whatever it says. */
	readonly marked: boolean;
	/** What its notes say of the folder it was kept from. */
	readonly stood?: string;
	readonly machine?: string;
	readonly session?: string;
	readonly record?: string;
	/** Each head its note says a repository's bundle lists, the commit first. */
	readonly heads: readonly string[];
}

/** A keep a pass named or took, as its line says it. */
export interface KeepSaid {
	readonly at: string;
	readonly bytes: number;
	readonly from: string;
	readonly by: string;
	/** Each repository's heads by their commits, as its note names them. */
	readonly heads: readonly string[];
}

/** What a pass did with the keeps. */
export interface KeepsWent {
	/** The keeps that stood as the pass began. */
	readonly stand: number;
	/** Those past their days it named now, none of them taken. */
	readonly named: readonly KeepSaid[];
	/** Those a pass before named, not yet through their day of notice. */
	readonly waiting: number;
	readonly gone: readonly KeepSaid[];
	/** Those past their days that stay, each with why. */
	readonly stayed: readonly { readonly at: string; readonly why: string }[];
	/** Why the pass took no more, where keeps that may go were left. */
	readonly notTaken?: string;
}

/** What taking the keeps past their days needs of its machine. */
export interface KeepsGoing {
	/** The place keeps are made in. */
	readonly kept: string;
	/**
	 * Where a folder named `name` lies set aside or moved before its
	 * capture, one that can't be looked at counting as there; nothing
	 * where it lies in neither.
	 */
	readonly lies: (name: string) => string | undefined;
	/** Writes a line in the Journey of the hypha whose record is given. */
	readonly journal: (record: string, line: string) => boolean;
	/**
	 * The record of the hypha a folder named `name` was made for,
	 * asked where a keep's notes name none this machine keeps: nothing
	 * where its records read whole and hold none. It throws where they
	 * can't be read, and the keep then stays.
	 */
	readonly recordOf?: (name: string) => Promise<string | undefined>;
	/** Why no keep is taken now, or nothing where one may be. */
	readonly standsDown?: () => Promise<string | undefined>;
	readonly now: () => number;
	readonly most?: number;
}

/** The time `value` says, or nothing where it says none. */
const timeOf = (value: unknown): number | undefined =>
	typeof value === "string" && !Number.isNaN(Date.parse(value))
		? Date.parse(value)
		: undefined;

/** The time a keep's own name says it was made. */
function stampTime(stamp: string): number | undefined {
	const [day = "", time = ""] = stamp.split("T");
	return timeOf(
		`${day.slice(0, 4)}-${day.slice(4, 6)}-${day.slice(6, 8)}T${time.slice(0, 2)}:${time.slice(2, 4)}:${time.slice(4, 6)}.${time.slice(6, 9)}Z`,
	);
}

/** The note `file` in the keep at `at`: nothing where none lies there, and why where one does that doesn't read. */
function noteIn(
	at: string,
	file: string,
): Record<string, unknown> | undefined | string {
	const path = join(at, file);
	try {
		if (lstatSync(path, { throwIfNoEntry: false }) === undefined) {
			return undefined;
		}
		const read: unknown = JSON.parse(readFileSync(path, "utf8"));
		return isRecord(read) ? read : `${path} doesn't read as a note`;
	} catch (error) {
		return `${path} doesn't read (${lineOf(error)})`;
	}
}

/** What a keep's own notes say of it, before the keeps beside it are read. */
interface KeepOwn {
	readonly at: string;
	/** Why a note in it doesn't read, or names no day. */
	readonly unread?: string;
	/** The day it goes by where no fresher keep lies beside it, and what day that is. */
	readonly day: number;
	readonly by: string;
	/** The latest day its notes promise nothing takes it before. */
	readonly promised: number;
	readonly stood?: string;
	readonly machine?: string;
	readonly session?: string;
	readonly record?: string;
	readonly heads: readonly string[];
}

const text = (value: unknown): string | undefined =>
	typeof value === "string" ? value : undefined;

/** Each head the note of a keep says a repository's bundle lists. */
function headsOf(repositories: unknown): string[] {
	if (!Array.isArray(repositories)) return [];
	return repositories
		.filter(isRecord)
		.flatMap((one) => (Array.isArray(one.heads) ? one.heads : []))
		.filter((head) => typeof head === "string");
}

/** The keep at `at`, named `stamp`, as its own notes have it. */
function ownOf(at: string, stamp: string): KeepOwn {
	const keep = noteIn(at, KEEP_NOTE);
	const went = noteIn(at, WENT_NOTE);
	const made = stampTime(stamp);
	const unread = (why: string): KeepOwn => ({
		at,
		unread: why,
		day: 0,
		by: "",
		promised: 0,
		heads: [],
	});
	if (typeof keep === "string") return unread(keep);
	if (typeof went === "string") return unread(went);
	const keptOn = timeOf(keep?.keptOn);
	const wentOn = timeOf(went?.went);
	if (keep !== undefined && keptOn === undefined) {
		return unread(`${join(at, KEEP_NOTE)} names no day it was kept`);
	}
	if (went !== undefined && wentOn === undefined) {
		return unread(`${join(at, WENT_NOTE)} names no day its folder went`);
	}
	const promises = [keep?.noneBefore, went?.noneBefore].filter(
		(one) => one !== undefined,
	);
	if (promises.some((one) => timeOf(one) === undefined)) {
		return unread(
			`a note in ${at} promises a day nothing takes it before that doesn't read`,
		);
	}
	const day = wentOn ?? keptOn ?? made;
	if (day === undefined) {
		return unread(`${at} holds no note, and its name says no time`);
	}
	const record = text(went?.record) ?? text(keep?.record);
	const stood = text(keep?.stood);
	const machine = text(keep?.machine);
	const session = text(keep?.session);
	return {
		at,
		day,
		by:
			wentOn !== undefined
				? BY_WENT
				: keptOn !== undefined
					? BY_KEPT
					: BY_STAMP,
		promised: Math.max(0, ...promises.map((one) => timeOf(one) ?? 0)),
		...(stood === undefined ? {} : { stood }),
		...(machine === undefined ? {} : { machine }),
		...(session === undefined ? {} : { session }),
		...(record === undefined ? {} : { record }),
		heads: headsOf(keep?.repositories),
	};
}

/**
 * What a pass marked in the keep at `at` as it named it going by
 * `goesAfter`; nothing where no mark there says so, or one says a
 * time ahead of `now`.
 */
function markIn(
	at: string,
	goesAfter: string,
	now: number,
): KeepMark | undefined {
	const mark = noteIn(at, GOES_NOTE);
	if (mark === undefined || typeof mark === "string") return undefined;
	const named = text(mark.named);
	const since = timeOf(named);
	const seen = mark.seen === undefined ? since : timeOf(mark.seen);
	if (
		mark.goesAfter !== goesAfter ||
		named === undefined ||
		since === undefined ||
		seen === undefined ||
		since > now ||
		seen > now ||
		seen < since
	) {
		return undefined;
	}
	const counted =
		typeof mark.hours === "number" &&
		Number.isInteger(mark.hours) &&
		mark.hours > 0
			? mark.hours
			: 0;
	// No more passes than the time between its two times holds:
	// each count moves `seen` on by an hour or more, so a count
	// written larger than that was never earned. A mark whose
	// times agree is taken at its word, whoever wrote it.
	const hours = Math.min(counted, Math.floor((seen - since) / SEEN_EACH_MS));
	return { named, seen, hours, told: mark.told === true };
}

/** Writes in the keep `row` the mark `mark`, of the moment the keep goes by. */
function markWritten(row: KeepRow, mark: KeepMark): void {
	writeWhole(
		join(row.at, GOES_NOTE),
		`${JSON.stringify({ named: mark.named, seen: new Date(mark.seen).toISOString(), hours: mark.hours, told: mark.told, from: row.from, by: row.by, goesAfter: row.goesAfter }, null, 2)}\n`,
		{ durable: true },
	);
	try {
		// The folder the mark was written through, empty now.
		rmdirSync(join(row.at, WRITING));
	} catch {
		// Something of another write lies in it still: it stays.
	}
}

/** Whether a pass at `now` counts as one more that found the keep marked `mark` named. */
const hourMore = (mark: KeepMark, now: number): boolean =>
	now - mark.seen >= SEEN_EACH_MS;

/** The real folders right in `at` whose names `shaped` passes, in order. */
function foldersIn(at: string, shaped: (name: string) => boolean): string[] {
	return readdirSync(at, { withFileTypes: true })
		.filter((entry) => entry.isDirectory() && shaped(entry.name))
		.map((entry) => entry.name)
		.sort();
}

/** The keeps of the folder `name`, in the place `kept`, as a pass at `now` reads them. */
function keepsOf(
	kept: string,
	name: string,
	lies: KeepsGoing["lies"],
	now: number,
): KeepRow[] {
	const place = join(kept, name);
	const own = foldersIn(place, (stamp) => STAMPED.test(stamp)).map((stamp) =>
		ownOf(join(place, stamp), stamp),
	);
	const unread = own.find((one) => one.unread !== undefined);
	const aside = lies(name);
	// Not the last by name: a pass writes a folder's going in the keep
	// it answered, which may be an older one of the same work. The
	// keep by whose day the others go is read last, so that a pass
	// which takes them takes it last and changes no day under itself.
	const latest = own.reduce<KeepOwn | undefined>(
		(a, b) => (a === undefined || b.day > a.day ? b : a),
		undefined,
	);
	if (latest === undefined) return [];
	const inOrder = [...own.filter((one) => one !== latest), latest];
	return inOrder.map((one): KeepRow => {
		const told = {
			at: one.at,
			name,
			marked:
				lstatSync(join(one.at, GOES_NOTE), { throwIfNoEntry: false }) !==
				undefined,
			...(one.stood === undefined ? {} : { stood: one.stood }),
			...(one.machine === undefined ? {} : { machine: one.machine }),
			...(one.session === undefined ? {} : { session: one.session }),
			...(one.record === undefined ? {} : { record: one.record }),
			heads: one.heads,
		};
		if (one.unread !== undefined) {
			return { ...told, is: "unread", says: one.unread };
		}
		if (aside !== undefined) {
			return {
				...told,
				is: "stands",
				says: `a folder of its name lies at ${aside}`,
			};
		}
		if (unread !== undefined) {
			return {
				...told,
				is: "unread",
				says: `a keep beside it, by whose day it may go, doesn't read: ${unread.unread}`,
			};
		}
		const later = latest.day > one.day;
		const day = latest.day;
		const by = later
			? `the later day the keep beside it at ${latest.at} goes by`
			: one.by;
		const from = new Date(day).toISOString();
		const after = Math.max(day + KEPT_FOR_MS, one.promised);
		const goesAfter = new Date(after).toISOString();
		const counted = { ...told, from, by, goesAfter };
		if (now < after) {
			return {
				...counted,
				is: "waits",
				says: `it goes after ${goesAfter}, ${DAYS} days from ${by}`,
			};
		}
		const mark = markIn(one.at, goesAfter, now);
		if (mark === undefined) {
			return { ...counted, is: "due", says: `it is past ${goesAfter}` };
		}
		const hours = mark.hours + (hourMore(mark, now) ? 1 : 0);
		return {
			...counted,
			mark,
			is:
				now - Date.parse(mark.named) >= NAMED_FOR_MS && hours >= HOURS_NAMED
					? "goes"
					: "named",
			says: `it is past ${goesAfter}, and a pass named it on ${mark.named}`,
		};
	});
}

/**
 * Every keep in the place `kept`, as a pass at `now` reads it:
 * reading only, so nothing is written or removed. A folder there
 * whose keeps can't be read is one row that doesn't read, and the
 * rest are judged all the same. It throws where the place stands
 * and can't be listed.
 */
export function keepsRead(
	kept: string,
	lies: KeepsGoing["lies"],
	now: number,
): KeepRow[] {
	let names: string[];
	try {
		names = foldersIn(kept, laneShaped);
	} catch (error) {
		// No such folder: nothing was ever kept here.
		if (isRecord(error) && error.code === "ENOENT") return [];
		throw error;
	}
	return names.flatMap((name): KeepRow[] => {
		try {
			return keepsOf(kept, name, lies, now);
		} catch (error) {
			const says = `the keeps in it couldn't be read (${lineOf(error)})`;
			return [
				{
					at: join(kept, name),
					name,
					is: "unread",
					says,
					marked: false,
					heads: [],
				},
			];
		}
	});
}

/** Whose folder the keep `row` names was kept from, as a line says it. */
const whoseSaid = (row: KeepRow): string =>
	row.stood === undefined
		? `a folder named ${row.name}`
		: `the folder ${row.stood}${row.machine === undefined ? "" : ` on ${row.machine}`}${row.session === undefined ? "" : `, which a spawn made for session ${row.session}`}`;

/** The bytes the keep at `at` holds, as they lie; none where they can't be counted. */
function bytesOf(at: string): number {
	try {
		return folderBytes(at);
	} catch {
		// Not counted: the line says none, and the keep is judged all the same.
		return 0;
	}
}

/** Whether the hypha whose record lies at `record` is kept on this machine. */
const recordHere = (record: string | undefined): record is string =>
	record !== undefined &&
	lstatSync(join(record, "README.md"), { throwIfNoEntry: false }) !== undefined;

/** The heads a line names of a keep, or that its note names none. */
const headsSaid = (heads: readonly string[]): string =>
	heads.length === 0
		? "no head of a repository that its note names"
		: `its repositories' heads by their commits: ${heads.join(", ")}`;

/**
 * Names the keeps past their days, counts this pass for those that
 * stand named, takes those named a day ago and past them still, and
 * answers what it did. Its caller holds the pass's lock. It never
 * throws.
 */
export async function keepsGo(going: KeepsGoing): Promise<KeepsWent> {
	const { kept, lies } = going;
	const named: KeepSaid[] = [];
	const gone: KeepSaid[] = [];
	const stayed: { at: string; why: string }[] = [];
	let waiting = 0;
	let notTaken: string | undefined;
	let failed = false;
	let rows: KeepRow[];
	try {
		rows = keepsRead(kept, lies, going.now());
	} catch (error) {
		const why = `the keeps there couldn't be listed (${lineOf(error)})`;
		return { stand: 0, named, waiting, gone, stayed: [{ at: kept, why }] };
	}
	const said = (row: KeepRow): KeepSaid => ({
		at: row.at,
		bytes: bytesOf(row.at),
		from: row.from ?? "",
		by: row.by ?? "",
		heads: row.heads,
	});
	/** Whether the Journey of the hypha at `record` took `line`, and what it threw, in brackets. */
	const journalled = (
		record: string,
		line: string,
	): { readonly took: boolean; readonly cause: string } => {
		try {
			return { took: going.journal(record, line) === true, cause: "" };
		} catch (error) {
			// A Journey that can't be written is read as one that took nothing.
			return { took: false, cause: ` (${lineOf(error)})` };
		}
	};
	/**
	 * The record of `row`'s hypha, where this machine keeps it: the
	 * one its notes name, else the one its folder was named for. It
	 * throws where this machine's records can't be read to tell.
	 */
	const recordOf = async (row: KeepRow): Promise<string | undefined> => {
		if (recordHere(row.record)) return row.record;
		let found: string | undefined;
		try {
			found = await going.recordOf?.(row.name);
		} catch (error) {
			throw new Error(
				`whether this machine keeps its hypha's record can't be told (${lineOf(error)})`,
			);
		}
		return recordHere(found) ? found : undefined;
	};
	/**
	 * Names `row`, past its days. Its mark is written first, saying
	 * the Journey took no line yet, so a mark that can't be written
	 * says nothing there, and a pass cut short before the line leaves
	 * a mark no pass takes by while this machine keeps `record`.
	 */
	const name = (row: KeepRow, record: string | undefined): void => {
		const one = said(row);
		const now = going.now();
		const mark = { named: new Date(now).toISOString(), seen: now, hours: 0 };
		markWritten(row, { ...mark, told: false });
		if (record !== undefined) {
			const line = `The git work kept at ${row.at}, of ${whoseSaid(row)}, is past the ${DAYS} days it is kept for, counted from ${one.from}, ${one.by}: this machine's sweep names it now, ${one.bytes} bytes, and takes it whole at a pass a day or more after this one, once ${HOURS_NAMED} passes of this machine's sweep, each an hour or more after the last, have found it named. Until then ${join(row.at, KEEP_NOTE)} says how each repository in it comes back, and a copy of the keep made elsewhere stays. It holds ${headsSaid(row.heads)}.`;
			const told = journalled(record, line);
			if (!told.took) {
				rmSync(join(row.at, GOES_NOTE), { force: true });
				stayed.push({
					at: row.at,
					why: `its hypha's Journey didn't take the line that names it${told.cause}, so a pass after this one names it`,
				});
				return;
			}
			markWritten(row, { ...mark, told: true });
		}
		named.push(one);
	};
	for (const row of rows) {
		try {
			if (row.is === "unread") {
				stayed.push({ at: row.at, why: row.says });
			} else if (row.is === "stands" || row.is === "waits") {
				// A mark in a keep that is past no day now says a day it goes by no more.
				if (row.marked) rmSync(join(row.at, GOES_NOTE), { force: true });
			} else if (row.is === "named") {
				const now = going.now();
				if (row.mark !== undefined && hourMore(row.mark, now)) {
					// One more for this pass, however long the machine was
					// stopped: by the hour where the passes ran on, so a pass
					// a little late costs the keep none of the day's count.
					const on = row.mark.seen + SEEN_EACH_MS;
					markWritten(row, {
						...row.mark,
						hours: row.mark.hours + 1,
						seen: now - on < SEEN_EACH_MS ? on : now,
					});
				}
				waiting += 1;
			} else if (row.is === "due") {
				name(row, await recordOf(row));
			} else {
				const record = await recordOf(row);
				if (record !== undefined && row.mark?.told !== true) {
					// Its Journey never took the line that named it: the day
					// begins where it does.
					name(row, record);
					continue;
				}
				if (record === undefined && row.mark?.told === true) {
					// A day ago this machine kept the record: that it keeps
					// none now is a change, and no line that it goes can be written.
					stayed.push({
						at: row.at,
						why: `its hypha's Journey took the line that names it, and this machine keeps that hypha's record no more, so the line that it goes can't be written there: it stays until that record is kept here again, when a pass takes it, or ${GOES_NOTE} in it is removed, when a pass names it afresh and one a day later takes it, by the pass's line alone unless that record is kept here by then`,
					});
					continue;
				}
				if (failed) continue;
				if (gone.length >= (going.most ?? TAKEN_A_PASS)) {
					notTaken ??= `a pass takes ${going.most ?? TAKEN_A_PASS} keeps at most, and a pass after this one goes on`;
					continue;
				}
				const down = await going.standsDown?.();
				if (down !== undefined) {
					notTaken ??= down;
					continue;
				}
				// Read afresh: only a keep that may go still, with no folder
				// of its name aside. That it goes by the same moment and the
				// same mark is asked for whoever writes there outside the
				// pass's lock: nothing under it changes either.
				const fresh = keepsOf(kept, row.name, lies, going.now()).find(
					(one) => one.at === row.at,
				);
				if (
					fresh?.is !== "goes" ||
					fresh.goesAfter !== row.goesAfter ||
					fresh.mark?.named !== row.mark?.named
				) {
					stayed.push({
						at: row.at,
						why: `it changed under the pass: ${fresh?.says ?? "it lies there no more"}`,
					});
					continue;
				}
				const one = said(row);
				const line = `The git work kept at ${row.at}, of ${whoseSaid(row)}, is taken whole now, ${one.bytes} bytes: it stood past the ${DAYS} days it is kept for, counted from ${one.from}, ${one.by}, a pass of this machine's sweep named it on ${row.mark?.named}, and it lay there still a day or more after, through ${HOURS_NAMED} passes of this machine's sweep an hour or more apart. It held ${headsSaid(row.heads)}. Nothing of it is kept.`;
				const told =
					record === undefined ? undefined : journalled(record, line);
				if (told !== undefined && !told.took) {
					stayed.push({
						at: row.at,
						why: `its hypha's Journey didn't take the line that it goes${told.cause}`,
					});
					continue;
				}
				const left = keepTidied(row.at);
				if (left !== undefined) {
					// One that fails may fail them all, each a long wait on a disk that stalls.
					failed = true;
					notTaken ??=
						"a keep couldn't be removed whole, and this pass tries no more";
					// The mark goes, so what is left is named before it is tried again.
					let next = "a pass after this one names what is left of it";
					try {
						rmSync(join(row.at, GOES_NOTE), { force: true });
					} catch {
						next =
							"its mark couldn't be removed, so a pass after this one may try it again";
					}
					let why = `it couldn't be removed whole (${oneLine(left)}), and ${next}`;
					// Its line said it went whole: the Journey is told it lies there
					// still, uncounted, since a walk may fail as the removal did.
					const after =
						record === undefined
							? undefined
							: journalled(
									record,
									`The git work kept at ${row.at} lies there still, in part or whole: ${why}.`,
								);
					if (after !== undefined && !after.took) {
						why += `, and its hypha's Journey, which says it went whole, didn't take the line that it lies there still${after.cause}`;
					}
					stayed.push({ at: row.at, why });
					continue;
				}
				gone.push(one);
				try {
					// The folder's own place among the keeps, where it holds nothing more.
					rmdirSync(dirname(row.at));
				} catch {
					// Something lies in it still, a keep or a person's own: it stays.
				}
			}
		} catch (error) {
			stayed.push({ at: row.at, why: lineOf(error) });
		}
	}
	return {
		stand: rows.length,
		named,
		waiting,
		gone,
		stayed,
		...(notTaken === undefined ? {} : { notTaken }),
	};
}

/** Each keep of `keeps` as the pass's line names it. */
const eachSaid = (keeps: readonly KeepSaid[]): string =>
	keeps.length === 0
		? ""
		: `: ${keeps.map((one) => `${one.at}, ${one.bytes} bytes, counted from ${one.from}, ${one.by}, ${headsSaid(one.heads)}`).join("; ")}`;

/** What the pass's line says of the keeps in `kept`. */
export function keepsSaid(went: KeepsWent, kept: string): string {
	const stayed =
		went.stayed.length === 0
			? ""
			: `: ${went.stayed.map((one) => `${one.at}, since ${one.why}`).join("; ")}`;
	const notTaken =
		went.notTaken === undefined ? "" : `; took no more keeps: ${went.notTaken}`;
	return `${went.stand} keeps of their git work stood in ${kept} (${went.named.length} past the ${DAYS} days they are kept for named now, which a pass a day or more after this one takes${eachSaid(went.named)}; ${went.waiting} named before, not yet a day and ${HOURS_NAMED} hourly passes ago; ${went.gone.length} taken now, holding ${went.gone.reduce((sum, one) => sum + one.bytes, 0)} bytes${eachSaid(went.gone)}; ${went.stayed.length} past them that stay${stayed})${notTaken}`;
}
