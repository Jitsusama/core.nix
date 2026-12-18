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
 *   node scripts/idle-cells.ts [--day YYYY-MM-DD] --sums
 *
 * Without a day it counts the UTC day before today. It prints a
 * report to read, or with `--json` every cell and wake as data. With
 * `--sums` it writes the day as a few sums where the machine keeps
 * them to be taken home (`idle-cells-day.ts`), and prints no report.
 * Having written them it writes the day's waits on one named cell or
 * machine (`waits-on-one.ts`), the asks that reached the person
 * (`asks-of-realm.ts`) and the strains its sessions sensed of
 * themselves (`strains-of-realm.ts`) where a run from another machine
 * reads them:
 * a session starts `--sums` for a closed day on a machine no daily
 * measure runs on, and those counts have no other start there. It
 * says beside the sums which of them it offered (`idle-day.ts`).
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
import {
	idleDayPath,
	sayOffered,
} from "../extensions/observability-workflow/idle-day.ts";
import { sessionsDir } from "../extensions/spend-workflow/indexer.ts";
import { stateDir } from "../lib/internal/paths.ts";
import { isRecord } from "../lib/internal/record.ts";
import { askedOfDay } from "./asks-of-cells.ts";
import { closedAsks } from "./asks-of-realm.ts";
import {
	type AfterCompaction,
	afterCompactionOf,
	cacheLines,
	dollars,
	type Lay,
	laysOf,
	laysTable,
	type ShortKept,
	shortKeptOf,
} from "./idle-cells-cache.ts";
import {
	type DaySums,
	daysLine,
	type MachinesDay,
	readDays,
	sumDays,
	sumsRun,
} from "./idle-cells-day.ts";
import {
	CACHE_WINDOW_MS,
	LogCount,
	type LogDay,
	type Restart,
	type Wake,
	type WakeBy,
} from "./idle-cells-log.ts";
import { type RealmRead, readRealms, realmLine } from "./idle-cells-realm.ts";
import { strainsOfDay } from "./strains-of-realm.ts";
import { shareClosedDay } from "./waits-on-one.ts";

const DAY_MS = 86_400_000;
const HOUR_MS = 3_600_000;
const GIB = 2 ** 30;

/** How a session that lives on this machine stands as it is counted. */
export type Standing = "listening" | "busy" | "waiting" | "paused" | "parked";

/** A session that lives on this machine, as its presence says it. */
export interface LiveCell {
	readonly session: string;
	readonly address?: string;
	readonly quest?: string;
	readonly state: Standing;
	/** When it parked, where it is parked. */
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
	/** Its first calls after it started again on a newly laid harness. */
	readonly restarts: readonly Restart[];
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
	/** Cells that rested or called a model in the day; one made since isn't of it. */
	readonly cells: number;
	readonly idleHours: number;
	readonly parkedHours: number;
	readonly gbHours: number;
	/** Cells whose memory couldn't be read and was taken as the median. */
	readonly memoryGuessed: number;
	/** Cells holding a process whose memory nothing could say, counted as none. */
	readonly memoryUnread: number;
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
	/**
	 * Wakes of a cell that held no process as it rested, with what
	 * their first calls cost. Of those a message meant for the cell
	 * began: how many, the middle time from that message's sending to
	 * the cell's first act, and the middle cost of that first call;
	 * null where there were none.
	 */
	readonly suspended: Tally & {
		readonly meant: number;
		readonly actMedianMs: number | null;
		readonly firstMedian: number | null;
	};
	/** First calls after a restart, by the harness laid, the costliest lay first. */
	readonly afterRestart: readonly Lay[];
	/** Wakes after the cell summed its context up as it rested. */
	readonly afterCompaction: AfterCompaction;
	/**
	 * Cold wakes after five minutes or more of rest on a cache the cell
	 * had last written to be kept five minutes, by cell, the costliest
	 * first.
	 */
	readonly shortKept: readonly ShortKept[];
	readonly by: Readonly<Partial<Record<WakeBy, Tally>>>;
}

/** The whole count. */
export interface IdleCells {
	readonly day: string;
	readonly machine: string;
	readonly at: string;
	readonly cells: readonly CellDay[];
	readonly sums: Sums;
	/**
	 * Each realm's idle cells as they stood when it was counted, or why
	 * its node didn't say; missing from a count that asked no node.
	 */
	readonly realms?: readonly RealmRead[];
	/**
	 * The other machines' days that were gathered here, summed for the
	 * day counted and for the day before it, each with nothing where
	 * no machine has said that day; missing where no machine's day is
	 * gathered at all, as on a worker machine.
	 */
	readonly days?: readonly MachinesDay[];
	/** Logs written since the day began that couldn't be read. */
	readonly logsUnread: number;
	readonly knownWrong: readonly string[];
}

