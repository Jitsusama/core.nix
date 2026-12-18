/**
 * The load of every cell on this machine, hour by hour, for a UTC day:
 * what the mesh handed into its context and how much of that it had not
 * asked for, the runs other cells started in it and the share of its
 * model calls made for them, with the day's worst ten hours and the
 * four counts the web is judged by. It reads
 * the session logs in pi's sessions folder (lib/mesh/load-log.ts says
 * what a log's line gives) and the mesh's messages for the day, writes
 * nothing and asks no session anything. Node runs it as it stands,
 * stripping the types:
 *
 *   node --disable-warning=MODULE_TYPELESS_PACKAGE_JSON \
 *     scripts/cell-load.ts [YYYY-MM-DD] [--days N] [--top N] [--json] [--realm]
 *
 * With no day it reads yesterday's, the last whole UTC day; `--days N`
 * reads the N days ending with it, a report each and then the hours of
 * all of them as percentiles, which is what the bars are set from.
 * `--json` prints one line an hour of a cell and one for each day's
 * counts, for another program.
 *
 * The four counts: the most messages a cell was handed in full in one
 * hour; the hours, and the cells, over a bar (lib/mesh/load.ts); the
 * messages handed over that bear on nothing the cell holds, which only
 * a harness that says so counts; and the share of the day's messages
 * that were to or from its five busiest addresses, as the web's daily
 * measure has counted it since November.
 *
 * It answers for the logs on this machine alone: a cell whose session
 * runs elsewhere is counted there, and the share of talk is of the
 * messages this machine's mesh holds. It exits 0 with a report, 1 where
 * the sessions folder can't be listed and 64 asked wrongly.
 *
 * `--realm` reads no log: it reads what each cell's presence says of
 * its own day (lib/mesh/load.ts), from every presence this machine's
 * mesh holds, those of cells on other machines among them. A presence
 * keeps today and the day before, a cell that ended takes its presence
 * with it in time, and a cell on a harness from before presences said
 * a load says none, which is counted and said. So it is read for
 * yesterday while yesterday's cells still stand, and the logs are the
 * record.
 *
 * A daily measure holds the last whole day both ways as a section
 * ({@link loadSection}), so the counts are read each day with no cell
 * asking.
 */

import { createReadStream, readdirSync, readFileSync, statSync } from "node:fs";
import { hostname } from "node:os";
import { basename, join } from "node:path";
import { createInterface } from "node:readline";
import { sessionsDir } from "../extensions/spend-workflow/indexer.ts";
import { stateDir } from "../lib/internal/paths.ts";
import { isRecord } from "../lib/internal/record.ts";
import {
	answeringShare,
	type Bar,
	byHour,
	dayOf,
	type HourLoad,
	isSaidLoad,
	type LoadMark,
	MOST_RUNS_FOR_OTHERS_AN_HOUR,
	MOST_UNASKED_AN_HOUR,
	overBar,
	type DayLoad as SaidDay,
	unasked,
} from "../lib/mesh/load.ts";
import { createLoadLogReader } from "../lib/mesh/load-log.ts";

/** One hour of one cell, as the report says it. */
export interface CellHour extends HourLoad {
	readonly cell: string;
	readonly over: readonly Bar[];
}

/** The share of a day's talk its busiest addresses carry. */
export interface TalkShare {
	readonly messages: number;
	readonly busiest: readonly string[];
	/** From 0 to 1. */
	readonly share: number;
}

/** A day's counts. */
export interface DayLoad {
	readonly day: string;
	readonly hours: readonly CellHour[];
	readonly cells: number;
	readonly mostHeard: CellHour | undefined;
	readonly hoursOver: number;
	readonly cellsOver: number;
	readonly heard: number;
	readonly beside: number;
	readonly shed: number;
	readonly talk: TalkShare | undefined;
}

/** How many addresses the share of talk is read over. */
const BUSIEST = 5;

/** How many of the worst hours a report names unless told otherwise. */
const WORST = 10;

const DAY_MS = 24 * 60 * 60 * 1000;
const ASKED_WRONGLY = 64;
const PERCENT = 100;
const DAY = /^\d{4}-\d{2}-\d{2}$/u;

