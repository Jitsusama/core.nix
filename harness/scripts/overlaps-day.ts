/**
 * One UTC day's overlaps between cells, counted from the hyphae this
 * machine keeps: the hyphae whose sessions a harness told they share
 * it and whether each then said what it holds, who found each overlap
 * a cell said its side of, and how long a telling stood before its
 * cell said.
 *
 * Joel, 14 December: «cells are able to coordinate to reduce overlap
 * of work, reduce the amount of work that conflicts with each other».
 * A session's harness tells it of a cell on the same work, the cells
 * settle it by a rule and each says its side with `mesh_settle`
 * (lib/mesh/overlap.ts), and every telling and saying is a line of
 * the hypha's own record, in a file a machine. Whether that bends
 * anything is three numbers: the shared hyphae not settled, the
 * overlaps the cells' own harnesses found against those a hub, the
 * person or a merge found, and the time from a telling to its
 * saying. On 17 December they were read by one cell's hand, a hypha
 * at a time, and the first nine sessions to settle on a cloud machine
 * were found only by asking a node for one file.
 *
 * A hypha's folder is what every machine's node already shares home,
 * so home counts every machine's lines and any machine counts what it
 * keeps. It is a section of the daily measure, for the last whole UTC
 * day, so each machine reads it daily and no cell keeps the count.
 *
 * A cell's word for who found an overlap is not taken where the
 * record holds a telling before its saying that names the two: two
 * of the first three cells to settle said a hub or the cells found
 * what a harness had told one of them of. Such a telling counts
 * whatever it was about, since cells told they share a hypha have
 * said their sides as work across hyphae. What a cell said it holds, and what an overlap across
 * hyphae is about, are a cell's own words and are printed nowhere:
 * the section holds counts, hyphae's ids, addresses and fixed words.
 *
 * Run by hand it prints the same:
 *
 *   node scripts/overlaps-day.ts [--day YYYY-MM-DD]
 */

import { questsDir } from "../lib/internal/paths.ts";
import { discoverQuests } from "../lib/internal/quest/discovery/discovery.ts";
import { ABOUT_CROWDED } from "../lib/mesh/crowded.ts";
import { ABOUT_HEADS } from "../lib/mesh/heads.ts";
import { ABOUT_OUTCOME } from "../lib/mesh/neighbours.ts";
import {
	ABOUT_QUEST,
	FINDERS,
	type Finder,
	type Holds,
	type OverlapLine,
	overlapsOf,
	type Stance,
} from "../lib/mesh/overlap.ts";
import { lastWholeDay, strayArguments } from "./splits-on-sign.ts";

const DAY_MS = 86_400_000;

/** A hypha's lines of overlaps, every machine's, oldest first. */
export interface HyphaLines {
	/** The hypha's id. */
	readonly hypha: string;
	readonly lines: readonly OverlapLine[];
}

/** A hypha a harness told sessions they share, as a day's end found it. */
export interface SharedHypha {
	readonly hypha: string;
	/** The cells told that day that they share it, in order of address. */
	readonly told: readonly string[];
	/** Those of them that had not said what they hold by the day's end. */
	readonly unsaid: readonly string[];
	/** Whether each had said, at most one the whole and not all none. */
	readonly settled: boolean;
}

/** One saying of a day: a cell said what it holds of what it shares. */
export interface Saying {
	readonly hypha: string;
	readonly cell: string;
	/** Whether it is its own hypha that is shared, else work across hyphae. */
	readonly onHypha: boolean;
	readonly how: Stance;
	/** Who found it: a harness where a telling came before, else as said. */
	readonly found: Finder;
	/** Who the cell said found it. */
	readonly said: Finder;
	/** Seconds from the first telling to a first saying, where one came before. */
	readonly seconds: number | undefined;
	/** Whether the cell had said of the same thing before. */
	readonly again: boolean;
}

/** A day's tellings, by what each is about. */
export interface Tellings {
	/** Of a hypha shared with another live session. */
	readonly hypha: number;
	/** Of pushed heads git can't join. */
	readonly heads: number;
	/** Of a file many cells change. */
	readonly crowded: number;
	/** Of the work that reads nearest a new hypha's. */
	readonly outcome: number;
	/** Those that looked and named no cell. */
	readonly none: number;
}

/** What the hyphae a machine keeps say of one day's overlaps. */
export interface OverlapsDay {
	readonly day: string;
	readonly shared: readonly SharedHypha[];
	readonly sayings: readonly Saying[];
	readonly tellings: Tellings;
}

/**
 * The overlaps of every hypha under `questsRoot` that keeps a line, in
 * order of id.
 */
