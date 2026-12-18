/**
 * What sessions were told of their own record, for one UTC day on
 * this machine, judged against the bars that telling is held to.
 *
 * A session is told a short block of counts about its own record at
 * a landing (`lib/mesh/own-reading.ts`), and each saying is kept as a
 * line of a day's file. The telling is held to bars: said at a
 * landing or a quiet stretch alone, said only where a count moved,
 * landings under one mission never fewer than before, and no session
 * ended with work of the person's open. Until 18 December 2026 each
 * machine's day was read by asking a session there to run a script,
 * a turn each, and the person's own machine could be read by nobody
 * from outside it. This counts the day each morning, so it is read
 * where it was kept and, from another machine, with no hand.
 *
 * It counts as `reading_day.py` does, the measure beside the design
 * of the telling, which stays the authority; four things differ, and
 * each is said. It reads the day's file and the seven before it,
 * since no reader of a line looks back further. It counts only the
 * ends this machine's humus says were on this machine, their day
 * read in UTC. And it sets aside the sayings and ends of sessions
 * this realm's record of sessions doesn't name, with how many, since
 * a machine keeps every realm's lines in one file and no line says
 * its realm. And it says how many of the day's sayings say their
 * mission's time: a fall is judged only between two that do, and a
 * machine keeps sayings of both kinds while one session there runs a
 * harness from before the time was kept, so without the count a day
 * with no fall reads the same as a day where none could be seen.
 *
 * A machine that keeps no humus says so: no end read is not no end.
 *
 * The counts are offered to the folder a run from another machine
 * may read (`counts-shared.ts`): numbers, the day, and each named
 * cell by its six-character address, never a time or a session.
 *
 * It is a section of the daily measure, for the last whole UTC day.
 * Run by hand it prints the same:
 *
 *   node scripts/readings-day.ts [--day YYYY-MM-DD]
 */

import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { thisMachine } from "../lib/internal/machine/machine.ts";
import { sessionRealm } from "../lib/internal/machine/realm.ts";
import { stateDir } from "../lib/internal/paths.ts";
import { sessionRegistryDir } from "../lib/internal/quest/sessions/loaded.ts";
import { humusDir } from "../lib/internal/quest/sessions/necromass.ts";
import { isRecord } from "../lib/internal/record.ts";
import { COUNTED } from "../lib/mesh/own-reading.ts";
import type { Counted, LeftOut } from "./counts-shared.ts";
import { nodesRealm } from "./runs-by-pair.ts";
import { lastWholeDay } from "./splits-on-sign.ts";

/** The section's name in the folder of counts. */
export const TOLD_COUNT = "readings-day";

/** A line of a record, as its file keeps one. */
type Line = Readonly<Record<string, unknown>>;

/** A count compared only where both lines say it: a null is not a saying. */
const SAID_BY_SOME = ["not_known"] as const;

/** The two moments a reading may be said at. */
const MOMENTS: readonly unknown[] = ["landing", "idle"];

/** How many days before the day are read: no reader looks back further. */
const DAYS_BEFORE = 7;

const HOUR_MS = 3_600_000;
const DAY_MS = 24 * HOUR_MS;

/** A day, with no time of day. */
const A_DAY = /^\d{4}-\d{2}-\d{2}$/;

/** A cell's address. */
const AN_ADDRESS = /^[A-Z0-9]{6}$/;

/** A session's id, as a file's name may hold one. */
const A_SESSION = /^(?!\.\.?$)[A-Za-z0-9._-]+$/;

/** A time as a line writes one, its offset last and none read as UTC. */
const A_STAMP =
	/^\d{4}-\d{2}-\d{2}[T ]\d{2}:\d{2}(?::\d{2}(?:\.\d+)?)?(Z|[+-]\d{2}:\d{2})?$/;

/** The most cells one line of the section names. */
const MOST_NAMED = 20;

/** A saying whose landings are fewer than at its session's saying before. */
export interface Fall {
	readonly cell: string;
	readonly from: number;
	readonly to: number;
}