/** A log's name: when its session started, then the session's id. */
const LOG_NAME =
	/^(\d{4}-\d{2}-\d{2})T(\d{2})-(\d{2})-(\d{2})-(\d{3})Z_(.+)\.jsonl$/u;

/** Each cell's hours of `day` from marks, worst first. */
export function cellHours(
	marks: ReadonlyMap<string, readonly LoadMark[]>,
	day: string,
): CellHour[] {
	return [...marks]
		.flatMap(([cell, its]) =>
			byHour(its)
				.filter((hour) => hour.hour.startsWith(day))
				.map((hour) => ({ cell, ...hour, over: overBar(hour) })),
		)
		.sort(worstFirst);
}

/** Orders hours by how many bars each is over, then by what it had not asked for. */
function worstFirst(a: CellHour, b: CellHour): number {
	return (
		b.over.length - a.over.length ||
		unasked(b) - unasked(a) ||
		b.byOthers - a.byOthers ||
		a.cell.localeCompare(b.cell) ||
		a.hour.localeCompare(b.hour)
	);
}

/** A day's counts from its hours and its talk. */
export function dayLoad(
	day: string,
	hours: readonly CellHour[],
	talk: TalkShare | undefined,
): DayLoad {
	const over = hours.filter((hour) => hour.over.length > 0);
	const sum = (key: "heard" | "beside" | "shed") =>
		hours.reduce((total, hour) => total + hour[key], 0);
	return {
		day,
		hours,
		cells: new Set(hours.map((hour) => hour.cell)).size,
		mostHeard: [...hours].sort((a, b) => b.heard - a.heard)[0],
		hoursOver: over.length,
		cellsOver: new Set(over.map((hour) => hour.cell)).size,
		heard: sum("heard"),
		beside: sum("beside"),
		shed: sum("shed"),
		talk,
	};
}

/**
 * The share of messages that were to or from the busiest addresses,
 * groups left out: each message touches its sender and every address it
 * was put to, and the busiest are those touched most.
 */
export function talkShare(
	messages: readonly {
		readonly from: string;
		readonly to: readonly string[];
	}[],
): TalkShare | undefined {
	if (messages.length === 0) return undefined;
	const ends = messages.map(
		(message) =>
			new Set([
				message.from,
				...message.to
					.filter((one) => one.startsWith("@"))
					.map((one) => one.slice(1)),
			]),
	);
	const touched = new Map<string, number>();
	for (const one of ends) {
		for (const end of one) touched.set(end, (touched.get(end) ?? 0) + 1);
	}
	const busiest = [...touched]
		.sort(([a, n], [b, m]) => m - n || a.localeCompare(b))
		.slice(0, BUSIEST)
		.map(([address]) => address);
	const through = ends.filter((one) =>
		busiest.some((address) => one.has(address)),
	).length;
	return {
		messages: messages.length,
		busiest,
		share: through / messages.length,
	};
}

/** A whole percentage of a share. */
function percent(share: number): string {
	return `${(share * PERCENT).toFixed(1)}%`;
}

/** One hour as a line of the report's table. */
function row(hour: CellHour): string {
	const share = answeringShare(hour);
	return [
		hour.cell.padEnd("WCJQSG00".length),
		`${hour.hour.slice("2026-12-16T".length)}h`,
		`heard ${hour.heard} (${unasked(hour)} unasked)`,
		`beside ${hour.beside}`,
		`glanced ${hour.glanced}`,
		`shed ${hour.shed}`,
		`asked ${hour.asked}`,
		`runs ${hour.byOthers}/${hour.runs} for others`,
		`calls ${hour.forOthers}/${hour.calls}${share === undefined ? "" : ` (${percent(share)})`}`,
		hour.over.length > 0 ? `OVER ${hour.over.join("+")}` : "within",
	].join("  ");
}

