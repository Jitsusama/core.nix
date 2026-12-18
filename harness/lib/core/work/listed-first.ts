/**
 * The list a sweep's pass keeps of what it would take, each with when
 * a pass first listed it, so nothing goes by the pass that first saw
 * it.
 *
 * A pass nobody watches that takes a tree the moment it reads as
 * nobody's leaves no time to read what it is about to do: so each such
 * pass writes down what it would take before it takes anything, says
 * it in its unit's journal, and takes only what a pass a day or more
 * earlier listed ({@link LISTED_FIRST_MS}), judged afresh then. The
 * pass over the trees of hyphae nobody will come back to keeps one
 * (`extensions/quest-workflow/sessions/trees/ended-trees-swept.ts`), and the
 * pass over the trees a carry brought another (`carried-swept.ts`),
 * each in a file of its own in the work state folder.
 *
 * A list that won't read is no list: each tree is listed anew and
 * waits its day again. One that can't be written is said, and its pass
 * takes nothing.
 */

import { readFileSync } from "node:fs";
import { writeWhole } from "../../internal/write-whole.ts";

/**
 * How long a tree stands, from the pass that first lists it as one it
 * would release, before a pass releases it.
 */
export const LISTED_FIRST_MS = 24 * 60 * 60 * 1000;

/** The trees an earlier pass listed, each with when it first was; none where unread. */
export function listedBefore(file: string): Map<string, number> {
	try {
		const read: unknown = JSON.parse(readFileSync(file, "utf8"));
		if (typeof read !== "object" || read === null) return new Map();
		return new Map(
			Object.entries(read).filter(
				(one): one is [string, number] => typeof one[1] === "number",
			),
		);
	} catch {
		// No list yet, or one that won't read: each tree is listed anew
		// and waits its day again, which keeps it.
		return new Map();
	}
}

/** Keep `listed` at `file`, whole or not at all; why it wasn't, or nothing. */
export function keepListed(
	file: string,
	listed: ReadonlyMap<string, number>,
): string | undefined {
	try {
		writeWhole(file, `${JSON.stringify(Object.fromEntries(listed))}\n`);
		return undefined;
	} catch (error) {
		return error instanceof Error ? error.message : String(error);
	}
}

/**
 * Whether `path`, in `listed`, was first listed a day or more before
 * `now`. Said this way round so a clock set back, or a time that is no
 * number, releases nothing.
 */
export function listedADay(
	listed: ReadonlyMap<string, number>,
	path: string,
	now: number,
): boolean {
	return now - (listed.get(path) ?? now) >= LISTED_FIRST_MS;
}
