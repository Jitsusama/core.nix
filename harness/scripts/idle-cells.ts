/**
 * What this machine's idle cells cost on one UTC day: how long each
 * session rested, what memory it held while it did, and what each wake
 * cost and came to. Joel's words for where this should stand (12
 * November 2026): a session with nothing to do "goes into suspend mode
 * and it takes nothing, but it's still connected. As soon as it gets a
 * message that's meant for it, it all resumes."
 *
 * It reads the session logs written on the day (`idle-cells-log.ts`),
 * the presences of the sessions that live here, and what memory each
 * holds as it runs, and changes nothing. Node runs it as it stands,
 * stripping the types:
 *
 *   node scripts/idle-cells.ts [--day YYYY-MM-DD] [--json] [--out <file>]
 *
 * Without a day it counts the UTC day before today. It prints a
 * report to read, or with `--json` every cell and wake as data.
 */

import {
	createReadStream,
	type Dirent,
	readdirSync,
	readFileSync,
	statSync,
	writeFileSync,
} from "node:fs";
import { hostname } from "node:os";
import { basename, dirname, join } from "node:path";
import { createInterface } from "node:readline";
import { sessionsDir } from "../extensions/spend-workflow/indexer.ts";
import { stateDir } from "../lib/internal/paths.ts";
import { isRecord } from "../lib/internal/record.ts";
import {
	CACHE_WINDOW_MS,
	LogCount,
	type LogDay,
	type Wake,
	type WakeBy,
} from "./idle-cells-log.ts";

const DAY_MS = 86_400_000;
const HOUR_MS = 3_600_000;
const GIB = 2 ** 30;

/** How a session that lives on this machine stands as it is counted. */
export type Standing = "listening" | "busy" | "paused" | "parked";

/** A session that lives on this machine, as its presence says it. */
export interface LiveCell {
	readonly session: string;
	readonly address?: string;
	readonly quest?: string;
	readonly state: Standing;
	/** When it came to stand so. */
	readonly since?: number;
	/** The memory it holds now, in bytes, where that could be read. */
	readonly memory?: number;
}

/** One cell's day. */
export interface CellDay {
	readonly session: string;
	readonly address?: string;
	readonly quest?: string;
	/** How it stands now; `gone` where no presence here says it lives. */
	readonly state: Standing | "gone";
	readonly idleMs: number;
	/** How much of its idle time it held no process for. */
	readonly parkedMs: number;
	/** Bytes held now; null where it holds none or none could be read. */
	readonly memory: number | null;
	/** Idle hours with a process, times the memory it holds now. */
	readonly gbHours: number;
	readonly wakes: readonly Wake[];
	readonly lapses: number;
	readonly lapseCost: number;
	readonly calls: number;
	readonly cost: number;
}

/** A count of wakes and what they cost. */
export interface Tally {
	readonly wakes: number;
	readonly cost: number;
}

/** The day summed over every cell. */
export interface Sums {
	readonly cells: number;
	readonly idleHours: number;
	readonly parkedHours: number;
	readonly gbHours: number;
	/** Cells whose memory couldn't be read and was taken as the median. */
	readonly memoryGuessed: number;
	/** Cells idle as it is counted, and how many of them hold no process. */
	readonly idleNow: number;
	readonly parkedNow: number;
	readonly calls: number;
	readonly cost: number;
	readonly wakes: number;
	/** First calls that read warm and cold, with what they cost. */
	readonly warm: Tally;
	readonly cold: Tally;
	readonly warmMedian: number;
	readonly coldMedian: number;
	/** What cold first calls paid to write the cache again. */
	readonly coldWrite: number;
	/**
	 * Cold first calls by how long the cell had rested: under the
	 * five-minute cache's life, under the hour cache's, and past both.
	 */
	readonly coldAfter: {
		readonly minutes: Tally;
		readonly anHour: Tally;
		readonly longer: Tally;
	};
	/** Whole runs by what they came to, and those begun by context alone. */
	readonly nothing: Tally;
	readonly waited: Tally;
	readonly notMeant: Tally;
	readonly by: Readonly<Partial<Record<WakeBy, Tally>>>;
	/** Calls inside a run that came after the cache was gone. */
	readonly lapses: Tally;
}

