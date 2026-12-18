/**
 * A search of a hypha's document for words no item of it reads, and
 * what it says of the lines it found: those of the document, its front
 * matter among them, and, for a README, those of its hypha's Journey.
 * `sought.ts` says what a search asks of a line.
 *
 * A document's line is said whole, with its number, its section and
 * the item it sits under, which is what a shell search of the file
 * gave and what sessions went back to one for: each was first said
 * cut to 200 characters, so a session after the lines of a rule ran
 * `grep -n` on the plan, cut to 900 a line, 5 times in 3 sessions on
 * one machine in the day to 2026-12-18, and was refused each time.
 */

import { displayPath } from "../../../ui/path.ts";
import {
	type EditRefused,
	type FoundLine,
	linesHolding,
} from "./body-edits.ts";
import type { JourneyRead } from "./far-journey.ts";
import { type FoundJourneyLine, journeyLinesHolding } from "./journey.ts";
import { bestHeld, type Sought, soughtBy, WHOLE } from "./sought.ts";

/** A document to search, split where its front matter ends. */
export interface Searched {
	/** What the document goes by. */
	readonly name: string;
	readonly head: string;
	readonly body: string;
	/** The words asked for, which name no item of it. */
	readonly query: string;
	/** Why they name no item, said where no line holds them either. */
	readonly noItem: EditRefused;
	/**
	 * The document's file, where it is one here: what its lines' numbers
	 * count, for a `read` of it with an offset.
	 */
	readonly where?: string;
	/**
	 * The folder of the hypha whose README this is, where its files are
	 * here: a search of the README reads the Journey kept there too.
	 */
	readonly journeyIn?: string;
	/**
	 * The Journey of the hypha whose README this is, where its files
	 * are another machine's and were searched as they were answered.
	 */
	readonly journey?: JourneyRead;
	/**
	 * The hypha a document other than its README belongs to, whose
	 * Journey a search of the document doesn't read.
	 */
	readonly hypha?: string;
}

/** What a search found, as an answer says it and as its detail keeps it. */
export type SearchFound =
	| { readonly ok: false; readonly reason: string }
	| {
			readonly ok: true;
			readonly said: string;
			readonly lines: readonly FoundLine[];
			/** The Journey's lines found, where a Journey was read. */
			readonly journey?: readonly FoundJourneyLine[];
			/** What of the Journey was not read; none where all was. */
			readonly unread?: string;
	  };

/**
 * Whether a line holds what a search asks for, for `query`: whole, or
 * as most of its words, of which only the best are then said.
 */
export function holding(query: string): (line: string) => boolean {
	const sought = soughtBy(query);
	return (line) => sought.held(line) > 0;
}

/**
 * Search a document for the words asked of it: the lines that hold
 * them whole, or, where none does, those holding the most of them, in
 * the document and in its hypha's Journey together. Words nothing
 * holds are refused in a line. The list of every item, which a refusal
 * to name one ends on, is left out: the search went on past the items,
 * and that list answered nothing it asked, at 2 to 6 KB a time.
 */
export function searched({
	name,
	head,
	body,
	query,
	noItem,
	where,
	journeyIn,
	journey: answered,
	hypha,
}: Searched): SearchFound {
	const sought = soughtBy(query);
	const holds = holding(query);
	const above = head.split("\n").length - 1;
	const read = journeyIn ? journeyHere(journeyIn, holds) : answered;
	const { lines, journey, held } = bestFound(
		sought,
		[
			...frontMatterHolding(head, holds),
			...linesHolding(body, holds).map((one) => ({
				...one,
				line: one.line + above,
			})),
		],
		read?.lines ?? [],
	);
	if (held === 0) {
		const nowhere = heldNowhere(sought, read, hypha);
		return {
			ok: false,
			reason: noItem.unlisted
				? `${noItem.unlisted} ${nowhere}`
				: `${noItem.reason}\n${nowhere}`,
		};
	}
	const how: Held = { query, sought, held };
	const file = where ? { name, where } : { name };
	if (!read || (journey.length === 0 && !read.unread)) {
		return { ok: true, said: foundLines(file, how, lines), lines };
	}
	const said = [
		lines.length > 0
			? foundLines(file, how, lines)
			: `${name}: No line of the README holds "${query}", and no item reads it.`,
	];
	if (journey.length > 0) {
		said.push("", foundInJourney(read.where, how, journey));
	}
	if (read.unread) said.push("", read.unread);
	return {
		ok: true,
		said: said.join("\n"),
		lines,
		journey,
		...(read.unread ? { unread: read.unread } : {}),
	};
}

