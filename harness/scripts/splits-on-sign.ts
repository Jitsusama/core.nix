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
 * loaded says the same start again.
 *
 * What is read is words a session wrote in a README, so each is taken
 * only in the shape the harness writes it, an address and two times,
 * and printed as that and nothing more. A machine is named by the
 * record of its sessions the hypha keeps for it
 * (lib/internal/quest/sessions/seat-sessions.ts).
 *
 * It is the last section of the daily measure, for the last whole UTC
 * day, so each machine reads it daily and no cell keeps the count. Run
 * by hand it prints the same:
 *
 *   node scripts/splits-on-sign.ts [--day YYYY-MM-DD]
 */

import { readdirSync } from "node:fs";
import { join } from "node:path";
import { questsDir } from "../lib/internal/paths.ts";
import { discoverQuests } from "../lib/internal/quest/discovery/discovery.ts";
import {
	SPLIT_FROM,
	splitFromOf,
} from "../lib/internal/quest/fields/split-from.ts";

/** A hypha that says a cell started the session that made it. */
export interface SplitHypha {
	/** The hypha's id. */
	readonly hypha: string;
	/** The cell its node counted the start toward. */
	readonly from: string;
	/** When the node counted the start: a UTC ISO time. */
	readonly at: string;
	/** When that cell was last told the signs before the start, where it says. */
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

/**
 * Every hypha under `questsRoot` that says the cell it split from and
 * when the start was counted, in order of id. One that says either out
 * of shape is left out; a telling out of shape is no telling.
 */
export function splitHyphae(questsRoot: string): SplitHypha[] {
	const { quests } = discoverQuests(questsRoot).index;
	return [...quests.entries()]
		.flatMap(([hypha, entry]): SplitHypha[] => {
			const extra = entry.doc.frontMatter._extra;
			const from = splitFromOf(extra?.[SPLIT_FROM]);
			const at = writtenTime(extra?.["split-at"]);
			if (from === undefined || at === undefined) return [];
			const told = writtenTime(extra?.["split-told"]);
			return [
				{
					hypha,
					from,
					at,
					...(told === undefined ? {} : { told }),
					machines: machinesOf(entry.dir),
				},
			];
		})
		.sort((a, b) => a.hypha.localeCompare(b.hypha));
}

/**
 * The starts among `hyphae` counted in the UTC `day`, each once, in
 * the order they were counted. A start several hyphae say is the first
 * of them by id, with the telling any of them says.
 */
export function splitsOn(
	hyphae: readonly SplitHypha[],
	day: string,
): SplitHypha[] {
	const starts = new Map<string, SplitHypha>();
	const ordered = [...hyphae].sort((a, b) => a.hypha.localeCompare(b.hypha));
	for (const one of ordered) {
		if (!one.at.startsWith(day)) continue;
		const key = `${one.from} ${one.at}`;
		const first = starts.get(key);
		if (first === undefined) starts.set(key, one);
		else if (first.told === undefined && one.told !== undefined) {
			starts.set(key, { ...first, told: one.told });
		}
	}
	return [...starts.values()].sort(
		(a, b) => Date.parse(a.at) - Date.parse(b.at),
	);
}

/** The section saying `day`'s `starts`: both counts, then each raw line. */
export function formatSplits(
	day: string,
	starts: readonly SplitHypha[],
): string {
	const onSign = starts.filter((one) => one.told !== undefined);
	const them = onSign.length === 1 ? "its maker was" : "their makers were";
	const lines = onSign.map(
		(one) =>
			`hypha ${one.hypha} split-from ${one.from} split-told ${one.told} split-at ${one.at} on ${one.machines.join(", ") || "no machine it names"}`,
	);
	return [
		"## Cells Started by Cells",
		"",
		`On ${day} UTC, by the hyphae this machine keeps: ${starts.length} cells were started by a cell, ${onSign.length} of them after ${them} told ${onSign.length === 1 ? "its" : "their"} work had outgrown one cell, with no word of the person's behind the start.`,
		"",
		...(lines.length > 0 ? [...lines, ""] : []),
		"Known wrong: it counts short. A maker told again before the hypha was made, one that ended or moved by then, and a started session that made no hypha of its own leave no telling; a hypha made from a seed says neither time; and a lead's word is told from no record, so a start a lead asked for counts.",
		"",
	].join("\n");
}

/** The last whole UTC day before `now`, as YYYY-MM-DD. */
export function lastWholeDay(now: number): string {
	return new Date(now - DAY_MS).toISOString().slice(0, 10);
}

/** What this machine's hyphae say of `day`, as the section a measure ends on. */
export function splitsSection(day: string): string {
	return formatSplits(day, splitsOn(splitHyphae(questsDir()), day));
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