/** A day's report, as lines to read. */
export function formatDay(load: DayLoad, where: string, top = WORST): string {
	const most = load.mostHeard;
	const lines = [
		`${load.day} (UTC), the logs on ${where}: ${load.cells} cells, ${load.hours.length} cell-hours.`,
		most
			? `Most heard by one cell in an hour: ${most.heard}, ${unasked(most)} of them unasked (${most.cell}, ${most.hour.slice("2026-12-16T".length)}h).`
			: "No cell here heard anything.",
		`Over a bar: ${load.hoursOver} cell-hours, ${load.cellsOver} cells (aim 0).`,
		`Handed over that bear on nothing the cell holds: ${load.beside} of ${load.heard} heard; cut to a line for want of room: ${load.shed}.`,
		load.talk
			? `Busiest five's share of talk: ${percent(load.talk.share)} of ${load.talk.messages} messages (${load.talk.busiest.join(", ")}; aim under 15%).`
			: "No message of that day is in this machine's mesh.",
	];
	if (load.hours.length > 0) {
		lines.push(`Worst ${Math.min(top, load.hours.length)} cell-hours:`);
		lines.push(...load.hours.slice(0, top).map((hour) => `  ${row(hour)}`));
	}
	return `${lines.join("\n")}\n`;
}

/** One cell's day as its presence says it. */
export interface SaidCell {
	readonly cell: string;
	readonly machine: string | undefined;
	readonly load: SaidDay;
}

/**
 * What each presence says of its cell's `day`, heaviest hour first,
 * and how many presences say nothing of it.
 */
export function saidCells(
	presences: readonly unknown[],
	day: string,
): { cells: SaidCell[]; silent: number } {
	const cells = presences.flatMap((one): SaidCell[] => {
		if (!isRecord(one) || !isSaidLoad(one.load)) return [];
		const load = dayOf(one.load, day);
		const cell = Array.isArray(one.addresses) ? one.addresses[0] : undefined;
		return load === undefined || typeof cell !== "string"
			? []
			: [
					{
						cell,
						machine: typeof one.machine === "string" ? one.machine : undefined,
						load,
					},
				];
	});
	cells.sort(
		(a, b) =>
			b.load.overHours - a.load.overHours ||
			(b.load.peak?.unasked ?? 0) - (a.load.peak?.unasked ?? 0) ||
			a.cell.localeCompare(b.cell),
	);
	return { cells, silent: presences.length - cells.length };
}

/** A day's report from what presences say, as lines to read. */
export function formatRealm(
	day: string,
	said: { readonly cells: readonly SaidCell[]; readonly silent: number },
	talk: TalkShare | undefined,
	where: string,
	top = WORST,
): string {
	const { cells } = said;
	const sum = (key: "heard" | "beside" | "shed" | "overHours") =>
		cells.reduce((total, one) => total + one.load[key], 0);
	const heaviest = [...cells].sort(
		(a, b) => (b.load.peak?.heard ?? 0) - (a.load.peak?.heard ?? 0),
	)[0];
	const peak = heaviest?.load.peak;
	const clock = (hour: string) => `${hour.slice("2026-12-16T".length)}h`;
	const lines = [
		`${day} (UTC), what each cell's presence says, as ${where} holds them: ${cells.length} cells said their day, ${said.silent} presences said none.`,
		heaviest && peak
			? `Most heard by one cell in its heaviest hour: ${peak.heard}, ${peak.unasked} of them unasked (${heaviest.cell}, ${clock(peak.hour)}).`
			: "No cell said it heard anything.",
		`Over a bar: ${sum("overHours")} cell-hours, ${cells.filter((one) => one.load.overHours > 0).length} cells (aim 0).`,
		`Handed over that bear on nothing the cell holds: ${sum("beside")} of ${sum("heard")} heard; cut to a line for want of room: ${sum("shed")}.`,
		talk
			? `Busiest five's share of talk: ${percent(talk.share)} of ${talk.messages} messages (${talk.busiest.join(", ")}; aim under 15%).`
			: "No message of that day is in this machine's mesh.",
	];
	if (cells.length > 0) {
		lines.push(`Worst ${Math.min(top, cells.length)} cells:`);
		lines.push(
			...cells
				.slice(0, top)
				.map(({ cell, machine, load }) =>
					[
						`  ${cell.padEnd("WCJQSG00".length)}`,
						`over ${load.overHours}h`,
						load.peak
							? `heaviest ${clock(load.peak.hour)} heard ${load.peak.heard} (${load.peak.unasked} unasked) runs for others ${load.peak.byOthers}`
							: "heard nothing",
						`day heard ${load.heard} (${load.unasked} unasked)`,
						`beside ${load.beside}`,
						`shed ${load.shed}`,
						`runs for others ${load.byOthers}`,
						machine ?? "",
					]
						.join("  ")
						.trimEnd(),
				),
		);
	}
	return `${lines.join("\n")}\n`;
}

