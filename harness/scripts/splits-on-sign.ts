/**
 * Cells a cell started in one UTC day, counted from the hyphae this
 * machine keeps, and apart, the ones started after their maker was
 * told its work had outgrown one cell, with no word of the person's.
 *
 * A session is told when its work has outgrown one cell
 * (lib/mesh/outgrown.ts), and each telling is a line of the record of
 * the machine that told it. No machine reads another's record, so on
 * 16 December the count of cells started on that telling could be read
 * only where each was told, machine by machine, by a cell asked to.
 * A hypha's folder is what every machine's node already shares home.
 * The first hypha a cell-started session makes says the cell it split
 * from, when its node counted the start and, where nobody's word but
 * that cell's is behind it, when that cell was last told
 * (extensions/quest-workflow/sessions/split-at-birth.ts). So home
 * counts its own hyphae, and so does any machine, of what it keeps.
 *
 * Each start is counted once, by the cell and the millisecond its node
 * counted it at: a started session that makes a second hypha with none
 * loaded says the same start again. A hypha that says the cell and no
 * time, as one made by a session on a build from before the times were
 * written, is a start of the day it was made, on no telling it says.
 *
 * A started session that makes no hypha of its own leaves none to
 * count, and a hypha says a telling only where its maker's presence
 * still held one. The session that started the cell keeps its own line
 * of the start, with the telling it came after, in its machine's
 * record of tellings (lib/mesh/outgrown.ts). So the count also reads
 * that record for the day, which is this machine's alone, and says
 * the two together: each maker's starts are the greater of what the
 * hyphae and the record say, since a start both say is one start and
 * nothing ties a line to a hypha.
 *
 * What is read is words a session wrote in a README or in that
 * record, so each is taken only in the shape the harness writes it,
 * an address, two times and a hold's id, and printed as that and
 * nothing more. A machine is named by the
 * record of its sessions the hypha keeps for it
 * (lib/internal/quest/sessions/seat-sessions.ts).
 *
 * It is the last section of the daily measure, for the last whole UTC
 * day, so each machine reads it daily and no cell keeps the count. Run
 * by hand it prints the same:
 *
 *   node scripts/splits-on-sign.ts [--day YYYY-MM-DD]
 */

import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { questsDir, stateDir } from "../lib/internal/paths.ts";
import { discoverQuests } from "../lib/internal/quest/discovery/discovery.ts";
import {
	SPLIT_FROM,
	splitFromOf,
} from "../lib/internal/quest/fields/split-from.ts";
import { isRecord } from "../lib/internal/record.ts";

/** A hypha that says a cell started the session that made it. */
export interface SplitHypha {
	/** The hypha's id. */
	readonly hypha: string;
	/** The cell its node counted the start toward. */
	readonly from: string;
	/** The UTC day of the start: the day it was counted, else the day the hypha was made. */
	readonly day: string;
	/** When the node counted the start, where it says: a UTC ISO time. */
	readonly at?: string;
	/** When that cell was last told the signs before the start, where it says both. */
	readonly told?: string;
	/** Each machine a session of the hypha ran on, in order of name. */
	readonly machines: readonly string[];
}

const DAY_MS = 86_400_000;
const DAY = /^\d{4}-\d{2}-\d{2}$/;

/** A time as the harness writes one in a hypha: UTC, with its «Z». */
const WRITTEN_TIME = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d{1,3})?Z$/;

/** The record a hypha keeps of one machine's sessions, by its file's name. */
const SEAT_SESSIONS = /^sessions-from-([A-Za-z0-9.][A-Za-z0-9.-]*)\.json$/;

/** The time `said` is, as the harness writes one, or nothing. */
function writtenTime(said: unknown): string | undefined {
	const time = said instanceof Date ? said.toISOString() : said;
	if (typeof time !== "string" || !WRITTEN_TIME.test(time)) return undefined;
	return Number.isNaN(Date.parse(time)) ? undefined : time;
}

/** Each machine the hypha in `dir` keeps a record of sessions for. */
function machinesOf(dir: string): string[] {
	let names: string[];
	try {
		names = readdirSync(join(dir, "attachments"));
	} catch {
		return [];
	}
	return names
		.flatMap((name) => SEAT_SESSIONS.exec(name)?.[1] ?? [])
		.sort((a, b) => a.localeCompare(b));
}

/** The day `said` is, as a hypha says the day it was made, or nothing. */
function writtenDay(said: unknown): string | undefined {
	const day = said instanceof Date ? said.toISOString().slice(0, 10) : said;
	return typeof day === "string" && DAY.test(day) ? day : undefined;
}

/**
 * Every hypha under `questsRoot` that says the cell it split from, in
 * order of id, with when the start was counted where it says. One that
 * says the cell or the time out of shape is left out; a telling out of
 * shape is no telling.
 */
