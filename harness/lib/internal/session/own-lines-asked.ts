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
 * missed. The shapes name the cell the line is typed to («your»,
 * «this cell»), since a line about a module's role or a change's
 * title is work and no ask. Only a line typed at a window or said
 * from the launcher is read, the launcher's without the frame the
 * harness put round it, which says «this session» of every one; a
 * look's answer, a skill's name and a prompt a session was started
 * with are a session's or a program's words.
 *
 * A file of the record that can't be read is counted as passed over
 * and never as holding no line: none is what the count aims at, so a
 * failed read must not read as one.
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
	/** How many could not be read, a folder that can't be listed as one. */
	readonly passedOver: number;
}

/** A purpose, by the words he uses for one. */
const PURPOSE = "(?:purpose|mission|mandate|role)";

/** The cell a line is typed to, as he names it. */
const CELL = "(?:cell|quest|session)";

/** Up to `most` words between two others. */
const within = (most: number) => String.raw`(?:\W+\w+){0,${most}}?\W+`;

/** What a file of the record is, which is no cell: «the session log». */
const NO_CELL = "(?:log|file|id|folder|record|token|cookie|tool)";

/** The shapes of a line that asks after the purpose of the cell it is typed to. */
const ASKS: readonly RegExp[] = [
	// «what is your purpose», «this cell and its purpose», «your actual
	// purpose»; never «on purpose» or «general-purpose».
	new RegExp(
		String.raw`\b(?:your|this ${CELL}(?:'s)?|${CELL} and its)\b${within(3)}(?<!\bon\W+)(?<!-)${PURPOSE}\b`,
		"iu",
	),
	// «the purpose of this cell».
	new RegExp(
		String.raw`\b${PURPOSE}\b${within(2)}(?:of|for|as)\W+(?:this|your)\W+${CELL}\b(?!\W+${NO_CELL}\b)`,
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
	// «any more work … this cell's hypha»: whether it still has one,
	// typed to a resting cell on 17 December and counted by no shape.
	new RegExp(
		String.raw`\b(?:any|no) more work\b${within(8)}(?:this|your)\W+${CELL}\b(?!\W+${NO_CELL}\b)`,
		"iu",
	),
	// «is this the cell looking at …?», «which cell is this».
	new RegExp(String.raw`\bis this the ${CELL}\b(?!\W+${NO_CELL}\b)`, "iu"),
	new RegExp(
		String.raw`\b(?:which|what) ${CELL} (?:is this|are you|am i)\b`,
		"iu",
	),
	new RegExp(
		String.raw`\bwhat (?:is|are) (?:this ${CELL}|you) (?:for|here for|meant to|supposed to)\b`,
		"iu",
	),
];

/** A name that is better than the one it has. */
const BETTER = "(?:better|good|proper|clearer|real)";

/** The cell itself, as a line asking for its name says it. */
const ITSELF = String.raw`(?:yourself|(?:this|your)\W+${CELL})`;

/**
 * A better name asked for the cell, and not for a change or a page:
 * the cell is named in the name's own phrase or within a few words
 * of it.
 */
const NAMED_BETTER: readonly RegExp[] = [
	// «a better quest title».
	new RegExp(String.raw`\b${BETTER}\s+${CELL}\s+(?:title|name)\b`, "iu"),
	// «give yourself a better title», «give this cell a good name».
	new RegExp(
		String.raw`\b${ITSELF}\b${within(4)}${BETTER}\s+(?:title|name)\b`,
		"iu",
	),
	// «a better title for this cell».
	new RegExp(
		String.raw`\b${BETTER}\s+(?:title|name)\b${within(2)}${ITSELF}\b`,
		"iu",
	),
];

/**
 * Whether `words` ask the cell they are typed to what it is for, what
 * it is called or whether it still has a purpose, by the fixed shapes
 * above.
 */
export function asksWhatFor(words: string): boolean {
	return [...ASKS, ...NAMED_BETTER].some((shape) => shape.test(words));
}

/** A day, the most a person's zone puts a line's file off its UTC day. */
const DAY_MS = 24 * 60 * 60 * 1000;

/** The last day a file's name can say in four digits of a year. */
const LAST_DAY_MS = Date.UTC(9999, 11, 31);

/**
 * The UTC day of `at`, as a file is named, held between the epoch and
 * the last day a name can say, so a time past either still names one.
 */
const dayOf = (at: number) =>
	new Date(Math.max(0, Math.min(LAST_DAY_MS, at))).toISOString().slice(0, 10);

/**
 * What the person said in a line from the launcher: what follows the
 * frame the harness put round it (extensions/mesh-workflow/steer.ts),
 * which holds no bracket of its own. A line with no frame is theirs
 * whole.
 */
function unframed(words: string): string {
	const closes = words.startsWith("[") ? words.indexOf("]") : -1;
	return closes === -1 ? words : words.slice(closes + 1);
}

/** How a line came that the person typed or said themselves. */
const THEIR_OWN: ReadonlySet<unknown> = new Set(["typed", "outside"]);

/** A line the person typed or said, as the record keeps it. */
export interface TheirOwn {
	readonly at: number;
	readonly session: string;
	/** The quest its session had loaded, where it had one. */
	readonly quest?: string;
	/** Their words, without the frame the launcher put round them. */
	readonly words: string;
}

/** A line of the record the person typed or said, or nothing where it is none. */
function ownOf(line: string): TheirOwn | undefined {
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
	if (typeof words !== "string") return undefined;
	return {
		at,
		session,
		...(typeof said.quest === "string" ? { quest: said.quest } : {}),
		words: said.how === "outside" ? unframed(words) : words,
	};
}

/**
 * Hand `each` every line of the record in `folder` typed or said from
 * `from` up to and including `to`, and say how many day files were
 * read for the span and how many could not be, a folder that can't be
 * listed as one. Never throws: a folder that is missing holds no line.
 */
export function eachOwn(
	folder: string,
	from: number,
	to: number,
	each: (own: TheirOwn) => void,
): { readonly files: number; readonly passedOver: number } {
	const found = dayFiles(folder);
	// A file is named for the person's day, at most a day off UTC's.
	const since = dayOf(from - DAY_MS);
	const until = dayOf(to + DAY_MS);
	let files = 0;
	let passedOver = typeof found === "string" ? 1 : 0;
	for (const { day, name } of typeof found === "string" ? [] : found) {
		if (day < since || day > until) continue;
		const read = linesOf(join(folder, name));
		if (typeof read === "string") {
			passedOver += 1;
			continue;
		}
		files += 1;
		for (const line of read) {
			const own = ownOf(line);
			if (own !== undefined && own.at >= from && own.at <= to) each(own);
		}
	}
	return { files, passedOver };
}

/**
 * Count the lines of the record in `folder` typed or said from `from`
 * up to and including `to`, both in milliseconds since the epoch, and
 * those of them that ask a cell what it is for. Never throws: a
 * folder that is missing holds no line, a span that is no time holds
 * none, and a folder that can't be listed or a file that can't be
 * read is counted in `passedOver`, beside the `files` that were read.
 */
export function countAsked(
	folder: string,
	from: number,
	to: number,
): AskedCounted {
	if (!(Number.isFinite(from) && Number.isFinite(to))) {
		return { asked: 0, askedOf: 0, said: 0, files: 0, passedOver: 0 };
	}
	const asked = new Set<string>();
	let lines = 0;
	let said = 0;
	const { files, passedOver } = eachOwn(folder, from, to, (own) => {
		said += 1;
		if (!asksWhatFor(own.words)) return;
		lines += 1;
		asked.add(own.session);
	});
	return { asked: lines, askedOf: asked.size, said, files, passedOver };
}