/** Every presence the mesh's folder holds, as it was written. */
export function presencesIn(folder: string): unknown[] {
	let names: string[];
	try {
		names = readdirSync(folder);
	} catch {
		// No presence folder: this machine's mesh holds no cell.
		return [];
	}
	return names.flatMap((name): unknown[] => {
		if (!name.endsWith(".json")) return [];
		try {
			return [JSON.parse(readFileSync(join(folder, name), "utf8"))];
		} catch {
			// Half written: it says nothing until it is whole.
			return [];
		}
	});
}

/** The value a share of sorted counts lies under. */
function percentile(sorted: readonly number[], share: number): number {
	return (
		sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * share))] ?? 0
	);
}

/** What the hours of several days say of each count, as percentiles. */
export function formatSpread(hours: readonly CellHour[]): string {
	const SHARES = [0.5, 0.75, 0.9, 0.95, 0.99];
	const spread = (label: string, counts: number[]) => {
		const sorted = [...counts].sort((a, b) => a - b);
		const cut = SHARES.map(
			(share) => `p${Math.round(share * PERCENT)} ${percentile(sorted, share)}`,
		);
		return `  ${label}: ${cut.join(", ")}, most ${sorted.at(-1) ?? 0}`;
	};
	const shares = hours
		.map((hour) => answeringShare(hour))
		.filter((share): share is number => share !== undefined)
		.map((share) => Math.round(share * PERCENT));
	return `${[
		`${hours.length} cell-hours in all:`,
		spread(
			"heard in full",
			hours.map((hour) => hour.heard),
		),
		spread(
			"of those, unasked",
			hours.map((hour) => unasked(hour)),
		),
		spread(
			"runs others started",
			hours.map((hour) => hour.byOthers),
		),
		spread(
			"runs",
			hours.map((hour) => hour.runs),
		),
		spread(
			"model calls",
			hours.map((hour) => hour.calls),
		),
		spread("% of calls for others", shares),
	].join("\n")}\n`;
}

/**
 * The logs under `root`, and one folder down, of sessions started
 * before `until` and written in since `since`.
 */
export function logsBetween(
	root: string,
	since: number,
	until: number,
): string[] {
	const paths: string[] = [];
	const take = (folder: string, deeper: boolean) => {
		for (const entry of readdirSync(folder, { withFileTypes: true })) {
			const path = join(folder, entry.name);
			if (entry.isDirectory()) {
				if (deeper) take(path, false);
				continue;
			}
			const named = LOG_NAME.exec(entry.name);
			if (!named) continue;
			const started = Date.parse(
				`${named[1]}T${named[2]}:${named[3]}:${named[4]}.${named[5]}Z`,
			);
			try {
				if (started < until && statSync(path).mtimeMs >= since)
					paths.push(path);
			} catch {
				// A log removed between the listing and the look is gone.
			}
		}
	};
	take(root, true);
	return paths;
}

/** Every mark of the logs at `paths` from `since` to `until`, by cell. */
export async function marksOf(
	paths: readonly string[],
	since: number,
	until: number,
): Promise<Map<string, LoadMark[]>> {
	const marks = new Map<string, LoadMark[]>();
	for (const path of paths) {
		const session = LOG_NAME.exec(basename(path))?.[6] ?? basename(path);
		const reader = createLoadLogReader(session);
		const lines = createInterface({
			input: createReadStream(path, "utf8"),
			crlfDelay: Number.POSITIVE_INFINITY,
		});
		for await (const line of lines) {
			const said = reader.line(line);
			for (const mark of said.marks) {
				if (mark.at < since || mark.at >= until) continue;
				const its = marks.get(said.cell) ?? [];
				its.push(mark);
				marks.set(said.cell, its);
			}
		}
	}
	return marks;
}

