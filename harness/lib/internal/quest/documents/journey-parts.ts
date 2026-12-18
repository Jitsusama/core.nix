/**
 * A machine's Journey of one day, kept in parts: the day's first file,
 * `2026-12-04-from-osprey.md`, and each later part with a dot and its
 * number after the day, `2026-12-04.2-from-osprey.md`, counting from 2.
 *
 * Every entry writes its file whole, and mycelium sends and lays a
 * changed file whole on each machine a hypha is shared with. A busy
 * hypha's day grew to hundreds of kilobytes, so an entry of one
 * kilobyte laid all of them: on the machine every worker shares
 * through, 108 entries in ten minutes laid 8,451,593 bytes to add
 * 123,383. So a part is closed once the next entry would take it past
 * a size, and that entry begins the next part. An entry then lays at
 * most that size, whatever the day holds.
 *
 * A closed part is never written again: only the day's last part is
 * open, and only this machine writes any of them. The day stays the
 * first ten characters of the name and the machine stays whole after
 * `-from-`, where every reader of a day file's name looks for them,
 * and mycelium's node reads a part as that machine's journal of the
 * day by the same shape (`src/share/journey.rs`). A `.1`, a zero
 * first, or anything but digits after the dot names no part: one part
 * has one name, and such a file is an attachment like any other.
 */

import { readdirSync } from "node:fs";
import { JOURNEY_DAY_FILE_NAME } from "../../../core/internal/quest/record.ts";

/**
 * The most bytes a part holds before the next entry begins another.
 * Each part is a file for good on every machine that holds the hypha,
 * and half the size would lay less at twice the files: of those ten
 * minutes' 8.45 MB, parts of 16 KiB would have laid 0.73 MB, of
 * 32 KiB 1.34 MB and of 64 KiB 2.23 MB.
 */
export const JOURNEY_PART_BYTES = 32 * 1024;

/** The part a day's first file is, which its name leaves unsaid. */
export const FIRST_PART = "1";

/** What a Journey day file's name says. */
export interface JourneyDayFile {
	/** The day, as `YYYY-MM-DD`. */
	readonly day: string;
	/** Which part of the day, in digits: `1` for the day's first file. */
	readonly part: string;
	/** The machine whose sessions write it, as its files carry it. */
	readonly machine: string;
}

/** What a name in the Journey's folder says, or undefined for no day file's. */
export function journeyDayFileOf(name: string): JourneyDayFile | undefined {
	const named = JOURNEY_DAY_FILE_NAME.exec(name);
	if (!named) return undefined;
	const [, day = "", part = FIRST_PART, machine = ""] = named;
	return { day, part, machine };
}

/**
 * The name of one part of a machine's Journey of a day. `machine` is
 * given as its files carry it.
 */
export function journeyDayFileName(
	machine: string,
	day: string,
	part: string = FIRST_PART,
): string {
	const numbered = part === FIRST_PART ? "" : `.${part}`;
	return `${day}${numbered}-from-${machine}.md`;
}

/** The part after `part`, in digits, however many it has. */
export function partAfter(part: string): string {
	return (BigInt(part) + 1n).toString();
}

/** Orders two parts, each in digits, as the numbers they say. */
function byNumber(one: string, other: string): number {
	if (one.length !== other.length) return one.length - other.length;
	if (one === other) return 0;
	return one < other ? -1 : 1;
}

/**
 * What orders a name among the Journey's files: a day file's by its
 * day, its machine and then its part as a number, so part 10 follows
 * part 9; any other name by itself.
 */
function orderOf(name: string): string {
	const file = journeyDayFileOf(name);
	if (!file) return `${name}/`;
	const digits = String(file.part.length).padStart(4, "0");
	return `${journeyDayFileName(file.machine, file.day)}/${digits}${file.part}`;
}

/**
 * Orders the names of a Journey's files newest first: the later day,
 * and of one day and machine the later part, ahead. Names were ordered
 * as text while a day was one file; as text, part 10 sorts before part
 * 2, and an entry of the same minute in each would read out of order.
 */
export function newestJourneyFileFirst(one: string, other: string): number {
	const [first, second] = [orderOf(one), orderOf(other)];
	if (first === second) return 0;
	return first < second ? 1 : -1;
}

/**
 * The part of `machine`'s Journey of `day` that an entry goes into: the
 * last one `folder` holds, or the day's first where it holds none.
 */
export function openJourneyPart(
	folder: string,
	machine: string,
	day: string,
): string {
	let names: string[];
	try {
		names = readdirSync(folder);
	} catch {
		// No folder: nobody has journaled this hypha since the Journey was
		// kept by machine and day, so the day's first file is the one.
		return FIRST_PART;
	}
	const parts = names.flatMap((name) => {
		const file = journeyDayFileOf(name);
		return file?.day === day && file.machine === machine ? [file.part] : [];
	});
	return parts.sort(byNumber).at(-1) ?? FIRST_PART;
}
