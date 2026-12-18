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
 * - the day of the freshest keep beside it, where that is later: a
 *   keep left where a fresher one differs never goes before the
 *   fresher could.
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
 * {@link NAMED_FOR_MS} old and says the same moment still; a mark
 * that says another, or stands in a keep no longer past its days, is
 * removed, and the keep is named afresh when it is next due. So the
 * first pass on any machine only names, and a session or a person
 * who reads the Journey has a day to copy the keep elsewhere. The
 * line that it is taken is written in its hypha's Journey before it
 * goes, and names the keep, its bytes and each repository's heads by
 * their commits: once it is gone that line is the only word left of
 * it.
 *
 * Every reading that fails keeps. A note that lies in a keep and
 * doesn't read, or names no day, keeps it, said in the pass's line;
 * so does a Journey that doesn't take a line, where this machine
 * keeps the hypha's record. Only a real folder named as a keep's own
 * is ever removed, with the folder of its session's name once that
 * is empty: anything else lying there is a person's, as a clone made
 * beside a keep to bring it back into, and stays.
 *
 * Its caller holds the pass's lock (`lanes-pass.ts`): a keep is
 * written only under that lock, so none is removed half made.
 *
 * Known wrong: a folder that never goes, as one no git of the sweep
 * reads, holds every keep of its name for as long as it lies aside;
 * a keep whose removal was cut short is named again by what is left
 * of it and goes a day later; where this machine keeps no record of
 * the keep's hypha only the pass's line names it; a note that
 * doesn't read keeps its keep for good, said at every pass; and a
 * line names every head a keep's note lists, however many, so a
 * repository kept with hundreds of branches no remote had makes a
 * long one.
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
import { messageOf } from "../carry/message.ts";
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
	/** When a pass named it, where its mark says the moment it goes by still. */
	readonly named?: string;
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
	/** Those a pass before named, not yet a day ago. */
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
	/** The record of the hypha a folder named `name` was made for, where a keep's notes name none. */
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
		return `${path} doesn't read (${oneLine(messageOf(error))})`;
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

/** When a pass named the keep at `at` as going by `goesAfter`, or nothing where no mark there says so. */
function namedOn(at: string, goesAfter: string): string | undefined {
	const mark = noteIn(at, GOES_NOTE);
	if (mark === undefined || typeof mark === "string") return undefined;
	const named = text(mark.named);
	return mark.goesAfter === goesAfter && timeOf(named) !== undefined
		? named
		: undefined;
}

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
	const freshest = own.at(-1);
	const aside = lies(name);
	return own.map((one): KeepRow => {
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
		if (freshest === undefined || freshest.unread !== undefined) {
			return {
				...told,
				is: "unread",
				says: `the freshest keep beside it, by whose day it goes, doesn't read: ${freshest?.unread ?? "none lies there"}`,
			};
		}
		const later = freshest.at !== one.at && freshest.day > one.day;
		const day = later ? freshest.day : one.day;
		const by = later
			? `the day the fresher keep beside it at ${freshest.at} goes by`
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
		const named = namedOn(one.at, goesAfter);
		const since = timeOf(named);
		if (named === undefined || since === undefined || since > now) {
			return { ...counted, is: "due", says: `it is past ${goesAfter}` };
		}
		return {
			...counted,
			named,
			is: now - since >= NAMED_FOR_MS ? "goes" : "named",
			says: `it is past ${goesAfter}, and a pass named it on ${named}`,
		};
	});
}

/**
 * Every keep in the place `kept`, as a pass at `now` reads it:
 * reading only, so nothing is written or removed. It throws where
 * the place stands and can't be listed.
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
	return names.flatMap((name) => keepsOf(kept, name, lies, now));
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
 * Names the keeps past their days, takes those named a day ago and
 * past them still, and answers what it did. Its caller holds the
 * pass's lock. It never throws.
 */
