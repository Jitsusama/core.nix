/**
 * The needs a machine's sessions put to the network, kept in one file
 * its node serves as the kind `need`, a record a need.
 *
 * A need is a line in its day's file on the machine that asked it
 * (need-route.ts), which no node holds: a reader on another machine,
 * or one fenced from the folder, can't count the needs put, found and
 * lost, so the count of the swarm's health said of them "the node
 * holds no record of a need". The node serves a file at a fixed path
 * that holds its records in one field, so each need is also kept
 * here, by its id, and the node's row for the kind makes it one a
 * `list` reads.
 *
 * A record keeps how many words the need was read by and never the
 * words, which the day's file keeps for the machine alone. A need
 * sent on past a cell that said it is no work of its own is the same
 * record, with where it went last and who turned it away. Many
 * sessions put needs at once, so each write takes the file's lock,
 * reads what is there, changes one, lets go of what is old and
 * replaces the file whole, as the landings' history does.
 */

import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { withFileLock } from "../core/internal/file-lock.ts";
import { writeWhole } from "../internal/write-whole.ts";
import type { NeedRecord } from "./need-route.ts";

/** The file's name, in the mesh's state folder. */
export const NEEDS_SERVED_FILE = "needs.json";

/**
 * How long a need is served: the day being counted and the one
 * before it, whole, at any hour of the day.
 */
export const NEEDS_SERVED_FOR_MS = 3 * 24 * 60 * 60 * 1000;

/**
 * The most needs served. A day of a busy realm put 257 by noon, 121
 * of them one cell's, so this is ten such days: the file stays under
 * a mebibyte, small enough to read and replace whole at each need.
 */
export const MOST_NEEDS_SERVED = 4000;

/** Why a need went to no cell. */
export type WhyNoFit = "ended" | "stopped" | "unlisted" | "none";

/** The cell a need started: the machine it runs on and the node's hold of it. */
export interface StartServed {
	readonly machine: string;
	readonly held: string;
}

/** A need as the node serves it. */
export interface ServedNeed {
	/** The need's id, the same wherever it goes: the record's key. */
	readonly need: string;
	readonly asker: string;
	/** When it was asked. */
	readonly at: string;
	/** The machine whose session asked it. */
	readonly machine: string;
	/** The cell it went to last, or nothing for a need that found none. */
	readonly fit: string | null;
	/** Why it found none; left out where it found one. */
	readonly why?: WhyNoFit;
	/** How many cells the realm listed when it was routed. */
	readonly cells: number;
	/** How many words it was read by. */
	readonly words: number;
	/** The cells that each said it is no work of theirs, first to last. */
	readonly not_mine?: readonly string[];
	/** Set where it went to the cell one of those named as holding it. */
	readonly named?: true;
	/** `worker` where a worker machine's node listed the cells for it. */
	readonly door?: "worker";
	/** The cell started for it, where one was. */
	readonly started?: StartServed;
}

/** The file as it is written. */
interface Served {
	readonly v: 1;
	readonly needs: readonly ServedNeed[];
}

/** Why `record` found no cell, by what its routing left on it. */
function whyNoFit(record: NeedRecord): WhyNoFit {
	if (record.unlisted === true) return "unlisted";
	if (record.stopped !== undefined && record.stopped.length > 0) {
		return "stopped";
	}
	if (record.ended !== undefined && record.ended.length > 0) return "ended";
	return "none";
}

/**
 * `record` as the node serves it, asked on `machine`. `before` is the
 * record already kept of the same need, whose time of asking and
 * whose start stand: a need sent on is routed again later, and is
 * still the one asked then.
 */
function servedOf(
	record: NeedRecord,
	machine: string,
	before: ServedNeed | undefined,
): ServedNeed {
	return {
		need: record.need,
		asker: record.asker,
		at: before?.at ?? new Date(record.at).toISOString(),
		machine,
		fit: record.fit,
		...(record.fit === null ? { why: whyNoFit(record) } : {}),
		cells: record.cells,
		words: record.words.length,
		...(record.notMine !== undefined && record.notMine.length > 0
			? { not_mine: record.notMine }
			: {}),
		...(record.named === true ? { named: true as const } : {}),
		...(record.door !== undefined ? { door: record.door } : {}),
		...(before?.started !== undefined ? { started: before.started } : {}),
	};
}

/** Whether a value reads as a served need. */
function isServed(value: unknown): value is ServedNeed {
	if (typeof value !== "object" || value === null) return false;
	return (
		"need" in value &&
		typeof value.need === "string" &&
		"asker" in value &&
		typeof value.asker === "string" &&
		"at" in value &&
		typeof value.at === "string" &&
		!Number.isNaN(Date.parse(value.at))
	);
}

/** What the file holds, or nothing where it is missing or can't be read. */
async function readServed(path: string): Promise<ServedNeed[]> {
	try {
		const value: unknown = JSON.parse(await readFile(path, "utf8"));
		if (typeof value !== "object" || value === null) return [];
		if (!("needs" in value) || !Array.isArray(value.needs)) return [];
		return value.needs.filter(isServed);
	} catch {
		// No file yet, or one that isn't JSON: it starts again from this
		// need, and the day's own file still holds every line.
		return [];
	}
}

/** The needs still served at `now`, newest first, no more than the most. */
function servedAt(needs: readonly ServedNeed[], now: number): ServedNeed[] {
	return needs
		.filter((one) => now - Date.parse(one.at) < NEEDS_SERVED_FOR_MS)
		.sort((a, b) => Date.parse(b.at) - Date.parse(a.at))
		.slice(0, MOST_NEEDS_SERVED);
}

/** Change the file in `dir` under its lock, let go of what is old. */
async function changeServed(
	dir: string,
	change: (needs: ServedNeed[]) => ServedNeed[],
	now: number,
): Promise<void> {
	const path = join(dir, NEEDS_SERVED_FILE);
	await withFileLock(path, async () => {
		const served: Served = {
			v: 1,
			needs: servedAt(change(await readServed(path)), now),
		};
		writeWhole(path, `${JSON.stringify(served)}\n`);
	});
}

/**
 * Keeps `record`, a need asked on `machine`, in the file the node
 * serves from `dir`, in place of any record of the same need.
 */
export async function serveNeed(
	dir: string,
	record: NeedRecord,
	machine: string,
	now: number = Date.now(),
): Promise<void> {
	await changeServed(
		dir,
		(needs) => [
			servedOf(
				record,
				machine,
				needs.find((one) => one.need === record.need),
			),
			...needs.filter((one) => one.need !== record.need),
		],
		now,
	);
}

/**
 * Names the cell started for `need` on its record in `dir`. A start
 * said of a need no record is kept of changes nothing: the day's file
 * of starts holds it, and a record made of a start alone would say a
 * need was asked that this file never saw routed.
 */
export async function serveNeedStart(
	dir: string,
	need: string,
	started: StartServed,
	now: number = Date.now(),
): Promise<void> {
	await changeServed(
		dir,
		(needs) =>
			needs.map((one) => (one.need === need ? { ...one, started } : one)),
		now,
	);
}