/** The whole count. */
export interface IdleCells {
	readonly day: string;
	readonly machine: string;
	readonly at: string;
	readonly cells: readonly CellDay[];
	readonly sums: Sums;
	readonly knownWrong: readonly string[];
}

/** How a cell stands while it rests with its process held. */
const RESTS_HOLDING: ReadonlySet<Standing> = new Set(["listening", "paused"]);

/** What the count can't say, said with every count. */
const KNOWN_WRONG = [
	"Memory is what each cell at rest holds as it is counted, not what it held through the day; a busy cell's is taken as the median of those.",
	"A wake is taken as begun by a message that reached the log as its call began.",
	"A run that called no tool is read as coming to nothing, though its words may have been the work.",
	"A cell that left this machine or ended keeps its wakes and loses its last rest.",
	"A cell parked before a version that says so as it wakes reads as holding its process.",
];

/** Sum the day from what each log said and the cells that live here. */
export function idleCells(opts: {
	day: string;
	now: number;
	machine: string;
	logs: ReadonlyMap<string, LogDay>;
	live: readonly LiveCell[];
}): IdleCells {
	const from = Date.parse(`${opts.day}T00:00:00.000Z`);
	const end = Math.min(opts.now, from + DAY_MS);
	// A busy cell's memory is its builds' too, so only a cell at rest says
	// what one holds at rest; the others take the median of those.
	const known = opts.live
		.filter((cell) => RESTS_HOLDING.has(cell.state))
		.map((cell) => cell.memory)
		.filter((bytes) => bytes !== undefined);
	const guess = median(known);
	const live = new Map(opts.live.map((cell) => [cell.session, cell]));
	const sessions = new Set([...live.keys(), ...opts.logs.keys()]);
	let memoryGuessed = 0;
	const cells: CellDay[] = [];
	for (const session of sessions) {
		const cell = live.get(session);
		const log = opts.logs.get(session);
		// A cell with no line in the day's logs rested through all of it.
		const idleMs = log?.idleMs ?? Math.max(0, end - from);
		const parkedMs = Math.min(
			idleMs,
			(log?.parkedMs ?? 0) + parkedSince(cell, from, end),
		);
		const held =
			cell === undefined || cell.state === "parked" ? undefined : cell;
		const read =
			held !== undefined && RESTS_HOLDING.has(held.state)
				? held.memory
				: undefined;
		if (held !== undefined && read === undefined) memoryGuessed += 1;
		const memory = held === undefined ? null : (read ?? guess ?? null);
		cells.push({
			session,
			...(cell?.address === undefined ? {} : { address: cell.address }),
			...(cell?.quest === undefined ? {} : { quest: cell.quest }),
			state: cell?.state ?? "gone",
			idleMs,
			parkedMs,
			memory,
			gbHours: (((idleMs - parkedMs) / HOUR_MS) * (memory ?? 0)) / GIB,
			wakes: log?.wakes ?? [],
			lapses: log?.lapses ?? 0,
			lapseCost: log?.lapseCost ?? 0,
			calls: log?.calls ?? 0,
			cost: log?.cost ?? 0,
		});
	}
	cells.sort(
		(a, b) => b.gbHours - a.gbHours || a.session.localeCompare(b.session),
	);
	return {
		day: opts.day,
		machine: opts.machine,
		at: new Date(opts.now).toISOString(),
		cells,
		sums: sumsOf(cells, memoryGuessed),
		knownWrong: KNOWN_WRONG,
	};
}

/** How long a cell parked now has been so within the count. */
function parkedSince(
	cell: LiveCell | undefined,
	from: number,
	end: number,
): number {
	if (cell?.state !== "parked") return 0;
	return Math.max(0, end - Math.max(cell.since ?? from, from));
}