export async function keepsGo(going: KeepsGoing): Promise<KeepsWent> {
	const { kept, lies } = going;
	const named: KeepSaid[] = [];
	const gone: KeepSaid[] = [];
	const stayed: { at: string; why: string }[] = [];
	let waiting = 0;
	let notTaken: string | undefined;
	let rows: KeepRow[];
	try {
		rows = keepsRead(kept, lies, going.now());
	} catch (error) {
		const why = `the keeps there couldn't be listed (${oneLine(messageOf(error))})`;
		return { stand: 0, named, waiting, gone, stayed: [{ at: kept, why }] };
	}
	/** The record of the hypha `row`'s folder was made for, where one is known. */
	const recordOf = async (row: KeepRow): Promise<string | undefined> =>
		row.record ?? (await going.recordOf?.(row.name));
	/** Says `line` in the Journey of `row`'s hypha; whether a record kept here didn't take it. */
	const unsaid = async (row: KeepRow, line: string): Promise<boolean> => {
		const record = await recordOf(row);
		return recordHere(record) && !going.journal(record, line);
	};
	for (const row of rows) {
		try {
			const said = (): KeepSaid => ({
				at: row.at,
				bytes: bytesOf(row.at),
				from: row.from ?? "",
				by: row.by ?? "",
				heads: row.heads,
			});
			if (row.is === "unread") {
				stayed.push({ at: row.at, why: row.says });
			} else if (row.is === "stands" || row.is === "waits") {
				// A mark in a keep that is past no day now says a day it goes by no more.
				if (row.marked) rmSync(join(row.at, GOES_NOTE), { force: true });
			} else if (row.is === "named") {
				waiting += 1;
			} else if (row.is === "due") {
				const one = said();
				const line = `The git work kept at ${row.at}, of ${whoseSaid(row)}, is past the ${DAYS} days it is kept for, counted from ${one.from}, ${one.by}: this machine's sweep names it now, ${one.bytes} bytes, and takes it whole at a pass a day or more after this one. Until then ${join(row.at, KEEP_NOTE)} says how each repository in it comes back, and a copy of the keep made elsewhere stays. It holds ${headsSaid(row.heads)}.`;
				if (await unsaid(row, line)) {
					stayed.push({
						at: row.at,
						why: "its hypha's Journey didn't take the line that names it, so a pass after this one names it",
					});
					continue;
				}
				writeWhole(
					join(row.at, GOES_NOTE),
					`${JSON.stringify({ named: new Date(going.now()).toISOString(), from: row.from, by: row.by, goesAfter: row.goesAfter }, null, 2)}\n`,
					{ durable: true },
				);
				try {
					// The folder the mark was written through, empty now.
					rmdirSync(join(row.at, WRITING));
				} catch {
					// Something of another write lies in it still: it stays.
				}
				named.push(one);
			} else {
				if (gone.length >= (going.most ?? TAKEN_A_PASS)) {
					notTaken ??= `a pass takes ${going.most ?? TAKEN_A_PASS} keeps at most, and a pass after this one goes on`;
					continue;
				}
				const down = await going.standsDown?.();
				if (down !== undefined) {
					notTaken ??= down;
					continue;
				}
				// Read afresh: only a keep that may go still, by the same
				// moment and the same mark, with no folder of its name aside.
				const fresh = keepsOf(kept, row.name, lies, going.now()).find(
					(one) => one.at === row.at,
				);
				if (
					fresh?.is !== "goes" ||
					fresh.goesAfter !== row.goesAfter ||
					fresh.named !== row.named
				) {
					stayed.push({
						at: row.at,
						why: `it changed under the pass: ${fresh?.says ?? "it lies there no more"}`,
					});
					continue;
				}
				const one = said();
				const line = `The git work kept at ${row.at}, of ${whoseSaid(row)}, is taken whole now, ${one.bytes} bytes: it stood past the ${DAYS} days it is kept for, counted from ${one.from}, ${one.by}, a pass of this machine's sweep named it on ${row.named}, and it lay there still a day or more after. It held ${headsSaid(row.heads)}. Nothing of it is kept.`;
				if (await unsaid(row, line)) {
					stayed.push({
						at: row.at,
						why: "its hypha's Journey didn't take the line that it goes",
					});
					continue;
				}
				const left = keepTidied(row.at);
				if (left !== undefined) {
					stayed.push({
						at: row.at,
						why: `it couldn't be removed whole (${oneLine(left)}), and a pass after this one names what is left of it`,
					});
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
			stayed.push({ at: row.at, why: oneLine(messageOf(error)) });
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
	return `${went.stand} keeps of their git work stood in ${kept} (${went.named.length} past the ${DAYS} days they are kept for named now, which a pass a day or more after this one takes${eachSaid(went.named)}; ${went.waiting} named before, not yet a day ago; ${went.gone.length} taken now, holding ${went.gone.reduce((sum, one) => sum + one.bytes, 0)} bytes${eachSaid(went.gone)}; ${went.stayed.length} past them that stay${stayed})${notTaken}`;
}