/** A session that ended with something open at its last reading. */
export interface EndNamed {
	readonly cell: string;
	readonly undelivered: number;
	readonly open: number;
	/** Whole hours from its last reading to its end, where both say a time. */
	readonly hoursSinceTold?: number;
}

/** The day's ends, sorted by what each session's last reading said. */
export interface EndsJudged {
	readonly ended: number;
	/** Ended with no reading at all, which no bar can judge. */
	readonly neverTold: number;
	/** Open and undelivered above nought: work of the person's. The bar. */
	readonly withWorkOpen: readonly EndNamed[];
	/** Open above nought for a cell's ask, which is that cell's to close. */
	readonly openForACell: readonly EndNamed[];
	/** Nothing open and an asker read as the person. */
	readonly undeliveredOnly: number;
}

/** A day's sayings and ends, judged. */
export interface DayJudged {
	readonly day: string;
	readonly readings: number;
	readonly sessions: number;
	readonly cells: number;
	readonly landing: number;
	readonly idle: number;
	/** Said at neither moment. A bar: none. */
	readonly saidElsewhere: number;
	/** Said with no count moved since the session's saying before. A bar: none. */
	readonly saidUnchanged: number;
	/** Falls of landings between two lines of one mission's time. A bar: none. */
	readonly fell: readonly Fall[];
	/** Falls where a line says no mission's time, which can't be judged. */
	readonly fellNotJudged: readonly Fall[];
	readonly unstatedTold: number;
	readonly statedWithinADay: number;
	/**
	 * The day's sayings that say their mission's time. A fall is judged
	 * only between two of them, so this is how much of the day could be.
	 */
	readonly missionTimeSaid: number;
	/** The ends, or undefined where no humus was read. */
	readonly ends: EndsJudged | undefined;
	/** Whether every bar that could be judged holds. */
	readonly holds: boolean;
}

/** A value as text: a string or a number as written, anything else as none. */
function said(value: unknown): string {
	if (typeof value === "string") return value;
	return typeof value === "number" ? String(value) : "";
}

/** A count as a number, nought where the line says none. */
function number(value: unknown): number {
	return typeof value === "number" && Number.isFinite(value) ? value : 0;
}

/** Whether two lines say the same of one key, none said read as null. */
const same = (before: unknown, after: unknown): boolean =>
	(before ?? null) === (after ?? null);

/** A cell by its address, or the words for one of another shape. */
function named(cell: unknown): string {
	return typeof cell === "string" && AN_ADDRESS.test(cell)
		? cell
		: "another cell";
}

/** When a stamp says, or undefined where it says no time that can be read. */
function moment(stamp: unknown): number | undefined {
	if (typeof stamp !== "string") return undefined;
	const found = A_STAMP.exec(stamp);
	if (found === null) return undefined;
	const written = stamp.replace(" ", "T");
	const at = Date.parse(found[1] === undefined ? `${written}Z` : written);
	return Number.isFinite(at) ? at : undefined;
}

/** The UTC day a stamp falls on, whatever offset it is written with. */
function utcDay(stamp: unknown): string | undefined {
	const at = moment(stamp);
	return at === undefined ? undefined : new Date(at).toISOString().slice(0, 10);
}

/**
 * Each session's sayings, oldest first. A session carried to another
 * machine copies its last line there once, unchanged, so a saying is
 * one by its session and its time, however many files hold it.
 */
function sayingsBySession(
	readings: readonly unknown[],
): Map<string, readonly Line[]> {
	const bySession = new Map<string, Map<string, Line>>();
	for (const line of readings) {
		if (!isRecord(line)) continue;
		if (line.kind !== undefined && line.kind !== "reading") continue;
		const session = said(line.session);
		if (session === "") continue;
		const once = bySession.get(session) ?? new Map<string, Line>();
		once.set(said(line.at), line);
		bySession.set(session, once);
	}
	const ordered = new Map<string, readonly Line[]>();
	for (const [session, once] of bySession) {
		const byTime = [...once].sort(([a], [b]) => (a < b ? -1 : Number(a > b)));
		ordered.set(
			session,
			byTime.map(([, line]) => line),
		);
	}
	return ordered;
}

