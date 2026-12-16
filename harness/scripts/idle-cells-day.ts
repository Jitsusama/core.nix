/**
 * A machine's day of idle cells as a few sums, small enough to be
 * carried home, and the sum of several machines' days.
 *
 * The count reads a machine's session logs, and a log never leaves
 * its machine. So home's count said what waking cost on the machine
 * it ran on and nothing of the rest: on 16 December 180 of the
 * realm's idle sessions were on 11 worker machines whose logs home
 * never reads. A machine can count its own day, though, and what the
 * steering needs of it is a dozen numbers: hours at rest and how many
 * of them held a process, wakes, what the cold ones and the ones that
 * came to nothing cost, and how long a parked cell took to act.
 *
 * A day's sums hold numbers, a date, a time and the machine's name:
 * no session, no address, no path and nobody's words, so a file of
 * them can cross where a log can't. They are read back as a
 * stranger's: every field is held to its kind and its bound, and a
 * file with one that isn't is left out whole.
 *
 * The middle time to a parked cell's first act can't be had from
 * each machine's middle, so a day carries the times themselves, 32
 * at the most, thinned evenly where there were more: the middle over
 * machines is then of what was carried, and near enough: it weighs
 * a machine with a hundred such wakes as one with 32.
 *
 * Home says the other machines' days twice: for the day it counts,
 * which a machine at rest since that day closed hasn't said yet, and
 * for the day before it, which by then each has. Its own day is the
 * report the line stands in.
 */