function sumsOf(cells: readonly CellDay[], memoryGuessed: number): Sums {
	const wakes = cells.flatMap((cell) => cell.wakes);
	const sum = (values: readonly number[]) => values.reduce((a, b) => a + b, 0);
	const tally = (
		some: readonly Wake[],
		cost: (wake: Wake) => number,
	): Tally => ({
		wakes: some.length,
		cost: sum(some.map(cost)),
	});
	const first = (wake: Wake) => wake.firstCost;
	const run = (wake: Wake) => wake.runCost;
	const warm = wakes.filter((wake) => wake.warm);
	const cold = wakes.filter((wake) => !wake.warm);
	const by: Partial<Record<WakeBy, Tally>> = {};
	for (const source of new Set(wakes.map((wake) => wake.by))) {
		by[source] = tally(
			wakes.filter((wake) => wake.by === source),
			run,
		);
	}
	const idle = cells.filter(
		(cell) => cell.state !== "busy" && cell.state !== "gone",
	);
	return {
		cells: cells.length,
		idleHours: sum(cells.map((cell) => cell.idleMs)) / HOUR_MS,
		parkedHours: sum(cells.map((cell) => cell.parkedMs)) / HOUR_MS,
		gbHours: sum(cells.map((cell) => cell.gbHours)),
		memoryGuessed,
		idleNow: idle.length,
		parkedNow: idle.filter((cell) => cell.state === "parked").length,
		calls: sum(cells.map((cell) => cell.calls)),
		cost: sum(cells.map((cell) => cell.cost)),
		wakes: wakes.length,
		warm: tally(warm, first),
		cold: tally(cold, first),
		warmMedian: median(warm.map(first)) ?? 0,
		coldMedian: median(cold.map(first)) ?? 0,
		coldWrite: sum(cold.map((wake) => wake.firstWrite)),
		coldAfter: {
			minutes: tally(
				cold.filter((wake) => (wake.restedMs ?? HOUR_MS) < CACHE_WINDOW_MS),
				first,
			),
			anHour: tally(
				cold.filter((wake) => {
					const rested = wake.restedMs ?? HOUR_MS;
					return rested >= CACHE_WINDOW_MS && rested < HOUR_MS;
				}),
				first,
			),
			longer: tally(
				cold.filter((wake) => (wake.restedMs ?? HOUR_MS) >= HOUR_MS),
				first,
			),
		},
		nothing: tally(
			wakes.filter((wake) => wake.outcome === "nothing"),
			run,
		),
		waited: tally(
			wakes.filter((wake) => wake.outcome === "waited"),
			run,
		),
		notMeant: tally(
			wakes.filter((wake) => !wake.meant),
			run,
		),
		by,
		lapses: {
			wakes: sum(cells.map((cell) => cell.lapses)),
			cost: sum(cells.map((cell) => cell.lapseCost)),
		},
	};
}

/** The middle value, or undefined of none. */
function median(values: readonly number[]): number | undefined {
	if (values.length === 0) return undefined;
	const sorted = [...values].sort((a, b) => a - b);
	const middle = Math.floor(sorted.length / 2);
	const upper = sorted[middle] ?? 0;
	return sorted.length % 2 === 1
		? upper
		: ((sorted[middle - 1] ?? upper) + upper) / 2;
}