/** Whether `after` was said with no count moved since `before`. */
function unchanged(before: Line, after: Line): boolean {
	return (
		COUNTED.every((key) => same(before[key], after[key])) &&
		SAID_BY_SOME.every(
			(key) =>
				(before[key] ?? null) === null ||
				(after[key] ?? null) === null ||
				before[key] === after[key],
		)
	);
}

/**
 * The fall `after` says since `before`, and whether one mission's
 * time judges it; undefined where its landings are no fewer, or where
 * the two lines say different times, a mission stated anew, under
 * which the count begins again honestly.
 */
function fallBetween(
	before: Line,
	after: Line,
): { readonly fall: Fall; readonly judged: boolean } | undefined {
	const from = number(before.landings);
	const to = number(after.landings);
	if (to >= from || !same(before.mission, after.mission)) return undefined;
	const was = before.mission_at ?? null;
	const now = after.mission_at ?? null;
	const judged = was !== null && now !== null;
	if (judged && was !== now) return undefined;
	return { fall: { cell: named(after.cell), from, to }, judged };
}

/**
 * Whether a session told on `day` that no mission is stated was told
 * one within a day after: undefined where it was never told so.
 */
function statedAfter(told: readonly Line[], day: string): boolean | undefined {
	const first = told.find(
		(line) => said(line.at).startsWith(day) && line.mission === "unstated",
	);
	if (first === undefined) return undefined;
	const since = moment(first.at);
	if (since === undefined) return false;
	return told.some((line) => {
		const at = moment(line.at);
		return (
			line.mission === "stated" &&
			at !== undefined &&
			since < at &&
			at - since <= DAY_MS
		);
	});
}

/**
 * The ends sorted by each session's last reading: the last line read
 * from the files, or the one its humus line carries where that is the
 * newer, as a cell's whose machine is gone.
 */
function endsJudged(
	ended: ReadonlyMap<string, Line>,
	bySession: ReadonlyMap<string, readonly Line[]>,
): EndsJudged {
	const withWorkOpen: EndNamed[] = [];
	const openForACell: EndNamed[] = [];
	let neverTold = 0;
	let undeliveredOnly = 0;
	for (const [session, line] of ended) {
		let last: Line | undefined = bySession.get(session)?.at(-1);
		const carried = line.last_reading;
		if (
			isRecord(carried) &&
			(last === undefined || said(carried.at) > said(last.at))
		) {
			last = carried;
		}
		if (last === undefined) {
			neverTold += 1;
			continue;
		}
		const undelivered = number(last.undelivered);
		const open = number(last.open);
		if (open <= 0) {
			if (undelivered > 0) undeliveredOnly += 1;
			continue;
		}
		const at = moment(line.ended);
		const toldAt = moment(last.at);
		(undelivered > 0 ? withWorkOpen : openForACell).push({
			cell: named(line.cell || last.cell),
			undelivered,
			open,
			...(at === undefined || toldAt === undefined
				? {}
				: { hoursSinceTold: Math.floor((at - toldAt) / HOUR_MS) }),
		});
	}
	return {
		ended: ended.size,
		neverTold,
		withWorkOpen,
		openForACell,
		undeliveredOnly,
	};
}

/**
 * The day `day` judged from `readings`, every line read of it and of
 * the days before, and from `ended`, the newest humus line of each
 * session that ended that day, or undefined where no humus was read.
 */