export function overlapsKept(questsRoot: string): HyphaLines[] {
	const { quests } = discoverQuests(questsRoot).index;
	return [...quests.entries()]
		.map(([hypha, entry]) => ({ hypha, lines: overlapsOf(entry.dir) }))
		.filter(({ lines }) => lines.length > 0)
		.sort((a, b) => a.hypha.localeCompare(b.hypha));
}

/** Whether `line` is of its own hypha being shared. */
const ofHypha = (line: OverlapLine): boolean => line.about === ABOUT_QUEST;

/**
 * Whether `line` is a telling, at or before `saying`, of the cells it
 * is between: its cell told of one it names, or one it names told of
 * it.
 */
function toldBefore(line: OverlapLine, saying: Holds): boolean {
	if (line.kind !== "told") return false;
	if (Date.parse(line.at) > Date.parse(saying.at)) return false;
	return line.cell === saying.cell
		? line.with.some((one) => saying.with.includes(one))
		: saying.with.includes(line.cell) && line.with.includes(saying.cell);
}

/** How `hypha` stood at `end`, given the cells told on `day` that they share it. */
function sharedOn(
	{ hypha, lines }: HyphaLines,
	day: string,
	end: number,
): SharedHypha[] {
	const told = [
		...new Set(
			lines
				.filter(
					(line) =>
						line.kind === "told" &&
						ofHypha(line) &&
						line.with.length > 0 &&
						line.at.startsWith(day),
				)
				.map((line) => line.cell),
		),
	].sort((a, b) => a.localeCompare(b));
	if (told.length === 0) return [];
	const last = told.map((cell) =>
		lines
			.filter(
				(line): line is Holds =>
					line.kind === "holds" &&
					ofHypha(line) &&
					line.cell === cell &&
					Date.parse(line.at) < end,
			)
			.at(-1),
	);
	const unsaid = told.filter((_, at) => last[at] === undefined);
	const wholes = last.filter((line) => line?.how === "whole").length;
	const allNone = last.every((line) => line?.how === "none");
	return [
		{
			hypha,
			told,
			unsaid,
			settled: unsaid.length === 0 && wholes <= 1 && !allNone,
		},
	];
}

/** Each saying of `day` in `hypha`'s lines, in the order they were said. */
function sayingsOn({ hypha, lines }: HyphaLines, day: string): Saying[] {
	return lines.flatMap((line, at): Saying[] => {
		if (line.kind !== "holds" || !line.at.startsWith(day)) return [];
		const again = lines
			.slice(0, at)
			.some(
				(earlier) =>
					earlier.kind === "holds" &&
					earlier.cell === line.cell &&
					earlier.about === line.about,
			);
		const first = lines.find((earlier) => toldBefore(earlier, line));
		return [
			{
				hypha,
				cell: line.cell,
				onHypha: ofHypha(line),
				how: line.how,
				found: first === undefined ? line.found : "harness",
				said: line.found,
				seconds:
					first === undefined || again
						? undefined
						: Math.round((Date.parse(line.at) - Date.parse(first.at)) / 1000),
				again,
			},
		];
	});
}

/** The tellings of `day` among `lines`, by what each is about. */
function tellingsOn(lines: readonly OverlapLine[], day: string): Tellings {
	const told = lines.filter(
		(line) => line.kind === "told" && line.at.startsWith(day),
	);
	const naming = (about: string): number =>
		told.filter((line) => line.about === about && line.with.length > 0).length;
	return {
		hypha: naming(ABOUT_QUEST),
		heads: naming(ABOUT_HEADS),
		crowded: naming(ABOUT_CROWDED),
		outcome: naming(ABOUT_OUTCOME),
		none: told.filter((line) => line.with.length === 0).length,
	};
}

/**
 * What `kept` says of the UTC `day`: the hyphae told of that day as
 * they stood at its end, each saying of the day, and its tellings.
 */
export function overlapsOn(
	kept: readonly HyphaLines[],
	day: string,
): OverlapsDay {
	const end = Date.parse(`${day}T00:00:00.000Z`) + DAY_MS;
	const inOrder = kept.map(({ hypha, lines }) => ({
		hypha,
		lines: [...lines].sort((a, b) => Date.parse(a.at) - Date.parse(b.at)),
	}));
	return {
		day,
		shared: inOrder.flatMap((one) => sharedOn(one, day, end)),
		sayings: inOrder.flatMap((one) => sayingsOn(one, day)),
		tellings: tellingsOn(
			inOrder.flatMap((one) => one.lines),
			day,
		),
	};
}

/** `count` of a thing, by its name for one and for more. */
const some = (count: number, one: string, more: string): string =>
	`${count} ${count === 1 ? one : more}`;

/** How long the tellings of `sayings` stood, in a sentence. */
function timesSaid(sayings: readonly Saying[]): string {
	const times = sayings
		.flatMap((one) => one.seconds ?? [])
		.sort((a, b) => a - b);
	const middle = times[Math.floor((times.length - 1) / 2)];
	const longest = times.at(-1);
	return middle === undefined || longest === undefined
		? "No first saying of the day had a telling before it to time."
		: `From a telling to its cell's first saying: ${middle} s in the middle and ${longest} s at the longest, over ${times.length}.`;
}

