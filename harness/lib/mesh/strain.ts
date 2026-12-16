/**
 * A cell's own overload read as a strain: a need of the mycelium's own
 * that no cell said, counted where it is and kept as a record.
 *
 * On 16 December Joel: «receptors should be feeding the system, cells
 * should be auto-splitting. specialized cells should appear out of
 * need without me telling it.» And of what must not hold it up: «I
 * really don't want to have to rely on dedicated cells that the system
 * maintains keeping the system in check either.» The day before, one
 * cell was sent 212 messages an hour, the five busiest carried 74% of
 * 37,618, and nothing but the person said so. So no cell watches for
 * it: each cell's own harness counts what is put to it by address as
 * it hears it, and one put more than {@link OVERLOADED_FROM} in an
 * hour, and {@link OVERLOADED_TIMES} times what the median cell was,
 * stands overloaded. Its harness then puts one need a UTC day, with no
 * turn of its model, about what the cell itself works on and past
 * itself, so a cell of its own web takes it or one is started beside
 * it (extensions/mesh-workflow/tools/strain-need.ts).
 *
 * The bars are the ones core's strain-reader holds a machine's cells
 * to (modules/mycelium/readers/strain-reader, `overloaded.rs`), and
 * the lines kept here are its record's, so one measure reads both: the
 * two change together. The reader is a machine's own count, where a
 * machine runs it; this is the cell's, wherever a session runs.
 *
 * The need's words are fixed sentences that only an address and two
 * counts fill: no model writes them and nothing a stranger wrote goes
 * in, since the harness sends them in the cell's name.
 */

import { appendFile, mkdir, readFile } from "node:fs/promises";
import { join } from "node:path";
import { isRecord } from "../internal/record.ts";
import { isAddress } from "./address.ts";
import { type Message, PUT_TO_MOST } from "./message.ts";

/**
 * Messages put to a cell by address in an hour from which it may stand
 * overloaded: four times the fifteen an hour the web's design aims the
 * busiest cell under.
 */
export const OVERLOADED_FROM = 60;

/**
 * How many times the median cell's count a cell must also be put, so
 * a loud realm's ordinary cell is no strain.
 */
export const OVERLOADED_TIMES = 4;

/** How far back what a cell was put is counted. */
export const HEARD_WINDOW_MS = 60 * 60_000;

/** A day, in milliseconds. */
const DAY_MS = 24 * 60 * 60_000;

/** The most letters a reason is kept in. */
const MOST_WHY = 240;

/** The strain an overloaded cell is kept and known again by. */
export function overloadedKey(address: string): string {
	return `strain/overloaded/${address}`;
}

/**
 * How many of `messages` were put to each cell by address: a message
 * counts once for each address it names, and a group counts for
 * nobody, since what goes to a group is no one cell's to answer. Nor
 * does a message naming more than {@link PUT_TO_MOST} addresses, which
 * is a broadcast spelled out (message.ts): on 16 December one notice
 * named 52 cells, and would have added one to each.
 */
export function heardBy(
	messages: readonly Pick<Message, "to">[],
): Map<string, number> {
	const by = new Map<string, number>();
	for (const message of messages) {
		const homes = message.to.filter((group) => group.startsWith("@"));
		if (homes.length > PUT_TO_MOST) continue;
		const named = new Set(
			homes.map((group) => group.slice(1)).filter(isAddress),
		);
		for (const address of named) by.set(address, (by.get(address) ?? 0) + 1);
	}
	return by;
}

/**
 * What the median cell was put, of the cells put anything: the upper
 * middle one, and one where none was, so the bar's times never
 * multiply nothing. A cell is judged against the others, so its own
 * count is left out of `by` before this is asked.
 */
export function medianHeard(by: ReadonlyMap<string, number>): number {
	const counts = [...by.values()].filter((count) => count > 0);
	counts.sort((a, b) => a - b);
	return Math.max(1, counts[Math.floor(counts.length / 2)] ?? 1);
}

/** Whether a cell put `heard` in the hour newly stands overloaded. */
export function standsOverloaded(heard: number, median: number): boolean {
	return (
		heard >= OVERLOADED_FROM && heard >= OVERLOADED_TIMES * Math.max(median, 1)
	);
}

/**
 * Whether a cell that stood overloaded has eased: under half the
 * floor, so one hovering at the bar is not eased and stood again each
 * minute.
 */
export function easedFrom(heard: number): boolean {
	return heard * 2 < OVERLOADED_FROM;
}

/** An overloaded cell, as its need says it. */
export interface Overloaded {
	/** The address the cell signs with. */
	readonly cell: string;
	/** What it was put by address in the last hour. */
	readonly heard: number;
	/** What the median cell was put in it. */
	readonly median: number;
}

/**
 * What the need of an overloaded cell says to the cell it reaches, or
 * to one started for it: the counts, that it is an offer, what taking
 * it up is, and that no answer is wanted.
 */