/** The count as a section to read. */
export function formatIdleCells(count: IdleCells): string {
	const s = count.sums;
	const held = s.idleHours - s.parkedHours;
	const share = (part: number, whole: number) =>
		whole > 0 ? `${Math.round((part / whole) * 100)}%` : "none";
	const lines = [
		"## Idle Cells",
		"",
		`On ${count.day} (UTC), ${count.machine} held ${s.cells} cells, which made ${s.calls} model calls for ${dollars(s.cost)}. Read ${count.at}.`,
		"",
		`- **At rest:** ${hours(s.idleHours)} cell-hours idle, ${hours(held)} of them holding a process and ${hours(s.parkedHours)} parked, holding none. The held hours kept ${s.gbHours.toFixed(1)} GiB-hours of memory.`,
		`- **Now:** ${s.parkedNow} of ${s.idleNow} idle cells hold no process (${share(s.parkedNow, s.idleNow)}).`,
		`- **Wakes:** ${s.wakes}. ${s.cold.wakes} found the prompt cache cold and their first calls cost ${dollars(s.cold.cost)} (median ${dollars(s.coldMedian)}), ${dollars(s.coldWrite)} of it writing the cache again; ${s.warm.wakes} found it warm for ${dollars(s.warm.cost)} (median ${dollars(s.warmMedian)}).`,
		`- **Cold after:** under five minutes of rest ${s.coldAfter.minutes.wakes} (${dollars(s.coldAfter.minutes.cost)}), five minutes to an hour ${s.coldAfter.anHour.wakes} (${dollars(s.coldAfter.anHour.cost)}), an hour or more ${s.coldAfter.longer.wakes} (${dollars(s.coldAfter.longer.cost)}).`,
		`- **Wakes that came to nothing:** ${s.nothing.wakes} runs called no tool, for ${dollars(s.nothing.cost)}; ${s.waited.wakes} more only set a wait again, for ${dollars(s.waited.cost)}.`,
		`- **Wakes not meant for the cell:** ${s.notMeant.wakes}, begun by a mesh message that was context only, sent to more than it and answering nothing, for ${dollars(s.notMeant.cost)}.`,
		`- **Inside a run:** ${s.lapses.wakes} calls came after the cache was gone and paid ${dollars(s.lapses.cost)} to write it again.`,
		"",
		"| Woken by | Wakes | Their runs cost |",
		"|---|---|---|",
		...Object.entries(s.by)
			.sort(([, a], [, b]) => b.cost - a.cost)
			.map(
				([by, tally]) => `| ${by} | ${tally.wakes} | ${dollars(tally.cost)} |`,
			),
		"",
		`Not in it: ${count.knownWrong.join(" ")}${s.memoryGuessed > 0 ? ` ${s.memoryGuessed} cells' memory is so taken.` : ""}`,
		"",
	];
	return lines.join("\n");
}

function dollars(amount: number): string {
	return `$${amount.toFixed(2)}`;
}

function hours(amount: number): string {
	return amount.toFixed(1);
}

/** Every session log under `dir` written at or after `since`, oldest name first. */
function logsWritten(dir: string, since: number): string[] {
	const found: string[] = [];
	const walk = (folder: string, depth: number) => {
		for (const entry of listed(folder)) {
			const path = join(folder, entry.name);
			if (entry.isDirectory() && depth < 2) walk(path, depth + 1);
			else if (
				entry.name.endsWith(".jsonl") &&
				statSync(path).mtimeMs >= since
			) {
				found.push(path);
			}
		}
	};
	walk(dir, 0);
	return found.sort((a, b) => basename(a).localeCompare(basename(b)));
}

/** What a folder holds, or nothing where it can't be listed. */
function listed(folder: string): Dirent[] {
	try {
		return readdirSync(folder, { withFileTypes: true });
	} catch {
		// A machine with no sessions or no mesh yet has no such folder.
		return [];
	}
}

/** The session a log is, from its name: what follows the stamp. */
function sessionOf(path: string): string {
	const name = basename(path, ".jsonl");
	return name.slice(name.indexOf("_") + 1);
}

/** Read each log written since the day began, a line at a time. */
async function readLogs(
	dir: string,
	day: string,
	now: number,
): Promise<Map<string, LogDay>> {
	const from = Date.parse(`${day}T00:00:00.000Z`);
	const seen = new Set<string>();
	const logs = new Map<string, LogDay>();
	for (const path of logsWritten(dir, from)) {
		const count = new LogCount(day, seen);
		const lines = createInterface({
			input: createReadStream(path),
			crlfDelay: Number.POSITIVE_INFINITY,
		});
		for await (const line of lines) count.feed(line);
		logs.set(sessionOf(path), count.done(now));
	}
	return logs;
}

const STANDINGS: readonly Standing[] = [
	"listening",
	"busy",
	"paused",
	"parked",
];