import { randomUUID } from "node:crypto";
import {
	closeSync,
	constants,
	fstatSync,
	mkdirSync,
	openSync,
	readdirSync,
	readFileSync,
	renameSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import {
	countingMarker,
	idleDayPath,
} from "../extensions/observability-workflow/idle-day.ts";
import { humusDir } from "../lib/internal/quest/sessions/necromass.ts";
import { isRecord } from "../lib/internal/record.ts";
import type { IdleCells, Tally } from "./idle-cells.ts";
import { dollars } from "./idle-cells-cache.ts";

/** The word a file of a day's sums opens with. */
export const DAY_SCHEMA = "idle-day.v1";

/** How many times and costs of parked wakes a day carries. */
export const SAMPLES_MOST = 32;

/** The largest file of a day's sums that is read, in bytes. */
export const DAY_MOST_BYTES = 2048;

/** One machine's finished day. */
export interface DaySums {
	readonly schema: typeof DAY_SCHEMA;
	readonly day: string;
	readonly machine: string;
	/** When it was counted, as an ISO time. */
	readonly at: string;
	readonly cells: number;
	/** Cell-hours at rest, and those of them a process was held for. */
	readonly restHours: number;
	readonly heldHours: number;
	/** What the day's model calls cost. */
	readonly cost: number;
	readonly wakes: number;
	/** First calls that found the cache cold. */
	readonly cold: Tally;
	/** Runs that called no tool, and those that only set a wait again. */
	readonly nothing: Tally;
	readonly waited: Tally;
	/** Runs begun by a message that was context only. */
	readonly notMeant: Tally;
	/**
	 * Wakes of a cell that held no process. Of those a message meant
	 * for the cell began: the milliseconds from its sending to the
	 * cell's first act, and what each first call cost.
	 */
	readonly parked: Tally & {
		readonly actMs: readonly number[];
		readonly first: readonly number[];
	};
	/** Logs of the day that couldn't be read, so the day is short of them. */
	readonly logsUnread: number;
}

/** `values` in order, thinned evenly to `most` where there are more. */
function thinned(values: readonly number[], most: number): number[] {
	const sorted = [...values].sort((a, b) => a - b);
	if (sorted.length <= most) return sorted;
	const step = (sorted.length - 1) / (most - 1);
	return Array.from(
		{ length: most },
		(_, nth) => sorted[Math.round(nth * step)] ?? 0,
	);
}

/** A number cut to `places`, so a day stays small as text. */
function cut(value: number, places: number): number {
	return Number(value.toFixed(places));
}

function tallyOf(tally: Tally): Tally {
	return { wakes: tally.wakes, cost: cut(tally.cost, 4) };
}

/** What a count says of its day, as the sums that go home. */
export function daySums(count: IdleCells): DaySums {
	const s = count.sums;
	const called = count.cells
		.flatMap((cell) => cell.wakes)
		.filter((wake) => wake.parked === true && wake.by === "mesh" && wake.meant);
	return {
		schema: DAY_SCHEMA,
		day: count.day,
		machine: count.machine,
		at: count.at,
		cells: s.cells,
		restHours: cut(s.idleHours, 2),
		heldHours: cut(s.idleHours - s.parkedHours, 2),
		cost: cut(s.cost, 2),
		wakes: s.wakes,
		cold: tallyOf(s.cold),
		nothing: tallyOf(s.nothing),
		waited: tallyOf(s.waited),
		notMeant: tallyOf(s.notMeant),
		parked: {
			...tallyOf(s.suspended),
			actMs: thinned(
				called.map((wake) => wake.actMs).filter((ms) => ms !== undefined),
				SAMPLES_MOST,
			).map((ms) => Math.round(ms)),
			first: thinned(
				called.map((wake) => wake.firstCost),
				SAMPLES_MOST,
			).map((cost) => cut(cost, 4)),
		},
		logsUnread: count.logsUnread,
	};
}

/**
 * The most a machine's day is believed to hold: cells, wakes, logs
 * left unread and dollars. Far past any day counted (the busiest
 * machine of 15 December held 24 cells, 2,017 wakes and $2,455), and
 * far short of what would make a sum over machines mean nothing.
 */
const CELLS_MOST = 10_000;
const WAKES_MOST = 1_000_000;
const DOLLARS_MOST = 1_000_000;

/** The longest a message is believed to have waited on a parked cell, in days. */
const ACT_MOST_DAYS = 7;

/** What a sum cut to a few places may run over the sum it is part of. */
const ROUNDING = 0.01;

/** An amount: a number that is finite, not below zero and at most `most`. */
function isAmount(value: unknown, most: number): value is number {
	return (
		typeof value === "number" &&
		Number.isFinite(value) &&
		value >= 0 &&
		value <= most
	);
}

/** A count: a whole amount. */
function isCount(value: unknown, most: number): value is number {
	return isAmount(value, most) && Number.isInteger(value);
}

/** A tally of some of a day's `wakes`, costing no more than its `cost`. */
function isTally(value: unknown, wakes: number, cost: number): value is Tally {
	return (
		isRecord(value) &&
		isCount(value.wakes, wakes) &&
		isAmount(value.cost, cost + ROUNDING)
	);
}

/** At most `most` amounts, each at most `each`. */
function isSamples(
	value: unknown,
	most: number,
	each: number,
): value is readonly number[] {
	return (
		Array.isArray(value) &&
		value.length <= most &&
		value.every((one) => isAmount(one, each))
	);
}

/** A machine's name, as a node takes one. */
const MACHINE = /^[\w.-]{1,64}$/;

/**
 * Whether `value` is a day's sums: every field of its kind, in its
 * bound and no more than the field it is part of. A file is a
 * stranger's, and home adds what it says to its own report, so one
 * that says more hours than its cells had in a day, more cold wakes
 * than wakes, or a cost past any day's is no day's sums at all.
 */
export function isDaySums(value: unknown): value is DaySums {
	if (!isRecord(value)) return false;
	const { cells, restHours, cost, wakes, parked } = value;
	if (
		!(
			isCount(cells, CELLS_MOST) &&
			isAmount(restHours, cells * 24 + ROUNDING) &&
			isAmount(cost, DOLLARS_MOST) &&
			isCount(wakes, WAKES_MOST)
		)
	) {
		return false;
	}
	const tally = (one: unknown) => isTally(one, wakes, cost);
	return (
		value.schema === DAY_SCHEMA &&
		typeof value.day === "string" &&
		/^\d{4}-\d{2}-\d{2}$/.test(value.day) &&
		typeof value.machine === "string" &&
		MACHINE.test(value.machine) &&
		typeof value.at === "string" &&
		value.at.length <= 32 &&
		Number.isFinite(Date.parse(value.at)) &&
		isAmount(value.heldHours, restHours + ROUNDING) &&
		[value.cold, value.nothing, value.waited, value.notMeant].every(tally) &&
		tally(parked) &&
		isRecord(parked) &&
		isSamples(
			parked.actMs,
			Math.min(SAMPLES_MOST, Number(parked.wakes)),
			ACT_MOST_DAYS * 86_400_000,
		) &&
		isSamples(
			parked.first,
			Math.min(SAMPLES_MOST, Number(parked.wakes)),
			cost + ROUNDING,
		) &&
		isCount(value.logsUnread, WAKES_MOST)
	);
}

/**
 * A day's sums from the text of its file, or nothing where the text
 * is too long, no JSON or not a day's sums.
 */
export function daySumsFrom(text: string): DaySums | undefined {
	if (text.length > DAY_MOST_BYTES) return undefined;
	try {
		const value: unknown = JSON.parse(text);
		return isDaySums(value) ? value : undefined;
	} catch {
		// A file that is no JSON is no day's sums, as one of another shape.
		return undefined;
	}
}

/**
 * Write the sums of a count's day where this machine keeps them, or
 * in `folder`, whole or not at all, and take away the marker that
 * claimed them.
 */
export function writeSums(count: IdleCells, folder?: string): string {
	const path = idleDayPath(count.day, folder);
	// Named by chance, not by pid: sessions on a worker machine each
	// count pids from one, so two counts can hold the same.
	const made = `${path}.${randomUUID()}`;
	mkdirSync(dirname(path), { recursive: true });
	writeFileSync(made, `${JSON.stringify(daySums(count))}\n`);
	renameSync(made, path);
	rmSync(countingMarker(path), { force: true });
	return path;
}

/**
 * How long a count started to write a day's sums may run: a day of
 * 24 cells and 17,852 model calls took 11 seconds on 16 December.
 */
const SUMS_WITHIN_MS = 10 * 60_000;

/**
 * The count's `--sums`: count `day` by `counted` and write its sums,
 * saying what was done, and answer the code to exit with. A day that
 * hasn't closed at `now` is refused before it is counted, since a
 * day's sums are taken home once and never asked for again.
 */
export async function sumsRun(
	day: string,
	now: number,
	counted: () => Promise<IdleCells>,
): Promise<number> {
	if (Date.parse(`${day}T00:00:00.000Z`) + 86_400_000 > now) {
		console.error(`${day} hasn't closed, so its sums aren't written.`);
		return 2;
	}
	// Nobody waits on it, so a count that hangs ends itself; what
	// started it starts another once its claim has gone stale.
	setTimeout(() => {
		console.error(`The count of ${day} ran past its time, and ends.`);
		process.exit(3);
	}, SUMS_WITHIN_MS).unref();
	console.log(`Wrote the sums of ${day} to ${writeSums(await counted())}.`);
	return 0;
}

/** How a day's file is opened: following no link, waiting on no pipe. */
const READ_AS_FILE =
	constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK;

/**
 * The day's sums in the regular file at `path`, or nothing: a link,
 * a pipe, a folder, a file past the bound and one that is no day's
 * sums are each passed over, judged by what was opened.
 */
export function daySumsAt(path: string): DaySums | undefined {
	let file: number;
	try {
		file = openSync(path, READ_AS_FILE);
	} catch {
		// Nothing there, a link, or nothing this account may read.
		return undefined;
	}
	try {
		const stats = fstatSync(file);
		if (!stats.isFile() || stats.size > DAY_MOST_BYTES) return undefined;
		return daySumsFrom(readFileSync(file, "utf8"));
	} catch {
		// Opened and then unreadable: no day is had from it.
		return undefined;
	} finally {
		closeSync(file);
	}
}

/**
 * Each machine's sums of `day` that `root`, the humus, holds as
 * `<machine>/<day>.idle.json`, or nothing where no such folder
 * stands. A file is its folder's machine's, whatever it says inside:
 * the gatherer named the folder from the machine it reached.
 */
export function readDays(
	day: string,
	root: string = humusDir(),
): DaySums[] | undefined {
	let machines: string[];
	try {
		machines = readdirSync(root, { withFileTypes: true })
			.filter((entry) => entry.isDirectory() && MACHINE.test(entry.name))
			.map((entry) => entry.name);
	} catch {
		// No humus is kept here, as on a worker machine: nothing to sum.
		return undefined;
	}
	const days: DaySums[] = [];
	for (const machine of machines) {
		// A machine whose day wasn't gathered, or can't be read, is seen
		// missing: the sum names the machines it holds.
		const sums = daySumsAt(join(root, machine, `${day}.idle.json`));
		if (sums?.day === day) days.push({ ...sums, machine });
	}
	return days;
}

/** Several machines' days as one. */
export interface DaysSum {
	readonly day: string;
	/** The machines whose day is in it, in name order. */
	readonly machines: readonly string[];
	readonly cells: number;
	readonly restHours: number;
	readonly heldHours: number;
	readonly cost: number;
	readonly wakes: number;
	readonly cold: Tally;
	readonly nothing: Tally;
	readonly waited: Tally;
	readonly notMeant: Tally;
	/** Logs the machines couldn't read, so the sum is short of them. */
	readonly logsUnread: number;
	readonly parked: Tally & {
		/** How many of them a message meant for the cell began. */
		readonly meant: number;
		readonly actMedianMs: number | null;
		readonly firstMedian: number | null;
	};
}

/** The middle value, or null of none. */
function middle(values: readonly number[]): number | null {
	if (values.length === 0) return null;
	const sorted = [...values].sort((a, b) => a - b);
	const half = Math.floor(sorted.length / 2);
	const upper = sorted[half] ?? 0;
	return sorted.length % 2 === 1
		? upper
		: ((sorted[half - 1] ?? upper) + upper) / 2;
}

/**
 * The days of `day` among `days` as one, a machine counted once by
 * its newest; nothing where none is of that day.
 */
export function sumDays(
	day: string,
	days: readonly DaySums[],
): DaysSum | undefined {
	const newest = new Map<string, DaySums>();
	for (const one of days) {
		if (one.day !== day) continue;
		const held = newest.get(one.machine);
		if (held === undefined || Date.parse(one.at) > Date.parse(held.at)) {
			newest.set(one.machine, one);
		}
	}
	const each = [...newest.values()];
	if (each.length === 0) return undefined;
	const sum = (of: (one: DaySums) => number) =>
		each.reduce((total, one) => total + of(one), 0);
	const tally = (of: (one: DaySums) => Tally): Tally => ({
		wakes: sum((one) => of(one).wakes),
		cost: sum((one) => of(one).cost),
	});
	const acts = each.flatMap((one) => one.parked.actMs);
	return {
		day,
		machines: [...newest.keys()].sort(),
		cells: sum((one) => one.cells),
		restHours: sum((one) => one.restHours),
		heldHours: sum((one) => one.heldHours),
		cost: sum((one) => one.cost),
		wakes: sum((one) => one.wakes),
		cold: tally((one) => one.cold),
		nothing: tally((one) => one.nothing),
		waited: tally((one) => one.waited),
		notMeant: tally((one) => one.notMeant),
		logsUnread: sum((one) => one.logsUnread),
		parked: {
			...tally((one) => one.parked),
			meant: acts.length,
			actMedianMs: middle(acts),
			firstMedian: middle(each.flatMap((one) => one.parked.first)),
		},
	};
}

/** The other machines' days of one day, summed; nothing where none said it. */
export interface MachinesDay {
	readonly day: string;
	readonly sum: DaysSum | undefined;
}

/** The other machines' days of `day` as the line the count says of them. */
export function daysLine(day: string, read: DaysSum | undefined): string {
	const head = `- **Across the other machines that said their ${day}:**`;
	if (read === undefined) return `${head} none has said it here yet.`;
	const parked = read.restHours - read.heldHours;
	const share =
		read.restHours > 0
			? ` (${Math.round((parked / read.restHours) * 100)}% parked)`
			: "";
	const woken =
		read.parked.actMedianMs === null || read.parked.firstMedian === null
			? `${read.parked.wakes} wakes from a park, none begun by a message meant for the cell`
			: `${read.parked.wakes} wakes from a park; of those a message meant for the cell began, at most ${SAMPLES_MOST} a machine are carried, and those ${read.parked.meant} took a median of ${(read.parked.actMedianMs / 1000).toFixed(1)} seconds to the cell's first act, the first call a median of ${dollars(read.parked.firstMedian)}`;
	return `${head} ${read.machines.length} of them, ${read.cells} cells, ${dollars(read.cost)} of model calls. At rest ${read.restHours.toFixed(1)} cell-hours, ${read.heldHours.toFixed(1)} of them holding a process${share}. ${read.wakes} wakes: ${read.cold.wakes} cold for ${dollars(read.cold.cost)}; ${read.nothing.wakes} runs called no tool, for ${dollars(read.nothing.cost)}, and ${read.waited.wakes} only set a wait again, for ${dollars(read.waited.cost)}; ${read.notMeant.wakes} not meant for the cell, for ${dollars(read.notMeant.cost)}; ${woken}. The machines: ${read.machines.join(", ")}.${read.logsUnread > 0 ? ` They left ${read.logsUnread} logs unread, so the sum is short of those.` : ""}`;
}
