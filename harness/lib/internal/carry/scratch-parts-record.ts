/**
 * What this machine remembers of the parts of a scratch it laid.
 *
 * A part is taken away once it is laid (scratch-parts-laid.ts), so
 * the parts themselves can't say how far a laying came: an arrival
 * asked again, after one that ended whole or one that was cut short,
 * would find parts missing and say the scratch never came. So each
 * part laid to its end is written down before it is taken away:
 * which carry's parts they are, how many of them from the first
 * were laid, where the laying then stood (scratch-laid-stands.ts),
 * and each part that was laid and stays here all the same. An
 * arrival of the same carry takes the laying up from there; any
 * other carry's parts, or parts its done file says otherwise,
 * begin a laying of their own.
 *
 * It is kept in this machine's state and not in the scratch: the
 * scratch is a fenced command's to write, and a record there could
 * say a scratch came that never did.
 */

import { createHash } from "node:crypto";
import { mkdirSync, readFileSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import { stateDir } from "../paths.ts";
import { isRecord } from "../record.ts";
import { writeWhole } from "../write-whole.ts";
import type { Stayed } from "./scratch-goes.ts";
import { isStayed, type Stands, standsIn } from "./scratch-laid-stands.ts";
import type { Part } from "./scratch-parts.ts";

/** Where a laying of parts is remembered, and which carry's it is. */
export interface Remembered {
	/** The file it is written in. */
	readonly file: string;
	/** The carry that brought the parts, as its done file names it. */
	readonly carry: string;
}

/** How far a laying of parts came. */
export interface PartsStood {
	/** How many parts, from the first, were laid to their end. */
	readonly next: number;
	/** Where the laying stood after them; nothing before the first. */
	readonly stands?: Stands;
	/** Each part that was laid and stays here all the same, as said. */
	readonly kept: readonly Stayed[];
}

/**
 * The name, in this machine's state, the pass ahead that stands
 * here is kept under (scratch-ahead-laid.ts): a record of it tells
 * a folder the harness laid from one a session made (scratch-bulk.ts).
 */
export const LAID_KEPT = "carry-ahead-laid";

/** How much of a scratch's path its record's folder is told apart by. */
const PRINT_LENGTH = 16;

/**
 * The file a laying of the parts `session` brought from `machine`
 * into the scratch at `scratch` is remembered in: under this
 * machine's state, by the quest the scratch is, told apart from
 * another scratch of that name by a print of its whole path. A
 * record of another kind lies the same way under `kept`, its own
 * name in that state.
 */
export function recordOf(
	scratch: string,
	machine: string,
	session: string,
	kept = "carry-laid",
): string {
	const print = createHash("sha256")
		.update(scratch)
		.digest("hex")
		.slice(0, PRINT_LENGTH);
	const quest = `${basename(scratch)}-${print}`;
	return join(stateDir(kept), quest, machine, `${session}.json`);
}

/** Whether `one` and `other` say the same part. */
const same = (one: Part, other: unknown): boolean =>
	isRecord(other) &&
	other.file === one.file &&
	other.bytes === one.bytes &&
	other.sha256 === one.sha256;

/**
 * How far an earlier laying of `parts` came, as `record` remembers
 * it; nothing laid where none is remembered, or the one that is was
 * of another carry or other parts, or can't be read as one.
 */
export function stoodIn(
	record: Remembered | undefined,
	parts: readonly Part[],
): PartsStood {
	const none = { next: 0, kept: [] };
	if (record === undefined) return none;
	let read: unknown;
	try {
		read = JSON.parse(readFileSync(record.file, "utf8"));
	} catch {
		// None was written, or one that is no record: nothing is remembered.
		return none;
	}
	if (!isRecord(read) || read.carry !== record.carry) return none;
	const { next, kept } = read;
	const of = Array.isArray(read.parts) ? read.parts : [];
	if (
		of.length !== parts.length ||
		!parts.every((one, at) => same(one, of[at]))
	) {
		return none;
	}
	const stands = standsIn(read.stands);
	if (typeof next !== "number" || !Number.isSafeInteger(next)) return none;
	if (next < 1 || next > parts.length || stands === undefined) return none;
	if (!Array.isArray(kept) || !kept.every(isStayed)) return none;
	return { next, stands, kept };
}

/**
 * Writes down in `record` how far the laying of `parts` came, whole
 * and flushed to the disk before it answers: the part it speaks of
 * is taken away next. Nothing where no record is kept.
 */
export function remember(
	record: Remembered | undefined,
	parts: readonly Part[],
	stood: PartsStood,
): void {
	if (record === undefined) return;
	mkdirSync(dirname(record.file), { recursive: true });
	const said = { carry: record.carry, parts, ...stood };
	writeWhole(record.file, `${JSON.stringify(said)}\n`, { durable: true });
}