export function splitHyphae(questsRoot: string): SplitHypha[] {
	const { quests } = discoverQuests(questsRoot).index;
	return [...quests.entries()]
		.flatMap(([hypha, entry]): SplitHypha[] => {
			const extra = entry.doc.frontMatter._extra;
			const from = splitFromOf(extra?.[SPLIT_FROM]);
			const saidAt = extra?.["split-at"];
			const at = writtenTime(saidAt);
			if (from === undefined) return [];
			if (saidAt !== undefined && at === undefined) return [];
			const day = at?.slice(0, 10) ?? writtenDay(entry.doc.frontMatter.started);
			if (day === undefined) return [];
			const told =
				at === undefined ? undefined : writtenTime(extra?.["split-told"]);
			return [
				{
					hypha,
					from,
					day,
					...(at === undefined ? {} : { at }),
					...(told === undefined ? {} : { told }),
					machines: machinesOf(entry.dir),
				},
			];
		})
		.sort((a, b) => a.hypha.localeCompare(b.hypha));
}

/**
 * The starts among `hyphae` of the UTC `day`, each once, in the order
 * they were counted, those that say no time first. A start several
 * hyphae say is the first of them by id, with the telling any of them
 * says; a hypha that says no time is a start of its own.
 */
export function splitsOn(
	hyphae: readonly SplitHypha[],
	day: string,
): SplitHypha[] {
	const starts = new Map<string, SplitHypha>();
	const ordered = [...hyphae].sort((a, b) => a.hypha.localeCompare(b.hypha));
	for (const one of ordered) {
		if (one.day !== day) continue;
		const key = one.at === undefined ? one.hypha : `${one.from} ${one.at}`;
		const first = starts.get(key);
		if (first === undefined) starts.set(key, one);
		else if (first.told === undefined && one.told !== undefined) {
			starts.set(key, { ...first, told: one.told });
		}
	}
	const counted = (one: SplitHypha): number =>
		one.at === undefined ? Date.parse(one.day) - 1 : Date.parse(one.at);
	return [...starts.values()].sort((a, b) => counted(a) - counted(b));
}

/** A cell a session on this machine started, as its record of tellings keeps the start. */
export interface RecordedSplit {
	/** The cell that started it. */
	readonly from: string;
	/** When the start was answered: a UTC ISO time. */
	readonly at: string;
	/** When that cell was last told the signs before it, where it was. */
	readonly told?: string;
	/** The id the start's answer said it is held by. */
	readonly held?: string;
	/** The machine the start's answer named. */
	readonly machine?: string;
}

/** A hold's id, as a start's answer says one. */
const HELD = /^[A-Za-z0-9._-]{1,64}$/;

/** A machine's name, as a start's answer says one. */
const MACHINE = /^[A-Za-z0-9][A-Za-z0-9.-]{0,252}$/;

/** `said` where it is a string in the shape `as`, or nothing. */
function shaped(said: unknown, as: RegExp): string | undefined {
	return typeof said === "string" && as.test(said) ? said : undefined;
}

/** The start of `day` that `line` of the record keeps, or nothing. */
function recordedSplit(line: string, day: string): RecordedSplit | undefined {
	let kept: unknown;
	try {
		kept = JSON.parse(line);
	} catch {
		// A torn line keeps no start.
		return undefined;
	}
	if (!isRecord(kept) || kept.kind !== "split") return undefined;
	const from = splitFromOf(kept.cell);
	const at = writtenTime(kept.at);
	if (from === undefined || at === undefined) return undefined;
	if (!at.startsWith(day)) return undefined;
	const said = writtenTime(kept.told_at);
	const told =
		said !== undefined && Date.parse(said) <= Date.parse(at) ? said : undefined;
	const held = shaped(kept.held, HELD);
	const machine = shaped(kept.machine, MACHINE);
	return {
		from,
		at,
		...(told === undefined ? {} : { told }),
		...(held === undefined ? {} : { held }),
		...(machine === undefined ? {} : { machine }),
	};
}

/**
 * The cells sessions on this machine started on the UTC `day`, as the
 * day's file of the record of tellings in `dir` keeps them, in the
 * order they were answered. A line out of shape keeps no start, a
 * telling later than its start is no telling, and a day with no file
 * keeps none.
 */
export function recordedSplits(dir: string, day: string): RecordedSplit[] {
	if (!DAY.test(day)) return [];
	let text: string;
	try {
		text = readFileSync(join(dir, `${day}.jsonl`), "utf8");
	} catch {
		// No file for the day: the record keeps no start of it.
		return [];
	}
	return text
		.split("\n")
		.flatMap((line) => recordedSplit(line, day) ?? [])
		.sort((a, b) => Date.parse(a.at) - Date.parse(b.at));
}

/**
 * How many cells were started by a cell and how many of them after a
 * telling, by `starts` the hyphae say and `recorded` the record keeps:
 * each maker's are the greater of the two, so a start both say is
 * counted once.
 */