export function judged(
	day: string,
	readings: readonly unknown[],
	ended: ReadonlyMap<string, Line> | undefined,
): DayJudged {
	const bySession = sayingsBySession(readings);
	const today = [...bySession.values()]
		.flat()
		.filter((line) => said(line.at).startsWith(day));
	let saidUnchanged = 0;
	let unstatedTold = 0;
	let statedWithinADay = 0;
	const fell: Fall[] = [];
	const fellNotJudged: Fall[] = [];
	for (const told of bySession.values()) {
		for (const [index, after] of told.entries()) {
			const before = told[index - 1];
			if (before === undefined || !said(after.at).startsWith(day)) continue;
			if (unchanged(before, after)) saidUnchanged += 1;
			const fall = fallBetween(before, after);
			if (fall !== undefined) {
				(fall.judged ? fell : fellNotJudged).push(fall.fall);
			}
		}
		const stated = statedAfter(told, day);
		if (stated !== undefined) unstatedTold += 1;
		if (stated === true) statedWithinADay += 1;
	}
	const saidElsewhere = today.filter(
		(line) => !MOMENTS.includes(line.when),
	).length;
	const ends = ended === undefined ? undefined : endsJudged(ended, bySession);
	return {
		day,
		readings: today.length,
		sessions: new Set(today.map((line) => said(line.session))).size,
		cells: new Set(today.map((line) => said(line.cell))).size,
		landing: today.filter((line) => line.when === "landing").length,
		idle: today.filter((line) => line.when === "idle").length,
		saidElsewhere,
		saidUnchanged,
		fell,
		fellNotJudged,
		unstatedTold,
		statedWithinADay,
		missionTimeSaid: today.filter((line) => typeof line.mission_at === "string")
			.length,
		ends,
		holds:
			saidElsewhere === 0 &&
			saidUnchanged === 0 &&
			fell.length === 0 &&
			(ends?.withWorkOpen.length ?? 0) === 0,
	};
}

/** Every JSON object the file at `path` holds, a line each; none where it can't be read. */
function linesOf(path: string): Line[] {
	let text: string;
	try {
		text = readFileSync(path, "utf8");
	} catch {
		// No file for the day, or one that can't be read: it holds no line.
		return [];
	}
	const lines: Line[] = [];
	for (const raw of text.split("\n")) {
		try {
			const line: unknown = JSON.parse(raw);
			if (isRecord(line)) lines.push(line);
		} catch {
			// A line that is no JSON, as one cut short: not a line of the record.
		}
	}
	return lines;
}

/** The days from `first` to `last` days after `day`, oldest first; none for no day. */
function daysBeside(day: string, first: number, last: number): string[] {
	if (!A_DAY.test(day)) return [];
	const at = Date.parse(`${day}T00:00:00Z`);
	if (!Number.isFinite(at)) return [];
	const days: string[] = [];
	for (let n = first; n <= last; n += 1) {
		days.push(new Date(at + n * DAY_MS).toISOString().slice(0, 10));
	}
	return days;
}

/** The lines `dir` keeps of `day` and of the days before it that a reader looks back to. */
function readingsOf(dir: string, day: string): Line[] {
	return daysBeside(day, -DAYS_BEFORE, 0).flatMap((name) =>
		linesOf(join(dir, `${name}.jsonl`)),
	);
}

/** Whether a humus line says something that is not nothing: words left, as a list of them. */
const holdsWords = (value: unknown): boolean =>
	Array.isArray(value) ? value.length > 0 : Boolean(value);

/**
 * The newest humus line of each session that ended on the UTC day
 * `day` on `machine`, or undefined where `humus` holds no machine's
 * file of any day: nothing read, which is not nothing ended.
 *
 * A machine's file is named for the day as that machine writes it and
 * a line's stamp may carry an offset, so the files of the day before
 * and after are read too and a line is kept by its stamp read in UTC.
 * A lasting machine's humus holds other machines' ends, whose
 * readings lie elsewhere, so only lines that name `machine` count. A
 * septum with no words of its own is a log carried on, not an end.
 */
export function endsOf(
	humus: string,
	day: string,
	machine: string,
): Map<string, Line> | undefined {
	let machines: string[];
	try {
		machines = readdirSync(humus, { withFileTypes: true })
			.filter((entry) => entry.isDirectory())
			.map((entry) => entry.name)
			.filter((name) =>
				readdirSync(join(humus, name)).some((file) => file.endsWith(".jsonl")),
			)
			.sort();
	} catch {
		// No humus here, as on a machine no sweep writes one for.
		return undefined;
	}
	if (machines.length === 0) return undefined;
	const newest = new Map<string, Line>();
	for (const name of daysBeside(day, -1, 1)) {
		for (const folder of machines) {
			for (const line of linesOf(join(humus, folder, `${name}.jsonl`))) {
				const session = said(line.session);
				if (session === "" || utcDay(line.ended) !== day) continue;
				if (line.machine !== machine) continue;
				if (
					line.how === "septum" &&
					!holdsWords(line.learnt) &&
					!holdsWords(line.undone)
				) {
					continue;
				}
				const was = newest.get(session);
				if (was === undefined || said(line.ended) >= said(was.ended)) {
					newest.set(session, line);
				}
			}
		}
	}
	return newest;
}