export function overloadSaid(strain: Overloaded): string {
	const { cell, heard, median } = strain;
	return [
		`A strain of the mycelium's own, put by ${cell}'s harness with no turn of its model and nobody's word: ${cell} was sent ${heard} messages by address in the last hour, where the median cell was sent ${median}.`,
		`It reached you because you work on some of what ${cell} works on. It is an offer and orders nothing.`,
		`Where what is put to ${cell} is work you can do, take it up as your own and say so to those who ask it; where a part of its work wants a cell of its own, start one.`,
		`Send ${cell} nothing that only says you read this: it is not helped by one more message. If none of it is your work, say so with notMine and the need goes on by itself.`,
	].join(" ");
}

/** A move of a strain, as one line of the record says it. */
export interface StrainLine {
	/** When, as a UTC time with seconds and a «Z». */
	readonly at: string;
	/** The strain, as {@link overloadedKey} names it. */
	readonly strain: string;
	/**
	 * `stands` as it is first read, `needed` once its need is put or a
	 * cell is started for it, `unneeded` where a try put none, `eased`
	 * once it no longer stands.
	 */
	readonly moved: "stands" | "needed" | "unneeded" | "eased";
	readonly heard?: number;
	readonly median?: number;
	/** The need's id, as its line among the day's needs has it. */
	readonly need?: string;
	/** The cell the need was sent to. */
	readonly took?: string;
	/** The lane started for it, as `HELD@MACHINE`. */
	readonly started?: string;
	/** How long it stood, in seconds. */
	readonly stood?: number;
	readonly why?: string;
}

/** `at`, in milliseconds, as a record says a time. */
export function strainTime(at: number): string {
	return new Date(at).toISOString().replace(/\.\d{3}Z$/u, "Z");
}

/** A reason as a line keeps it: one line, cut to its length. */
export function strainWhy(why: string): string {
	return why.replace(/\s+/gu, " ").trim().slice(0, MOST_WHY);
}

/** The day's file of strains in `dir`, by the UTC day of `at`. */
export function strainFile(dir: string, at: number): string {
	const day = new Date(at).toISOString().slice(0, 10);
	return join(dir, "strain", `${day}.jsonl`);
}

/**
 * Adds a line to the file of the UTC day of `at`. A line is far under
 * what one append writes whole, so sessions keeping lines at once
 * never interleave.
 */
export async function keepStrain(
	dir: string,
	at: number,
	line: StrainLine,
): Promise<void> {
	await mkdir(join(dir, "strain"), { recursive: true });
	await appendFile(strainFile(dir, at), `${JSON.stringify(line)}\n`);
}

/**
 * The lines kept in `dir` for the UTC day of `at` and the day before,
 * oldest first as they were written; none for a day with no file. A
 * torn or foreign line is passed over, and a file that is there and
 * can't be read throws, so a strain is never put twice for a record
 * nobody could read.
 */
export async function strainsKept(
	dir: string,
	at: number,
): Promise<StrainLine[]> {
	const lines: StrainLine[] = [];
	for (const file of [strainFile(dir, at - DAY_MS), strainFile(dir, at)]) {
		let said: string;
		try {
			said = await readFile(file, "utf8");
		} catch (error) {
			// No line kept that day.
			if (isRecord(error) && error.code === "ENOENT") continue;
			throw error;
		}
		for (const line of said.split("\n")) {
			const kept = lineOf(line);
			if (kept !== undefined) lines.push(kept);
		}
	}
	return lines;
}

/** The moves a line may say. */
const MOVES: readonly string[] = ["stands", "needed", "unneeded", "eased"];

/** A kept line, or nothing for one this reader can't use. */
function lineOf(line: string): StrainLine | undefined {
	if (line.trim() === "") return undefined;
	let kept: unknown;
	try {
		kept = JSON.parse(line);
	} catch {
		// A torn or foreign line says nothing of any strain.
		return undefined;
	}
	if (!isRecord(kept)) return undefined;
	const { at, strain, moved } = kept;
	if (
		typeof at !== "string" ||
		Number.isNaN(Date.parse(at)) ||
		typeof strain !== "string" ||
		typeof moved !== "string" ||
		!MOVES.includes(moved)
	) {
		return undefined;
	}
	return kept as unknown as StrainLine;
}

/** Where a strain stands by its record. */
export interface Stood {
	/** When it last stood and has not eased since, in milliseconds. */
	readonly since?: number;
	/** The tries since then that put no need. */
	readonly tried?: number;
	/** Whether a need was put for it in the UTC day of the asking. */
	readonly neededToday: boolean;
}

/**
 * Where the strain `key` stands at `now` by `lines`, oldest first: it
 * stands from its last `stands` line until an `eased` one, and a need
 * put for it counts for the UTC day it was put in.
 */
export function standsIn(
	lines: readonly StrainLine[],
	key: string,
	now: number,
): Stood {
	const today = new Date(now).toISOString().slice(0, 10);
	let since: number | undefined;
	let tried = 0;
	let neededToday = false;
	for (const line of lines) {
		if (line.strain !== key) continue;
		if (line.moved === "stands") {
			since = Date.parse(line.at);
			tried = 0;
		} else if (line.moved === "eased") {
			since = undefined;
		} else if (line.moved === "unneeded") {
			tried += 1;
		} else if (line.at.startsWith(today)) {
			neededToday = true;
		}
	}
	return since === undefined ? { neededToday } : { since, tried, neededToday };
}