/** What a found line of a document's front matter is said to sit under. */
const FRONT_MATTER = "its front matter";

/**
 * The lines of a document's front matter that `holds` says yes to,
 * numbered as the file counts them. A search of the body alone told 2
 * sessions on one machine, on 17 December, that no line held `status`
 * or `asker`, words a README says only there.
 */
function frontMatterHolding(
	head: string,
	holds: (line: string) => boolean,
): FoundLine[] {
	return linesHolding(head, holds)
		.filter((one) => one.text.trim() !== "---")
		.map(({ line, text }) => ({ line, section: FRONT_MATTER, text }));
}

/** The Journey kept in `questDir`, searched for the lines `holds` says yes to. */
function journeyHere(
	questDir: string,
	holds: (line: string) => boolean,
): JourneyRead {
	return {
		lines: journeyLinesHolding(questDir, holds),
		where: `under ${displayPath(questDir)}, each numbered as its file counts them, for read's offset`,
	};
}

/** What a search asked for, and how well the lines it says hold it. */
interface Held {
	readonly query: string;
	readonly sought: Sought;
	/** {@link WHOLE}, or how many of its words each line said holds. */
	readonly held: number;
}

/**
 * The best of what a search found in a document and in its hypha's
 * Journey, taken together: a line of one that holds what was asked
 * whole leaves out the lines of the other that hold only words of it.
 * A Journey's line is read as its stamp and what it says, which is
 * what was kept of it.
 */
function bestFound(
	sought: Sought,
	lines: readonly FoundLine[],
	journey: readonly FoundJourneyLine[],
): {
	readonly lines: FoundLine[];
	readonly journey: FoundJourneyLine[];
	readonly held: number;
} {
	const inLines = bestHeld(lines, (one) => sought.held(one.text));
	const inJourney = bestHeld(journey, (one) =>
		sought.held([one.stamp, one.text].filter(Boolean).join(" ")),
	);
	const held = Math.max(inLines.held, inJourney.held);
	return {
		lines: inLines.held === held ? inLines.lines : [],
		journey: inJourney.held === held ? inJourney.lines : [],
		held,
	};
}

/**
 * What the lines found are said to hold: what was asked, named as
 * `asked`, or how many of its words where no line holds it whole.
 */
function holdingSaid({ sought, held }: Held, asked: string): string {
	if (held === WHOLE) return `holding ${asked}`;
	const all = sought.words.length;
	const many = held === all ? `each of the ${all}` : `${held} of the ${all}`;
	return `holding ${many} words in ${asked}, which no line holds whole`;
}

/** How many lines outside an item an answer names beside it. */
const OUTSIDE_NAMED = 20;

/**
 * What a read of one item says of the lines outside it that hold the
 * words it was named by, whole: their numbers as the file counts them,
 * each with the item it sits under. Nothing where no line outside
 * does, or where it was named by its number. Words found inside one
 * item's line name that item, so a session after every line holding a
 * phrase would be answered the item and its notes alone, and go to the
 * shell for the rest.
 */
export function heldOutside(
	{ head, body, query }: Pick<Searched, "head" | "body" | "query">,
	item: { readonly first: number; readonly last: number },
): string | undefined {
	if (/^\d+$/.test(query.trim())) return undefined;
	const sought = soughtBy(query);
	const above = head.split("\n").length - 1;
	const outside = linesHolding(body, (line) => sought.held(line) === WHOLE)
		.filter((one) => one.line < item.first || one.line > item.last)
		.map(
			(one) => `${one.line + above}${one.item ? ` (item ${one.item})` : ""}`,
		);
	if (outside.length === 0) return undefined;
	const named = outside.slice(0, OUTSIDE_NAMED).join(", ");
	const more =
		outside.length > OUTSIDE_NAMED
			? ` and ${outside.length - OUTSIDE_NAMED} more`
			: "";
	return `Outside it, "${query.trim()}" is held by ${outside.length === 1 ? "line" : "lines"} ${named}${more}, numbered as the file counts them.`;
}

/**
 * What a search that found no line says of where it read, and of where
 * it didn't: a README's search reads its Journey, a plan's doesn't, and
 * a session that searched a plan for a word of the hypha's history is
 * told which call reads it. A Journey another machine keeps may be
 * read in part or not at all, and its search says so rather than that
 * it holds nothing.
 */
