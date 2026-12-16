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
 * machines is then of what was carried, and near enough.
 */

import { readdirSync, readFileSync, statSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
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
	};
}

/** A count or an amount: a number that is finite and not below zero. */
function isAmount(value: unknown): value is number {
	return typeof value === "number" && Number.isFinite(value) && value >= 0;
}

function isTally(value: unknown): value is Tally {
	return (
		isRecord(value) &&
		isAmount(value.wakes) &&
		Number.isInteger(value.wakes) &&
		isAmount(value.cost)
	);
}

function isSamples(value: unknown): value is readonly number[] {
	return (
		Array.isArray(value) &&
		value.length <= SAMPLES_MOST &&
		value.every(isAmount)
	);
}

/** A machine's name, as a node takes one. */
const MACHINE = /^[\w.-]{1,64}$/;

/** Whether `value` is a day's sums, every field of its kind and in its bound. */
export function isDaySums(value: unknown): value is DaySums {
	if (!isRecord(value)) return false;
	const { parked } = value;
	return (
		value.schema === DAY_SCHEMA &&
		typeof value.day === "string" &&
		/^\d{4}-\d{2}-\d{2}$/.test(value.day) &&
		typeof value.machine === "string" &&
		MACHINE.test(value.machine) &&
		typeof value.at === "string" &&
		value.at.length <= 32 &&
		Number.isFinite(Date.parse(value.at)) &&
		[value.cells, value.restHours, value.heldHours, value.cost].every(
			isAmount,
		) &&
		isAmount(value.wakes) &&
		[value.cold, value.nothing, value.waited, value.notMeant].every(isTally) &&
		isTally(parked) &&
		isRecord(parked) &&
		isSamples(parked.actMs) &&
		isSamples(parked.first)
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
 * Where home keeps what it gathered from each machine, a folder a
 * machine: the humus, under the state home and not this package's.
 */
export function humusRoot(env: NodeJS.ProcessEnv = process.env): string {
	const state = env.XDG_STATE_HOME || join(homedir(), ".local", "state");
	return join(state, "humus");
}

/**
 * Each machine's sums of `day` that `root` holds, as
 * `<machine>/<day>.idle.json`, or nothing where no such folder
 * stands. A file is its folder's machine's, whatever it says inside:
 * the gatherer named the folder from the machine it reached.
 */
export function readDays(
	day: string,
	root: string = humusRoot(),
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
		const path = join(root, machine, `${day}.idle.json`);
		try {
			if (statSync(path).size > DAY_MOST_BYTES) continue;
			const sums = daySumsFrom(readFileSync(path, "utf8"));
			if (sums?.day === day) days.push({ ...sums, machine });
		} catch {
			// This machine's day wasn't gathered, or can't be read: the
			// sum says how many machines it holds, so it is seen missing.
		}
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
		parked: {
			...tally((one) => one.parked),
			meant: acts.length,
			actMedianMs: middle(acts),
			firstMedian: middle(each.flatMap((one) => one.parked.first)),
		},
	};
}

/**
 * The machines' days as the line the count says of them; no line
 * where no machine's day is gathered here.
 */
export function daysLines(day: string, read: DaysSum | undefined): string[] {
	const head = `- **Across the machines that said their ${day}:**`;
	if (read === undefined) return [];
	const parked = read.restHours - read.heldHours;
	const share =
		read.restHours > 0
			? ` (${Math.round((parked / read.restHours) * 100)}% parked)`
			: "";
	const woken =
		read.parked.actMedianMs === null || read.parked.firstMedian === null
			? `${read.parked.wakes} wakes from a park, none begun by a message meant for the cell`
			: `${read.parked.wakes} wakes from a park; of those a message meant for the cell began, at most ${SAMPLES_MOST} a machine are carried, and those ${read.parked.meant} took a median of ${(read.parked.actMedianMs / 1000).toFixed(1)} seconds to the cell's first act, the first call a median of ${dollars(read.parked.firstMedian)}`;
	return [
		`${head} ${read.machines.length} of them, ${read.cells} cells, ${dollars(read.cost)} of model calls. At rest ${read.restHours.toFixed(1)} cell-hours, ${read.heldHours.toFixed(1)} of them holding a process${share}. ${read.wakes} wakes: ${read.cold.wakes} cold for ${dollars(read.cold.cost)}; ${read.nothing.wakes} runs called no tool, for ${dollars(read.nothing.cost)}, and ${read.waited.wakes} only set a wait again, for ${dollars(read.waited.cost)}; ${read.notMeant.wakes} not meant for the cell, for ${dollars(read.notMeant.cost)}; ${woken}. The machines: ${read.machines.join(", ")}.`,
	];
}
