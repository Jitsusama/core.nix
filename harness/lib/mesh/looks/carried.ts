/**
 * The mark beside a change that came into this machine's record by a
 * carry, not by a proposal made here.
 *
 * `review_offer` keeps a change from what its host answered. A carry
 * keeps one from what a done file names
 * (../../internal/carry/proposed-along.ts), and a fenced command can
 * write a done file. So an arrival marks each change it newly keeps,
 * with when it arrived, and a reader that would say something of a
 * change to the person asks for the mark first: what merged before it
 * arrived was the machine it left's to say (untold.ts).
 *
 * The mark may also say when the change merged, as the machine left
 * reckoned it. A host that gives no merge time is read here as having
 * merged the change when it was first read merged, which after a
 * carry is a time on this machine, so a landing weeks old would count
 * as today's. The time is taken only where it is no later than the
 * arrival; that a change merged at all stays its host's to say.
 *
 * A mark is written once and never rewritten, and never beside a
 * change this machine kept already. It is written before the change
 * it marks, since a change kept with no mark would be read as one
 * this machine's own tool put up; so a mark may lie beside no change,
 * where the arrival stopped between the two, and a change proposed
 * here later at that address is then read as carried. For the same
 * reason a mark that is there and doesn't read is one of a carry that
 * never arrived: nothing of its change is said here.
 */

import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";
import { isRecord } from "../../internal/record.ts";

/** The version of a mark's shape. */
const CARRIED_VERSION = 1;

/**
 * When a carry arrived whose mark is there and doesn't say: later
 * than any merge, so nothing of its change is said here.
 */
export const NEVER_ARRIVED = Number.MAX_SAFE_INTEGER;

/** What a mark says of the change it lies beside. */
export interface Carried {
	/** When the carry that brought it arrived, in milliseconds. */
	readonly at: number;
	/** When it merged, as the machine left reckoned, where that said. */
	readonly merged?: number;
}

/** The file that marks a change as carried, beside the change's own. */
function carriedFile(file: string): string {
	return file.replace(/\.json$/, ".carried");
}

/** Whether `value` is a time a mark may hold: whole, and not before zero. */
const isTime = (value: unknown): value is number =>
	typeof value === "number" && Number.isSafeInteger(value) && value >= 0;

/**
 * Mark the change `file` keeps as arrived by a carry at `at`, merged
 * at `merged` where that is a time no later than `at`: true where
 * this call wrote the mark, and false where one stands or it couldn't
 * be written. Its record's folder is made where there is none, since
 * the mark goes down before the change.
 */
export function keepCarried(
	file: string,
	at: number,
	merged?: unknown,
): boolean {
	const when = isTime(merged) && merged <= at ? { merged } : {};
	try {
		mkdirSync(dirname(file), { recursive: true });
		writeFileSync(
			carriedFile(file),
			`${JSON.stringify({ v: CARRIED_VERSION, at, ...when })}\n`,
			{ flag: "wx" },
		);
	} catch {
		// One stands already, or the folder can't be written now.
		return false;
	}
	return true;
}

/**
 * The mark beside the change `file` keeps, or nothing where it has
 * none. One that is there and doesn't read, torn or not a mark's own
 * words or no file at all, arrived at {@link NEVER_ARRIVED}. A merge
 * time later than its arrival is left out, as one never written
 * would be.
 */
export function carriedOf(file: string): Carried | undefined {
	let bytes: string;
	try {
		bytes = readFileSync(carriedFile(file), "utf8");
	} catch (error) {
		// Only a mark that isn't there is none: the change was proposed here.
		const missing = (error as NodeJS.ErrnoException).code === "ENOENT";
		return missing ? undefined : { at: NEVER_ARRIVED };
	}
	let parsed: unknown;
	try {
		parsed = JSON.parse(bytes);
	} catch {
		// Torn, as by a stop between its making and its writing.
		return { at: NEVER_ARRIVED };
	}
	if (!isRecord(parsed) || !isTime(parsed.at)) return { at: NEVER_ARRIVED };
	const { at, merged } = parsed;
	return isTime(merged) && merged <= at ? { at, merged } : { at };
}

/**
 * What the net's judge is told of the change `file` keeps (untold.ts's
 * `Known`): when it came by a carry, where it did.
 */
export function cameBy(file: string): { readonly carriedAt?: number } {
	const carried = carriedOf(file);
	return carried === undefined ? {} : { carriedAt: carried.at };
}
