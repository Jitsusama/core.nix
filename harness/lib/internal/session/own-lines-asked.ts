/**
 * How many lines the person typed between two times that ask a cell
 * what it is for, what it is called or whether it still has a purpose,
 * read from the record of their lines (own-lines.ts) with no word of
 * any line given back.
 *
 * Joel, 17 November 2026: «every one of these individual cells have a
 * purpose. They basically have a vision statement.» In December he
 * typed about thirty lines asking a cell for it: «give yourself a
 * better quest title», «is this the cell looking at …?», «does this
 * cell fulfill any purpose anymore?». Each is a cell's record failing
 * to say what the cell is for, so the count of them a day is how far
 * that record is from answering, and it falls to none as it does.
 *
 * A line is judged by fixed shapes ({@link asksWhatFor}), which nobody
 * checks against every line: one that reminds a cell of its mission
 * counts as one that asks it, and a question put in other words is
 * missed. Only a line typed at a window or said from the launcher is
 * read; a look's answer, a skill's name and a prompt a session was
 * started with are a session's or a program's words.
 */

import { join } from "node:path";
import { isSessionId } from "../../core/session/roster.ts";
import { isRecord } from "../record.ts";
import { dayFiles, linesOf } from "./own-lines-count.ts";

/** What the record holds of such lines in a span, with no words. */
export interface AskedCounted {
	/** Lines that ask a cell what it is for, its name or whether it still has a purpose. */
	readonly asked: number;
	/** How many sessions were asked so. */
	readonly askedOf: number;
	/** Every line typed or said from the launcher in the span, asking or not. */
	readonly said: number;
	/** How many day files of the record were read for the span. */
	readonly files: number;
}

/** A purpose, by the words he uses for one. */
const PURPOSE = "(?:purpose|mission|mandate|role)";

/** The cell a line is typed to, as he names it. */
const CELL = "(?:cell|quest|session)";

/** Up to `most` words between two others. */
const within = (most: number) => String.raw`(?:\W+\w+){0,${most}}?\W+`;

/** The shapes of a line that asks after the purpose of the cell it is typed to. */
const ASKS: readonly RegExp[] = [
	// «what is your purpose», «this cell and its purpose», «your actual purpose».
	new RegExp(
		String.raw`\b(?:your|this ${CELL}(?:'s)?|its|${CELL} and its)\b${within(3)}${PURPOSE}\b`,
		"iu",
	),
	// «the purpose of this cell», «your role is as a cell».
	new RegExp(
		String.raw`\b${PURPOSE}\b${within(2)}(?:of|for|as)\W+(?:this|your|a)\W+${CELL}\b`,
		"iu",
	),
	// «it's why you exist».
	new RegExp(
		String.raw`\bwhy (?:do |does )?(?:you|this ${CELL}) exists?\b`,
		"iu",
	),
	// «do we actually have anything left for this cell».
	new RegExp(
		String.raw`\banything left\b${within(3)}(?:for|regarding|on|in)\W+(?:this|your)\W+${CELL}\b`,
		"iu",
	),
	// «is this the cell looking at …?», «which cell is this».
	new RegExp(String.raw`\bis this the (?:${CELL}|one)\b`, "iu"),
	new RegExp(
		String.raw`\b(?:which|what) ${CELL} (?:is this|are you|am i)\b`,
		"iu",
	),
	new RegExp(
		String.raw`\bwhat (?:is|are) (?:this ${CELL}|you) (?:for|here for|meant to|supposed to)\b`,
		"iu",
	),
];

/** A better name asked for: «a better quest title», «a good title». */
const NAMED_BETTER = new RegExp(
	String.raw`\b(?:better|good|proper|clearer|real)\s+(?:${CELL}\s+)?(?:title|name)\b`,
	"iu",
);

/** Whose name: the cell's, and not a change's or a page's. */
const OF_A_CELL = new RegExp(String.raw`\b(?:${CELL}|yourself)\b`, "iu");

/**
 * Whether `words` ask the cell they are typed to what it is for, what
 * it is called or whether it still has a purpose, by the fixed shapes
 * above.
 */
export function asksWhatFor(words: string): boolean {
	return (
		ASKS.some((shape) => shape.test(words)) ||
		(NAMED_BETTER.test(words) && OF_A_CELL.test(words))
	);
}

/** A day, the most a person's zone puts a line's file off its UTC day. */
const DAY_MS = 24 * 60 * 60 * 1000;

/** The UTC day of `at`, as a file is named. */
const dayOf = (at: number) => new Date(at).toISOString().slice(0, 10);

/** How a line came that the person typed or said themselves. */
const THEIR_OWN: ReadonlySet<unknown> = new Set(["typed", "outside"]);

/** A line of the record the person typed or said, or nothing where it is none. */
function ownOf(
	line: string,
): { at: number; session: string; words: string } | undefined {
	let said: unknown;
	try {
		said = JSON.parse(line);
	} catch {
		return undefined;
	}
	if (!isRecord(said) || !THEIR_OWN.has(said.how)) return undefined;
	const { session, words } = said;
	const at = typeof said.at === "string" ? Date.parse(said.at) : Number.NaN;
	if (
		Number.isNaN(at) ||
		typeof session !== "string" ||
		!isSessionId(session)
	) {
		return undefined;
	}
	return typeof words === "string" ? { at, session, words } : undefined;
}

/**
 * Count the lines of the record in `folder` typed or said from `from`
 * up to and including `to`, both in milliseconds since the epoch, and
 * those of them that ask a cell what it is for. Never throws: a
 * folder that is missing, and a file that can't be read, count as no
 * line, and `files` says how many were read.
 */
export function countAsked(
	folder: string,
	from: number,
	to: number,
): AskedCounted {
	const found = dayFiles(folder);
	// A file is named for the person's day, at most a day off UTC's.
	const since = dayOf(from - DAY_MS);
	const until = dayOf(to + DAY_MS);
	const asked = new Set<string>();
	let lines = 0;
	let said = 0;
	let files = 0;
	for (const { day, name } of typeof found === "string" ? [] : found) {
		if (day < since || day > until) continue;
		const read = linesOf(join(folder, name));
		if (typeof read === "string") continue;
		files += 1;
		for (const line of read) {
			const own = ownOf(line);
			if (own === undefined || own.at < from || own.at > to) continue;
			said += 1;
			if (!asksWhatFor(own.words)) continue;
			lines += 1;
			asked.add(own.session);
		}
	}
	return { asked: lines, askedOf: asked.size, said, files };
}