function heldNowhere(
	sought: Sought,
	journey?: JourneyRead,
	hypha?: string,
): string {
	// Said only of a search that has words to count, so one that was
	// read both ways isn't asked again with its words in another order.
	const most = sought.words.length > 0 ? ", whole or as most of its words" : "";
	if (journey?.unread) {
		const read = journey.part
			? ", nor does the part of its Journey that was read"
			: "";
		return `No line of its README holds it either${most}${read}. ${journey.unread}`;
	}
	if (journey) return `No line holds it either${most}, nor does its Journey.`;
	const elsewhere = hypha
		? ` Its hypha's Journey is searched by \`show\` with \`id\` ${hypha} and the same \`query\`.`
		: "";
	return `No line holds it either${most}.${elsewhere}`;
}

/** How many found lines an answer lists inline; the rest are stored. */
const FOUND_LISTED = 40;

/**
 * How much of a document's found line an answer shows: the whole of
 * nearly every line a plan holds, and what the shell searches this
 * answers cut theirs to.
 */
const LINE_CHARS = 900;

/**
 * How many bytes of a document's found lines an answer lists inline,
 * so that it stays under what an answer may hold before it is cut;
 * the lines past it are stored.
 */
const LISTED_BYTES = 6_000;

/**
 * How many of a Journey's found lines an answer lists inline, fewer
 * than a document's since each is a part of a long entry.
 */
const JOURNEY_LISTED = 20;

/** How much of a Journey's found line an answer shows. */
const FOUND_CHARS = 200;

/**
 * The lines a search found, each whole, with its number in the file,
 * its section and the item it sits under, so a `read` with that offset
 * can take the lines around it. A line past {@link LINE_CHARS} is cut
 * round what it holds, and the answer says so.
 */
function foundLines(
	{ name, where }: { readonly name: string; readonly where?: string },
	how: Held,
	lines: readonly FoundLine[],
): string {
	const shown: string[] = [];
	let bytes = 0;
	let cut = false;
	for (const one of lines.slice(0, FOUND_LISTED)) {
		const text = one.text.trim();
		const part = partHolding(text, how.sought, LINE_CHARS);
		bytes += Buffer.byteLength(part);
		if (shown.length > 0 && bytes > LISTED_BYTES) break;
		cut ||= part !== text;
		const under = [
			one.section ? `, under ${one.section}` : "",
			one.item ? `, item ${one.item}` : "",
		].join("");
		shown.push(`- ${one.line}${under}: ${part}`);
	}
	const whole = cut
		? `each whole or, past ${LINE_CHARS} characters, cut round what it holds`
		: "each whole";
	const numbered = where
		? `numbered as ${where} counts them, for read's offset`
		: "numbered as the file counts them";
	const out = [
		`${name}, ${lines.length === 1 ? "the line" : `${lines.length} lines`} ${holdingSaid(how, `"${how.query.trim()}"`)} (no item reads it), ${whole}, ${numbered}:`,
		"",
		...shown,
	];
	if (lines.length > shown.length) {
		out.push(
			`- and ${lines.length - shown.length} more, stored in $.lines; name more of what you look for, or read one section with \`title\`.`,
		);
	}
	return out.join("\n");
}

/**
 * The lines a search found in a hypha's Journey, under the file each is
 * in, with its number there and its entry's stamp. An entry is one line
 * of up to some 4 KB, so each shows the part that holds the words.
 */
function foundInJourney(
	where: string,
	how: Held,
	lines: readonly FoundJourneyLine[],
): string {
	const out = [
		`Its Journey, ${lines.length === 1 ? "the line" : `${lines.length} lines`} ${holdingSaid(how, "it")}, the newest day first, ${where}:`,
	];
	let file: string | undefined;
	for (const one of lines.slice(0, JOURNEY_LISTED)) {
		if (one.file !== file) out.push("", `${one.file}:`);
		file = one.file;
		out.push(
			`- ${one.line}${one.stamp ? `, ${one.stamp}` : ""}: ${partHolding(one.text, how.sought, FOUND_CHARS)}`,
		);
	}
	if (lines.length > JOURNEY_LISTED) {
		out.push(
			"",
			`And ${lines.length - JOURNEY_LISTED} more, stored in $.journey; name more of what you look for.`,
		);
	}
	return out.join("\n");
}

/**
 * A line cut to `chars` around where it first holds what was asked, so
 * a long one shows why it was found rather than how it opens.
 */
function partHolding(text: string, sought: Sought, chars: number): string {
	if (text.length <= chars) return text;
	const first = sought.firstAt(text);
	if (first < 0) return `${text.slice(0, chars - 3)}...`;
	const end = Math.min(
		text.length,
		Math.max(chars, first + Math.floor((chars * 2) / 3)),
	);
	const start = Math.max(0, end - chars);
	return `${start > 0 ? "..." : ""}${text.slice(start, end)}${end < text.length ? "..." : ""}`;
}