export function splitsTogether(
	starts: readonly SplitHypha[],
	recorded: readonly RecordedSplit[],
): { readonly started: number; readonly told: number } {
	const told = (some: readonly { readonly told?: string }[]): number =>
		some.filter((one) => one.told !== undefined).length;
	const makers = new Set([...starts, ...recorded].map((one) => one.from));
	let together = { started: 0, told: 0 };
	for (const maker of makers) {
		const said = starts.filter((one) => one.from === maker);
		const kept = recorded.filter((one) => one.from === maker);
		together = {
			started: together.started + Math.max(said.length, kept.length),
			told: together.told + Math.max(told(said), told(kept)),
		};
	}
	return together;
}

/** What the record of tellings keeps of the day, then the two counts together. */
function formatRecorded(
	starts: readonly SplitHypha[],
	recorded: readonly RecordedSplit[],
): string[] {
	if (recorded.length === 0) {
		return [
			"This machine's own record of tellings keeps no cell a session here started that day.",
			"",
		];
	}
	const after = recorded.filter((one) => one.told !== undefined).length;
	const together = splitsTogether(starts, recorded);
	return [
		`By this machine's own record of tellings, cells that sessions here started that day: ${recorded.length}, of which after a telling: ${after}. The record doesn't say whether a word of the person's stood beside a start. With each maker's starts taken as the greater of what the hyphae and the record say, so that none is counted twice, cells started by a cell: ${together.started}, of which after a telling: ${together.told}.`,
		"",
		...recorded.map(
			(one) =>
				`record split-from ${one.from} told ${one.told ?? "none"} at ${one.at} held ${one.held ?? "none said"} on ${one.machine ?? "no machine it names"}`,
		),
		"",
	];
}

/**
 * The section saying `day`'s `starts`: the counts, then a raw line for
 * each, then what the machine's own record of tellings keeps of the
 * day in `recorded`, and the two together.
 */
export function formatSplits(
	day: string,
	starts: readonly SplitHypha[],
	recorded: readonly RecordedSplit[] = [],
): string {
	const onSign = starts.filter((one) => one.told !== undefined);
	const them = onSign.length === 1 ? "its maker was" : "their makers were";
	const timeless = starts.filter((one) => one.at === undefined).length;
	const undated =
		timeless === 0
			? ""
			: ` ${timeless} of the ${starts.length} ${timeless === 1 ? "says" : "say"} no time or telling and ${timeless === 1 ? "is" : "are"} counted by the day ${timeless === 1 ? "its hypha was" : "their hyphae were"} made.`;
	const lines = starts.map(
		(one) =>
			`hypha ${one.hypha} split-from ${one.from} split-told ${one.told ?? "none said"} split-at ${one.at ?? "none said"} on ${one.machines.join(", ") || "no machine it names"}`,
	);
	return [
		"## Cells Started by Cells",
		"",
		`On ${day} UTC, by the hyphae this machine keeps: ${starts.length} cells were started by a cell, ${onSign.length} of them after ${them} told ${onSign.length === 1 ? "its" : "their"} work had outgrown one cell, with no word of the person's behind the start.${undated}`,
		"",
		...(lines.length > 0 ? [...lines, ""] : []),
		...formatRecorded(starts, recorded),
		"Known wrong: it counts short. A maker told again before the hypha was made, one that ended or moved by then, and a started session that made no hypha of its own leave no telling; a hypha made from a seed, or by a session on a build from before 16 December 2026, says neither time; a lead's word is told from no record, so a start a lead asked for counts; and the record of tellings is this machine's alone, so a start a session on another machine made is counted only by the hypha it left.",
		"",
	].join("\n");
}

/** The last whole UTC day before `now`, as YYYY-MM-DD. */
export function lastWholeDay(now: number): string {
	return new Date(now - DAY_MS).toISOString().slice(0, 10);
}

/**
 * What this machine's hyphae and its record of tellings say of `day`,
 * as the section a measure ends on. The record is the folder the
 * standing strip keeps a file a day in, beside the record of readings
 * (extensions/standing-widget/outgrown.ts).
 */
export function splitsSection(day: string): string {
	return formatSplits(
		day,
		splitsOn(splitHyphae(questsDir()), day),
		recordedSplits(stateDir("outgrown"), day),
	);
}

const USAGE = "Usage: node scripts/splits-on-sign.ts [--day YYYY-MM-DD]";

/**
 * What in `args` is not the one option the script takes with a day
 * for it, so a mistyped run is refused rather than run for another day.
 */
export function strayArguments(args: readonly string[]): string[] {
	if (args.length === 0) return [];
	const [option, day, ...rest] = args;
	if (option === "--day" && day !== undefined && DAY.test(day)) return rest;
	return [...args];
}

if (import.meta.main) {
	const args = process.argv.slice(2);
	const stray = strayArguments(args);
	if (stray.length > 0) {
		console.error(`Not an option this takes: ${stray.join(" ")}\n${USAGE}`);
		process.exit(2);
	}
	process.stdout.write(splitsSection(args[1] ?? lastWholeDay(Date.now())));
}