/** The finders' sentence: how many sayings each found. */
function findersSaid(sayings: readonly Saying[]): string {
	const names: Readonly<Record<Finder, string>> = {
		harness: "Found by a harness",
		cells: "by the cells",
		hub: "by a hub",
		person: "by the person",
		merge: "at a merge",
	};
	const each = FINDERS.map(
		(finder) =>
			`${names[finder]}: ${sayings.filter((one) => one.found === finder).length}`,
	);
	const otherwise = sayings.filter(
		(one) => one.found === "harness" && one.said !== "harness",
	).length;
	return `${each.join("; ")}. A saying a telling came before is counted the harness's finding whatever its cell said: ${otherwise} said otherwise.`;
}

/** One saying as a raw line. */
function sayingLine(one: Saying): string {
	const found =
		one.found === one.said ? one.found : `${one.found} (said ${one.said})`;
	const after = one.again
		? "said again"
		: one.seconds === undefined
			? "no telling before it"
			: `${one.seconds} s after its telling`;
	return `said ${one.cell} of hypha ${one.hypha} ${one.onHypha ? "its own hypha" : "work across hyphae"}, ${one.how}, found ${found}, ${after}`;
}

const KNOWN_WRONG =
	"Known wrong: it counts only what the record holds. A session on a harness from before 17 December 2026 was told nothing and is counted nowhere; a session that ended untold, one past a down link and one parked leave a shared hypha uncounted; a hypha whose overlaps file was moved to its scratch folder is read as empty; a clash told by a change's number alone keeps no line; an overlap found at a merge, by a hub or by the person is counted only where a cell said so with mesh_settle; whether a session told was still live at the day's end is not read; and this machine reads only the hyphae its node has been sent.";

/**
 * The section saying a day's `count`: the hyphae told of and how they
 * stood, the tellings, who found what was said and how long it took,
 * then a raw line a hypha and a saying.
 */
export function formatOverlaps(count: OverlapsDay): string {
	const { day, shared, sayings, tellings } = count;
	const head = ["## Overlaps Between Cells", ""];
	const told = Object.values(tellings).reduce((sum, one) => sum + one, 0);
	if (shared.length === 0 && sayings.length === 0 && told === 0) {
		return [
			...head,
			`On ${day} UTC, by the hyphae this machine keeps: no harness told a session of an overlap and no cell said what it holds of one.`,
			"",
			KNOWN_WRONG,
			"",
		].join("\n");
	}
	const settled = shared.filter((one) => one.settled).length;
	const silent = shared.reduce((sum, one) => sum + one.unsaid.length, 0);
	const again = sayings.filter((one) => one.again).length;
	return [
		...head,
		`On ${day} UTC, by the hyphae this machine keeps: a harness told the sessions of ${some(shared.length, "hypha", "hyphae")} that they share it, ${settled} settled by the day's end (every session told has said what it holds, at most one the whole and not all none) and ${shared.length - settled} not, with ${some(silent, "session", "sessions")} told and silent. Tellings that named a cell: ${tellings.hypha} of a shared hypha, ${tellings.heads} of pushed heads git can't join, ${tellings.crowded} of a file many cells change, ${tellings.outcome} of a new hypha's nearest work; ${tellings.none} more looked for nearest work and named none.`,
		"",
		`Cells said what they hold ${some(sayings.length, "time", "times")}, ${again} of them saying again. ${findersSaid(sayings)} ${timesSaid(sayings)}`,
		"",
		...shared.map(
			(one) =>
				`hypha ${one.hypha} told ${one.told.join(", ")} silent ${one.unsaid.join(", ") || "none"} settled ${one.settled ? "yes" : "no"}`,
		),
		...(shared.length > 0 ? [""] : []),
		...sayings.map(sayingLine),
		...(sayings.length > 0 ? [""] : []),
		KNOWN_WRONG,
		"",
	].join("\n");
}

/** What this machine's hyphae say of `day`'s overlaps, as a measure's section. */
export function overlapsSection(day: string): string {
	return formatOverlaps(overlapsOn(overlapsKept(questsDir()), day));
}

const USAGE = "Usage: node scripts/overlaps-day.ts [--day YYYY-MM-DD]";

if (import.meta.main) {
	const args = process.argv.slice(2);
	const stray = strayArguments(args);
	if (stray.length > 0) {
		console.error(`Not an option this takes: ${stray.join(" ")}\n${USAGE}`);
		process.exit(2);
	}
	process.stdout.write(overlapsSection(args[1] ?? lastWholeDay(Date.now())));
}