/** A named end as a row of the folder of counts. */
function endRow(kind: string, end: EndNamed): Record<string, string | number> {
	return {
		kind,
		cell: end.cell,
		undelivered: end.undelivered,
		open: end.open,
		...(end.hoursSinceTold === undefined
			? {}
			: { "hours-since-told": end.hoursSinceTold }),
	};
}

/**
 * What `day` offers the folder of counts: the day's row, then a row
 * for each fall and each end named, a cell by its address; or why
 * nothing is offered, where `leftOut` says the count is not of the
 * work realm. Where no humus was read the day's row says the ends
 * were not kept and gives none of them a nought.
 */
export function toldCounted(
	day: DayJudged,
	leftOut: string | undefined,
): Counted | LeftOut {
	if (leftOut !== undefined) return { name: TOLD_COUNT, leftOut };
	const { ends } = day;
	const rows: Record<string, string | number>[] = [
		{
			kind: "day",
			day: day.day,
			readings: day.readings,
			sessions: day.sessions,
			cells: day.cells,
			landing: day.landing,
			idle: day.idle,
			"said-elsewhere": day.saidElsewhere,
			"said-unchanged": day.saidUnchanged,
			"landings-fell": day.fell.length,
			"fell-not-judged": day.fellNotJudged.length,
			"unstated-told": day.unstatedTold,
			"stated-within-a-day": day.statedWithinADay,
			"mission-time-said": day.missionTimeSaid,
			...(ends === undefined
				? { ends: "not-kept" }
				: {
						ends: "read",
						ended: ends.ended,
						"ended-never-told": ends.neverTold,
						"ended-with-work-open": ends.withWorkOpen.length,
						"ended-open-for-a-cell": ends.openForACell.length,
						"ended-undelivered-only": ends.undeliveredOnly,
					}),
			holds: day.holds ? "yes" : "no",
		},
	];
	for (const fall of day.fell) rows.push({ kind: "landings-fell", ...fall });
	for (const fall of day.fellNotJudged) {
		rows.push({ kind: "fell-not-judged", ...fall });
	}
	for (const end of ends?.withWorkOpen ?? []) {
		rows.push(endRow("ended-with-work-open", end));
	}
	for (const end of ends?.openForACell ?? []) {
		rows.push(endRow("ended-open-for-a-cell", end));
	}
	return { name: TOLD_COUNT, day: day.day, rows };
}

/** A count and the cells behind it, the first {@link MOST_NAMED} named. */
function countNamed(each: readonly string[]): string {
	if (each.length === 0) return "0";
	const shown = each.slice(0, MOST_NAMED).join("; ");
	const more = each.length - MOST_NAMED;
	return `${each.length} (${shown}${more > 0 ? `; and ${more} more` : ""})`;
}

const fallSaid = (fall: Fall) => `${fall.cell} ${fall.from} to ${fall.to}`;

const endSaid = (end: EndNamed) =>
	`${end.cell}, open ${end.open}${
		end.hoursSinceTold === undefined
			? ""
			: `, told ${end.hoursSinceTold} hours before`
	}`;

/** What was set aside as no session of this realm's. */
export interface SetAside {
	readonly sayings: number;
	readonly ends: number;
}