/** A message as the mesh keeps one, with what it says. */
export interface Said {
	/** When it was sent, as an ISO time. */
	readonly at: string;
	readonly from: string;
	readonly to: readonly string[];
	/** Its intent, empty where the file says none. */
	readonly intent: string;
	/** Its words, empty where the file holds none. */
	readonly text: string;
}

/** The message a file of the mesh's holds where it is one of `day`. */
function saidIn(path: string, day: string): Said | undefined {
	try {
		const one: unknown = JSON.parse(readFileSync(path, "utf8"));
		if (
			isRecord(one) &&
			typeof one.from === "string" &&
			typeof one.at === "string" &&
			one.at.startsWith(day) &&
			Array.isArray(one.to)
		) {
			return {
				at: one.at,
				from: one.from,
				to: one.to.filter((to): to is string => typeof to === "string"),
				intent: typeof one.intent === "string" ? one.intent : "",
				text: typeof one.text === "string" ? one.text : "",
			};
		}
	} catch {
		// Half written or no message: it says nothing of talk.
	}
	return undefined;
}

/**
 * The messages of a UTC day the mesh's folder holds, each once and one
 * at a time, with their words: a busy day holds tens of thousands, so
 * a count that reads the words takes each as it comes and keeps none.
 */
export function* saidOn(folder: string, day: string): Generator<Said> {
	const seen = new Set<string>();
	// A message stays at the top its first hours, then moves to its day's folder.
	for (const dir of [join(folder, day), folder]) {
		let names: string[];
		try {
			names = readdirSync(dir);
		} catch {
			// No folder for the day: nothing of it is filed there.
			continue;
		}
		for (const name of names) {
			if (!name.endsWith(".json") || seen.has(name)) continue;
			const one = saidIn(join(dir, name), day);
			if (one === undefined) continue;
			seen.add(name);
			yield one;
		}
	}
}

/** The messages of a UTC day the mesh's folder holds, each once. */
export function messagesOf(
	folder: string,
	day: string,
): { from: string; to: string[] }[] {
	return Array.from(saidOn(folder, day), ({ from, to }) => ({
		from,
		to: [...to],
	}));
}

/** How many of a day's worst a measure's section lists. */
const SECTION_WORST = 3;

/**
 * The last whole UTC day before `now` as the section a daily measure
 * ends on: the four counts by this machine's logs, then by what the
 * presences it holds say, so a day is read with no cell asking. A
 * sessions folder that can't be listed is said in the logs' place, and
 * the presences are read all the same.
 */
export async function loadSection(
	now: number,
	at: { readonly sessions: string; readonly mesh: string } = {
		sessions: sessionsDir(),
		mesh: stateDir("mesh-workflow"),
	},
): Promise<string> {
	const until = Math.floor(now / DAY_MS) * DAY_MS;
	const since = until - DAY_MS;
	const day = new Date(since).toISOString().slice(0, "2026-12-16".length);
	const talk = talkShare(messagesOf(join(at.mesh, "messages"), day));
	let logs: string;
	try {
		const marks = await marksOf(
			logsBetween(at.sessions, since, until),
			since,
			until,
		);
		logs = formatDay(
			dayLoad(day, cellHours(marks, day), talk),
			hostname(),
			SECTION_WORST,
		);
	} catch (error) {
		logs = `This machine's session logs could not be read: ${error instanceof Error ? error.message : String(error)}`;
	}
	const said = formatRealm(
		day,
		saidCells(presencesIn(join(at.mesh, "presence")), day),
		talk,
		hostname(),
		SECTION_WORST,
	);
	return [
		`## Cell Load, ${day}`,
		"",
		`What the mesh took of each cell's hours (\`scripts/cell-load.ts\`): a cell is over a bar past ${MOST_UNASKED_AN_HOUR} unasked messages, or ${MOST_RUNS_FOR_OTHERS_AN_HOUR} runs others started, in a clock hour.`,
		"",
		"```text",
		logs.trimEnd(),
		"",
		said.trimEnd(),
		"```",
		"",
		"Known wrong: a presence counts only from when its session took a harness that says a load, and a cell that ended is in the logs alone, on the machine it ran on.",
		"",
	].join("\n");
}