/** The sessions whose presence says they live on this machine. */
function liveCells(
	dir: string,
	machine: string,
	memory: (wake: unknown, pid: unknown) => number | undefined,
): LiveCell[] {
	const cells: LiveCell[] = [];
	for (const { name } of listed(dir)) {
		if (!name.endsWith(".json")) continue;
		const presence = readJson(join(dir, name));
		const state = STANDINGS.find((standing) => standing === presence.state);
		const here = presence.machine === undefined || presence.machine === machine;
		if (state === undefined || !here || typeof presence.session !== "string")
			continue;
		const since = Date.parse(String(presence.changed));
		const owner = isRecord(presence.owner) ? presence.owner : {};
		const held = memory(presence.wake, owner.pid);
		const address = Array.isArray(presence.addresses)
			? presence.addresses[0]
			: undefined;
		cells.push({
			session: presence.session,
			...(typeof address === "string" ? { address } : {}),
			...(typeof presence.quest === "string" ? { quest: presence.quest } : {}),
			state,
			...(Number.isFinite(since) ? { since } : {}),
			...(held === undefined ? {} : { memory: held }),
		});
	}
	return cells;
}

/**
 * The memory a session holds: its hold's control group where this
 * process sits beside it, as a session's on a worker machine does, else its process
 * where that can be read. Anonymous memory alone, since a file's pages
 * are the machine's to take back.
 */
function memoryHeld(wake: unknown, pid: unknown): number | undefined {
	const hold = typeof wake === "string" ? basename(wake, ".wake") : undefined;
	const beside =
		hold === undefined
			? undefined
			: statOf(
					join(ownGroupParent(), `mycelium-pi-${hold}.scope`, "memory.stat"),
					/^anon (\d+)$/m,
					1,
				);
	if (beside !== undefined) return beside;
	if (typeof pid !== "number") return undefined;
	return statOf(`/proc/${pid}/status`, /^RssAnon:\s+(\d+) kB$/m, 1024);
}

/** The folder that holds this process's control group. */
function ownGroupParent(): string {
	try {
		const own = /^0::(.+)$/m.exec(
			readFileSync("/proc/self/cgroup", "utf8"),
		)?.[1];
		return own === undefined
			? "/sys/fs/cgroup"
			: join("/sys/fs/cgroup", dirname(own));
	} catch {
		// No control groups to read, as on a Mac: memory is read from the process or not at all.
		return "/sys/fs/cgroup";
	}
}

/** The number `pattern` finds in the file at `path`, times `unit`. */
function statOf(
	path: string,
	pattern: RegExp,
	unit: number,
): number | undefined {
	try {
		const found = pattern.exec(readFileSync(path, "utf8"))?.[1];
		return found === undefined ? undefined : Number(found) * unit;
	} catch {
		// A process gone, or one in a space this one can't see: its memory is unread.
		return undefined;
	}
}

function readJson(path: string): Readonly<Record<string, unknown>> {
	try {
		const value: unknown = JSON.parse(readFileSync(path, "utf8"));
		return isRecord(value) ? value : {};
	} catch {
		// A presence half written or gone since the folder was listed says nothing.
		return {};
	}
}

/** Count this machine's day from its disk. */
export async function countHere(day: string, now: number): Promise<IdleCells> {
	const machine = hostname();
	return idleCells({
		day,
		now,
		machine,
		logs: await readLogs(sessionsDir(), day, now),
		live: liveCells(
			join(stateDir("mesh-workflow"), "presence"),
			machine,
			memoryHeld,
		),
	});
}

const USAGE =
	"Usage: node scripts/idle-cells.ts [--day YYYY-MM-DD] [--json] [--out <file>]";

async function main(): Promise<void> {
	const args = process.argv.slice(2);
	const option = (name: string) => {
		const index = args.indexOf(name);
		return index >= 0 ? args[index + 1] : undefined;
	};
	const now = Date.now();
	const day =
		option("--day") ?? new Date(now - DAY_MS).toISOString().slice(0, 10);
	if (!/^\d{4}-\d{2}-\d{2}$/.test(day) || args.includes("--help")) {
		console.error(USAGE);
		process.exit(2);
	}
	const count = await countHere(day, now);
	const said = args.includes("--json")
		? `${JSON.stringify(count)}\n`
		: formatIdleCells(count);
	const out = option("--out");
	if (out === undefined) process.stdout.write(said);
	else {
		writeFileSync(out, said);
		console.log(`Wrote the count of ${day} to ${out}.`);
	}
}

if (import.meta.main) {
	await main();
}