/** The measure's section for a day judged, with what was set aside. */
export function formatTold(day: DayJudged, aside: SetAside): string {
	const { ends } = day;
	const lines = [
		`## What Sessions Were Told of Their Own Record, ${day.day}`,
		"",
		"Each time a session is told the counts of its own record, its machine keeps a line. These are the day's lines on this machine, judged against the bars the telling is held to, with the day's ends this machine's humus says were here.",
		"",
		`- Sayings: ${day.readings}, to ${day.sessions} sessions of ${day.cells} cells (at a landing ${day.landing}, at a quiet stretch ${day.idle})`,
		`- Said at another moment: ${day.saidElsewhere}`,
		`- Said with no count moved: ${day.saidUnchanged}`,
		`- Sayings with fewer landings than the one before, under one mission: ${countNamed(day.fell.map(fallSaid))}`,
		`- Falls no mission's time can judge: ${countNamed(day.fellNotJudged.map(fallSaid))}`,
		`- Sessions told no mission is stated: ${day.unstatedTold}; told one within a day: ${day.statedWithinADay}`,
		`- Sayings that say their mission's time, by which a fall is judged: ${day.missionTimeSaid} of ${day.readings}`,
	];
	if (ends === undefined) {
		lines.push(
			"",
			"This machine keeps no humus, so no end of the day is read.",
		);
	} else {
		lines.push(
			`- Ended: ${ends.ended}; with no reading at all: ${ends.neverTold}`,
			`- Ended with work of the person's open: ${countNamed(ends.withWorkOpen.map(endSaid))}`,
			`- Ended with work open for a cell: ${countNamed(ends.openForACell.map(endSaid))}`,
			`- Ended with nothing open and an asker read as the person: ${ends.undeliveredOnly}`,
		);
	}
	if (aside.sayings > 0 || aside.ends > 0) {
		lines.push(
			"",
			`Set aside, as of sessions this realm's record of sessions doesn't name: ${aside.sayings} sayings and ${aside.ends} ends.`,
		);
	}
	lines.push("", day.holds ? "It holds." : "It does not hold.", "");
	return lines.join("\n");
}

/** Where a day's sayings and ends are read, and whose they are. */
export interface ToldPlaces {
	/** The folder of the machine's record of readings, a file a UTC day. */
	readonly readings: string;
	/** The humus, a folder a machine. */
	readonly humus: string;
	/** This machine, as a humus line names it. */
	readonly machine: string;
	/** Whether this realm's record of sessions names the session. */
	ours(session: string): boolean;
	/** Why the count is not the work realm's, or undefined where it is. */
	notWork(): string | undefined;
}

/** This machine's places, its sessions told by the quest workflow's record of each. */
function placesHere(): ToldPlaces {
	const sessions = sessionRegistryDir();
	return {
		readings: stateDir("readings"),
		humus: humusDir(),
		machine: thisMachine(),
		ours: (session) =>
			A_SESSION.test(session) && existsSync(join(sessions, `${session}.json`)),
		notWork: () =>
			nodesRealm() === "work" && sessionRealm().kind === "home"
				? undefined
				: "this machine's sessions are not the work realm's",
	};
}

/**
 * The section for `day` and what it offers the folder of counts, read
 * from `places`: only the sayings and ends of sessions this realm's
 * record names, the rest set aside and counted. A failure is said in
 * the section's place rather than costing the morning its report, and
 * its rows are left out in fixed words, since a failure's own may
 * name a path.
 */
export function toldOfDay(
	day: string,
	places: ToldPlaces = placesHere(),
): { readonly section: string; readonly counted: Counted | LeftOut } {
	try {
		const all = readingsOf(places.readings, day);
		const ended = endsOf(places.humus, day, places.machine);
		const own = (line: Line) => places.ours(said(line.session));
		const others = judged(
			day,
			all.filter((line) => !own(line)),
			undefined,
		);
		const ours =
			ended === undefined
				? undefined
				: new Map([...ended].filter(([, line]) => own(line)));
		const told = judged(day, all.filter(own), ours);
		return {
			section: formatTold(told, {
				sayings: others.readings,
				ends: (ended?.size ?? 0) - (ours?.size ?? 0),
			}),
			counted: toldCounted(told, places.notWork()),
		};
	} catch (error) {
		const why = error instanceof Error ? error.message : String(error);
		return {
			section: `## What Sessions Were Told of Their Own Record, ${day}\n\nNot counted: ${why}\n`,
			counted: { name: TOLD_COUNT, leftOut: "it couldn't be counted" },
		};
	}
}

if (import.meta.main) {
	const [flag, asked] = process.argv.slice(2);
	const day = flag === "--day" && asked ? asked : lastWholeDay(Date.now());
	process.stdout.write(toldOfDay(day).section);
}
