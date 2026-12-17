/**
 * How a change's standing is read out of what a file keeps of it, and
 * each part of one out of whatever said it: a time, a branch's name, a
 * title, a commit's id.
 *
 * A standing is kept beside its change (own-landed.ts) and, since a
 * quest's sessions run on more than one machine, is also what another
 * machine's file beside the quest's record says of a change
 * (`lib/internal/carry/shared-changes.ts`). Both are text a reader
 * can't trust the shape of, so both are read here by one rule: a part
 * that isn't what it should be is left out, and a standing with no
 * state or no time of reading is none at all.
 */

import { isRecord } from "../../internal/record.ts";
import { handedLine } from "../../internal/session/handed-landing.ts";
import { movesKept } from "./grounds.ts";
import type { Stands } from "./own-landed.ts";
import { saidAfar, type WrittenBy, writtenByIn } from "./written-by.ts";

/** A commit id as a host writes one, whole. */
const COMMIT = /^[0-9a-f]{7,64}$/;

/** The most characters of a change's title that are kept. */
const MOST_TITLE = 200;

/** A time as kept: a number a date holds. */
export function time(value: unknown): number | undefined {
	return typeof value === "number" && Number.isFinite(value)
		? value
		: undefined;
}

/** A branch's name as kept, or none. */
export function branch(value: unknown): string | undefined {
	return typeof value === "string" && value.trim() !== ""
		? value.trim()
		: undefined;
}

/** A change's title as kept: one line, cut, or none. */
export function titled(value: unknown): string | undefined {
	if (typeof value !== "string") return undefined;
	const line = value.replace(/\s+/g, " ").trim();
	return line === "" ? undefined : line.slice(0, MOST_TITLE);
}

/** A commit's id as kept, or none where it isn't one. */
export function commitId(value: unknown): string | undefined {
	if (typeof value !== "string") return undefined;
	const id = value.trim().toLowerCase();
	return COMMIT.test(id) ? id : undefined;
}

/** What is kept of the commit a change merged as, and of what it is called. */
export type LandedAs = WrittenBy &
	Pick<
		Stands,
		"title" | "commit" | "mergeCommit" | "byTool" | "byLoop" | "mergeRead"
	>;

/** The title and the merge among what a file keeps. */
function landedAsIn(parsed: Record<string, unknown>): LandedAs {
	const title = titled(parsed.title);
	const commit = commitId(parsed.commit);
	return {
		...(title === undefined ? {} : { title }),
		...writtenByIn(parsed),
		...(commit === undefined ? {} : { commit }),
		...(parsed.mergeCommit === true ? { mergeCommit: true } : {}),
		...(parsed.byTool === true ? { byTool: true } : {}),
		...(isRecord(parsed.byLoop) ? { byLoop: handedLine(parsed.byLoop) } : {}),
		...(parsed.mergeRead === true ? { mergeRead: true } : {}),
	};
}

/** The standing among what a file keeps, or none where it holds none whole. */
export function standsIn(parsed: Record<string, unknown>): Stands | undefined {
	const { state } = parsed;
	const readAt = time(parsed.readAt);
	if (state !== "open" && state !== "merged" && state !== "closed") {
		return undefined;
	}
	if (readAt === undefined) return undefined;
	const mergedAt = time(parsed.mergedAt);
	const base = branch(parsed.base);
	const head = branch(parsed.head);
	const moves = movesKept(parsed.moves);
	return {
		state,
		readAt,
		...(moves === undefined ? {} : { moves }),
		...(mergedAt === undefined ? {} : { mergedAt }),
		...(typeof parsed.onTrunk === "boolean" ? { onTrunk: parsed.onTrunk } : {}),
		...(base === undefined ? {} : { base }),
		...(head === undefined ? {} : { head }),
		...landedAsIn(parsed),
	};
}

/**
 * The standing `value` says, as a file beside a change keeps one, or
 * none where it holds none whole: for a reader of what another machine
 * wrote of a change. Whether the change is the account's own that was
 * signed in there is that machine's to know, and a file's word of it
 * is taken by nobody here (written-by.ts).
 */
export function standsSaid(value: unknown): Stands | undefined {
	const stands = isRecord(value) ? standsIn(value) : undefined;
	return stands === undefined ? undefined : saidAfar(stands);
}