/** What was asked, or why it can't be answered. */
function asked(
	args: readonly string[],
): { days: string[]; top: number; json: boolean; realm: boolean } | string {
	let day = new Date(Date.now() - DAY_MS)
		.toISOString()
		.slice(0, "2026-12-16".length);
	let days = 1;
	let top = WORST;
	let json = false;
	let realm = false;
	for (let at = 0; at < args.length; at += 1) {
		const arg = args[at] ?? "";
		if (arg === "--json") json = true;
		else if (arg === "--realm") realm = true;
		else if (arg === "--days" || arg === "--top") {
			const count = Number(args[at + 1]);
			if (!Number.isInteger(count) || count < 1) return `${arg} takes a count`;
			if (arg === "--days") days = count;
			else top = count;
			at += 1;
		} else if (DAY.test(arg)) day = arg;
		else return `not a day or an option: ${arg}`;
	}
	const last = Date.parse(`${day}T00:00:00Z`);
	if (!Number.isFinite(last)) return `not a day: ${day}`;
	return {
		days: Array.from({ length: days }, (_, back) =>
			new Date(last - (days - 1 - back) * DAY_MS)
				.toISOString()
				.slice(0, "2026-12-16".length),
		),
		top,
		json,
		realm,
	};
}

/** Says each asked day from what the presences this machine holds say. */
function sayRealm(ask: {
	readonly days: readonly string[];
	readonly top: number;
	readonly json: boolean;
}): void {
	const mesh = stateDir("mesh-workflow");
	const presences = presencesIn(join(mesh, "presence"));
	for (const day of ask.days) {
		const said = saidCells(presences, day);
		const talk = talkShare(messagesOf(join(mesh, "messages"), day));
		if (ask.json) {
			for (const cell of said.cells) {
				process.stdout.write(`${JSON.stringify({ kind: "cell", ...cell })}\n`);
			}
		} else {
			process.stdout.write(
				`${formatRealm(day, said, talk, hostname(), ask.top)}\n`,
			);
		}
	}
}

if (import.meta.main) {
	const ask = asked(process.argv.slice(2));
	if (typeof ask === "string") {
		process.stderr.write(
			`cell-load: ${ask}\nusage: cell-load.ts [YYYY-MM-DD] [--days N] [--top N] [--json] [--realm]\n`,
		);
		process.exit(ASKED_WRONGLY);
	}
	if (ask.realm) {
		sayRealm(ask);
		process.exit(0);
	}
	const since = Date.parse(`${ask.days[0]}T00:00:00Z`);
	const until = Date.parse(`${ask.days.at(-1)}T00:00:00Z`) + DAY_MS;
	let paths: string[];
	try {
		paths = logsBetween(sessionsDir(), since, until);
	} catch (error) {
		process.stderr.write(
			`cell-load: the sessions folder ${sessionsDir()} can't be listed: ${error instanceof Error ? error.message : String(error)}\n`,
		);
		process.exit(1);
	}
	const marks = await marksOf(paths, since, until);
	const messages = join(stateDir("mesh-workflow"), "messages");
	const all: CellHour[] = [];
	for (const day of ask.days) {
		const hours = cellHours(marks, day);
		const load = dayLoad(day, hours, talkShare(messagesOf(messages, day)));
		all.push(...hours);
		if (ask.json) {
			for (const hour of hours) {
				process.stdout.write(`${JSON.stringify({ kind: "hour", ...hour })}\n`);
			}
			const { hours: _hours, ...counts } = load;
			process.stdout.write(`${JSON.stringify({ kind: "day", ...counts })}\n`);
		} else {
			process.stdout.write(`${formatDay(load, hostname(), ask.top)}\n`);
		}
	}
	if (ask.days.length > 1 && !ask.json) process.stdout.write(formatSpread(all));
}