/** How a cell stands while it rests with its process held. */
const RESTS_HOLDING: ReadonlySet<Standing> = new Set([
	"listening",
	"waiting",
	"paused",
]);

/** What the count can't say, said with every count. */
const KNOWN_WRONG = [
	"Memory is what each cell at rest holds as it is counted, not what it held through the day; a busy cell's is taken as the median of those.",
	"A wake is taken as begun by a message that reached the log as its call began.",
	"A run that called no tool is read as coming to nothing, though its words may have been the work.",
	"A cell that left this machine or ended keeps its wakes and loses its last rest, which nothing in its log ended.",
	"A cell parked before a version that says so as it wakes reads as holding its process.",
	"The seconds to a parked cell's first act run from the sending machine's clock to this one's.",
	"A cell starting again onto a newly laid harness says it is parked for the seconds that takes, and is counted so if read then; a park whose holder went with a restart of its machine still reads as parked across the realm.",
];

/** Sum the day from what each log said and the cells that live here. */
export function idleCells(opts: {
	day: string;
	now: number;
	machine: string;
	logs: ReadonlyMap<string, LogDay>;
	live: readonly LiveCell[];
	logsUnread?: number;
	realms?: readonly RealmRead[];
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
		// A living cell with no log read rested through all of the day. One
		// with no presence here left or ended, nobody knows when, so the
		// rest its log leaves open isn't counted.
		const idleMs =
			log === undefined
				? Math.max(0, end - from)
				: log.idleMs - (cell === undefined ? log.unendedMs : 0);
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
		if (held !== undefined && read === undefined && guess !== undefined) {
			memoryGuessed += 1;
		}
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
			restarts: log?.restarts ?? [],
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
		...(opts.realms === undefined ? {} : { realms: opts.realms }),
		logsUnread: opts.logsUnread ?? 0,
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
	const parked = wakes.filter((wake) => wake.parked === true);
	// What a parked cell is woken for: a message, and one meant for it.
	const called = parked.filter((wake) => wake.by === "mesh" && wake.meant);
	return {
		cells: cells.filter((cell) => cell.idleMs > 0 || cell.calls > 0).length,
		idleHours: sum(cells.map((cell) => cell.idleMs)) / HOUR_MS,
		parkedHours: sum(cells.map((cell) => cell.parkedMs)) / HOUR_MS,
		gbHours: sum(cells.map((cell) => cell.gbHours)),
		memoryGuessed,
		memoryUnread: cells.filter(
			(cell) =>
				cell.state !== "parked" &&
				cell.state !== "gone" &&
				cell.memory === null,
		).length,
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
		suspended: {
			...tally(parked, first),
			meant: called.length,
			actMedianMs:
				median(
					called.map((wake) => wake.actMs).filter((ms) => ms !== undefined),
				) ?? null,
			firstMedian: median(called.map(first)) ?? null,
		},
		afterRestart: laysOf(cells.flatMap((cell) => cell.restarts)),
		afterCompaction: afterCompactionOf(cells),
		shortKept: shortKeptOf(cells),
		by,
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
		...(count.realms ?? []).map(realmLine),
		`- **Wakes:** ${s.wakes}. ${s.cold.wakes} found the prompt cache cold and their first calls cost ${dollars(s.cold.cost)} (median ${dollars(s.coldMedian)}), ${dollars(s.coldWrite)} of it writing the cache again; ${s.warm.wakes} found it warm for ${dollars(s.warm.cost)} (median ${dollars(s.warmMedian)}).`,
		`- **Cold after:** under five minutes of rest ${s.coldAfter.minutes.wakes} (${dollars(s.coldAfter.minutes.cost)}), five minutes to an hour ${s.coldAfter.anHour.wakes} (${dollars(s.coldAfter.anHour.cost)}), an hour or more ${s.coldAfter.longer.wakes} (${dollars(s.coldAfter.longer.cost)}).`,
		`- **Wakes that came to nothing:** ${s.nothing.wakes} runs called no tool, for ${dollars(s.nothing.cost)}; ${s.waited.wakes} more only set a wait again, for ${dollars(s.waited.cost)}.`,
		`- **Wakes not meant for the cell:** ${s.notMeant.wakes}, begun by a mesh message that was context only, sent to more than it and answering nothing, for ${dollars(s.notMeant.cost)}.`,
		suspendedLine(s.suspended),
		...cacheLines(s.afterRestart, s.shortKept, s.afterCompaction),
		...(count.days ?? []).map(({ day, sum }) => daysLine(day, sum)),
		"",
		"| Woken by | Wakes | Their runs cost |",
		"|---|---|---|",
		...Object.entries(s.by)
			.sort(([, a], [, b]) => b.cost - a.cost)
			.map(
				([by, tally]) => `| ${by} | ${tally.wakes} | ${dollars(tally.cost)} |`,
			),
		"",
		...laysTable(s.afterRestart),
		`Not in it: ${count.knownWrong.join(" ")}${s.memoryGuessed > 0 ? ` ${s.memoryGuessed} cells' memory is so taken.` : ""}${s.memoryUnread > 0 ? ` ${s.memoryUnread} cells' memory could be neither read nor taken from others, and is counted as none.` : ""}${count.logsUnread > 0 ? ` ${count.logsUnread} logs couldn't be read and are left out.` : ""}`,
		"",
	];
	return lines.join("\n");
}

/** What the wakes of cells that held no process came to, as one line. */
function suspendedLine(woken: Sums["suspended"]): string {
	const head = "- **Woken from a park:**";
	if (woken.wakes === 0) {
		return `${head} none: no cell that held no process was started again.`;
	}
	const all = `${head} ${woken.wakes} wakes of a cell that held no process, their first calls ${dollars(woken.cost)}.`;
	if (woken.actMedianMs === null || woken.firstMedian === null) {
		return `${all} None was begun by a message meant for the cell.`;
	}
	const seconds = (woken.actMedianMs / 1000).toFixed(1);
	return `${all} The ${woken.meant} begun by a message meant for the cell took a median of ${seconds} seconds from its sending to the cell's first act, and that first call cost a median of ${dollars(woken.firstMedian)}.`;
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
			else if (entry.name.endsWith(".jsonl") && writtenAt(path) >= since) {
				found.push(path);
			}
		}
	};
	walk(dir, 0);
	return found.sort((a, b) => basename(a).localeCompare(basename(b)));
}

/** When a file was last written, or never where it is gone since its folder was listed. */
function writtenAt(path: string): number {
	try {
		return statSync(path).mtimeMs;
	} catch {
		// A log moved or removed between the listing and this look is no log of the day.
		return Number.NEGATIVE_INFINITY;
	}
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

/**
 * Read each log written since the day began, a line at a time. One
 * that can't be read to its end is left out and counted, so a log
 * that goes as the count runs costs the day one cell and not its
 * report.
 */
async function readLogs(
	dir: string,
	day: string,
	now: number,
): Promise<{ logs: Map<string, LogDay>; unread: number }> {
	const from = Date.parse(`${day}T00:00:00.000Z`);
	const seen = new Set<string>();
	const logs = new Map<string, LogDay>();
	let unread = 0;
	for (const path of logsWritten(dir, from)) {
		const count = new LogCount(day, seen);
		try {
			const lines = createInterface({
				input: createReadStream(path),
				crlfDelay: Number.POSITIVE_INFINITY,
			});
			for await (const line of lines) count.feed(line);
		} catch {
			// Gone or unreadable part-way: what it fed is half a day, so none of it is kept.
			unread += 1;
			continue;
		}
		logs.set(sessionOf(path), count.done(now));
	}
	return { logs, unread };
}

/** Every way a presence says its session stands (`PEER_STATES`, lib/mesh/presence.ts). */
export const STANDINGS: readonly Standing[] = [
	"listening",
	"busy",
	"waiting",
	"paused",
	"parked",
];

/**
 * The sessions whose presence says they live on this machine. A
 * parked one is parked since its marker says, since its presence says
 * only when its last run ended. A process several conversations share,
 * as a pi host's is, is counted once between them.
 */
function liveCells(
	dir: string,
	parked: string,
	machine: string,
	memory: {
		ofHold(wake: unknown): number | undefined;
		ofProcess(pid: unknown): number | undefined;
	},
): LiveCell[] {
	const here = listed(dir)
		.filter(({ name }) => name.endsWith(".json"))
		.map(({ name }) => readJson(join(dir, name)))
		.filter(
			(presence) =>
				presence.machine === undefined || presence.machine === machine,
		);
	const ownerOf = (presence: Readonly<Record<string, unknown>>) =>
		isRecord(presence.owner) ? presence.owner : {};
	// A pid is one process only with when it started: sessions fenced
	// apart each count their own pids from one.
	const processOf = (presence: Readonly<Record<string, unknown>>) =>
		`${String(ownerOf(presence).pid)} ${String(ownerOf(presence).startTicks)}`;
	const sharing = new Map<string, number>();
	for (const presence of here) {
		const process = processOf(presence);
		sharing.set(process, (sharing.get(process) ?? 0) + 1);
	}
	const cells: LiveCell[] = [];
	for (const presence of here) {
		const state = STANDINGS.find((standing) => standing === presence.state);
		if (state === undefined || typeof presence.session !== "string") continue;
		const marker = readJson(join(parked, `${presence.session}.json`));
		const since = Date.parse(String(marker.parkedAt ?? presence.changed));
		const ofProcess = memory.ofProcess(ownerOf(presence).pid);
		const held =
			memory.ofHold(presence.wake) ??
			(ofProcess === undefined
				? undefined
				: ofProcess / (sharing.get(processOf(presence)) ?? 1));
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
const memoryHeld = {
	ofHold(wake: unknown): number | undefined {
		if (typeof wake !== "string") return undefined;
		const scope = `mycelium-pi-${basename(wake, ".wake")}.scope`;
		return statOf(
			join(ownGroupParent(), scope, "memory.stat"),
			/^anon (\d+)$/m,
			1,
		);
	},
	ofProcess(pid: unknown): number | undefined {
		if (typeof pid !== "number") return undefined;
		return statOf(`/proc/${pid}/status`, /^RssAnon:\s+(\d+) kB$/m, 1024);
	},
};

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

/**
 * Count this machine's day from its disk, with each realm its nodes
 * serve as `realms` reads them.
 */
export async function countHere(
	day: string,
	now: number,
	realms: () => readonly RealmRead[] = readRealms,
	gathered: (day: string) => DaySums[] | undefined = readDays,
): Promise<IdleCells> {
	const machine = hostname();
	const { logs, unread } = await readLogs(sessionsDir(), day, now);
	const count = idleCells({
		day,
		now,
		machine,
		logs,
		logsUnread: unread,
		realms: realms(),
		live: liveCells(
			join(stateDir("mesh-workflow"), "presence"),
			join(stateDir("park-workflow"), "parked"),
			machine,
			memoryHeld,
		),
	});
	// The day counted, which machines at rest since it closed haven't
	// said yet, and the day before it, which by now they have.
	const before = new Date(Date.parse(`${day}T00:00:00.000Z`) - DAY_MS)
		.toISOString()
		.slice(0, 10);
	const days: MachinesDay[] = [];
	for (const one of [day, before]) {
		const far = gathered(one);
		if (far === undefined) return count;
		// Its own day is the count above, whatever was gathered of it.
		const others = far.filter((sums) => sums.machine !== machine);
		days.push({ day: one, sum: sumDays(one, others) });
	}
	return { ...count, days };
}

const USAGE =
	"Usage: node scripts/idle-cells.ts [--day YYYY-MM-DD] [--json] [--out <file>] [--sums]";

async function main(): Promise<void> {
	const args = process.argv.slice(2);
	const valued = new Set(["--day", "--out"]);
	const option = (name: string) => {
		const index = args.indexOf(name);
		return index >= 0 ? args[index + 1] : undefined;
	};
	const now = Date.now();
	const day =
		option("--day") ?? new Date(now - DAY_MS).toISOString().slice(0, 10);
	// A word it doesn't know, an option with no value or a day that is no
	// date would count something other than what was asked, and say nothing.
	const known = args.every(
		(arg, at) =>
			arg === "--json" ||
			arg === "--sums" ||
			(valued.has(arg) && args[at + 1] !== undefined) ||
			valued.has(args[at - 1] ?? ""),
	);
	const dated =
		/^\d{4}-\d{2}-\d{2}$/.test(day) &&
		Number.isFinite(Date.parse(`${day}T00:00:00.000Z`));
	if (!(known && dated)) {
		console.error(USAGE);
		process.exit(2);
	}
	if (args.includes("--sums")) {
		// The sums hold nothing of a realm or of other machines' days.
		const own = () =>
			countHere(
				day,
				now,
				() => [],
				() => undefined,
			);
		process.exitCode = await sumsRun(day, now, own);
		if (process.exitCode === 0) {
			const shared = shareClosedDay(day, [
				closedAsks(day, now),
				askedOfDay(day).counted,
				strainsOfDay(day).counted,
			]);
			sayOffered(idleDayPath(day), shared);
			console.log(shared.trimEnd());
		}
		return;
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
