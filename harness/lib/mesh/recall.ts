/**
 * Which cell holds the context another lacks, found by what each cell
 * wrote down rather than by what it says it works on.
 *
 * A need goes to the live cell whose title, repository and subjects
 * share its words (need-route.ts), which finds who works on a thing
 * now. It doesn't find who knows why a thing is as it is, what was
 * tried, what the person said of it or who decided: that is in the
 * record a cell keeps as it works, its quest's summary, the entries of
 * its journey and the steps of its plans, and it stays there once the
 * cell has ended. On 15 December the sessions of one machine put 335
 * questions to cells they could already name and 5 needs to the
 * network, and read another quest's record 13 times: a cell that
 * couldn't name who held something asked a hub, or went without.
 *
 * So the records are asked. Each is a quest's, read as lines its cells
 * wrote, and a record holds a need where one passage says enough of
 * it: the words together within {@link PASSAGE_CHARS} characters are
 * context on the thing, where the same words scattered over a year's
 * journey, or over one long entry about ten things, are not. So a long
 * record holds no more of a need than a short one, and the passage a
 * record is found by is the one said to the asker. A word counts for
 * more the fewer records say it, so a word every record says tells
 * least, and a need naming several things is held only by a passage
 * saying two of them or more, never by one shared word. A joined id
 * and the words it is made of are one thing ({@link unitsOf}): a need
 * for `pi-host reboot` reads host, reboot and pi-host, and a passage
 * saying only host would else say two of the three. Who holds a
 * record is whoever is on its quest now, and where nobody is, the
 * record itself answers.
 */

import { saysWord, wordsOf } from "./need-route.ts";

/** Where in a quest's record a line was written. */
export type RecallPlace =
	| "title"
	| "summary"
	| "journey"
	| "document"
	| "necromass";

/** One line of a record, in the words of the cell that wrote it. */
export interface RecallLine {
	readonly place: RecallPlace;
	readonly text: string;
	/** The day it was written, where the record dates it. */
	readonly day?: string;
	/** The document it is in, by its name in the quest's folder. */
	readonly from?: string;
}

/** A quest's record, as the lines that may say a need's words. */
export interface RecallRecord {
	/** The quest's id. */
	readonly hypha: string;
	readonly title: string;
	/** Its status, as its record says it. */
	readonly status?: string;
	/** The day its record last changed, as its record says it. */
	readonly updated?: string;
	readonly lines: readonly RecallLine[];
}

/**
 * A passage that says some of a need: a line, or the part of a long one
 * that says most of it, with the words it says.
 */
export interface RecalledLine extends RecallLine {
	readonly says: readonly string[];
}

/** A record that holds a need: its quest, and its passages that say it. */
export interface Holder {
	readonly hypha: string;
	readonly title: string;
	readonly status?: string;
	/** The day its record last changed, where its record says one. */
	readonly updated?: string;
	/** The need's words its passages say, in the need's order. */
	readonly says: readonly string[];
	/** Its passages that say most of the need, best first. */
	readonly lines: readonly RecalledLine[];
	/** How much of the need its best passage says, from 0 to 1. */
	readonly share: number;
}

/** What the records hold of a need. */
export interface Recalled {
	/** The records that hold it, the one saying most of it first. */
	readonly holders: readonly Holder[];
	/** The need's words that no record says at all. */
	readonly unsaid: readonly string[];
}

/** The most records one recall names. */
export const MOST_HOLDERS = 5;

/** The most passages said of one record. */
export const MOST_LINES = 3;

/** The most characters of one passage, which is also what is said of it. */
export const PASSAGE_CHARS = 360;

/** How much of a passage comes before the word it was cut about. */
const LEAD_CHARS = 80;

/** The most passages weighed of one long line. */
const PASSAGES_MOST = 12;

/**
 * The most places one thing of the need is looked for in one long
 * line, each thing by its own count, so a word said fifty times never
 * spends the places another's few mentions need.
 */
const OCCURRENCES_MOST = 400;

/**
 * How far each side of a place a thing may be said a line is read
 * word by word: room for the words a phrase or an id is read from.
 */
const NEAR_CHARS = 48;

/** The shortest part of a joined id that is looked for alone. */
const SHORTEST_PART = 3;

/**
 * How much of a need's weight one passage must say for its record to
 * hold it: half, so a need of four words as rare as each other is held
 * by a passage saying two.
 */
const SHARE_HELD = 0.5;

/**
 * How many of a need's things a passage says for a lower bar to hold
 * it, and that bar: a cell that says what it lacks in eight or more
 * words is held by no one passage at half their weight, so every
 * recall no record held on 16 December was of seven things or more.
 * Four things together is no shared word, and under this bar the same
 * day's passages said two or three things of unrelated work.
 */
const MANY_SAID = 4;
const SHARE_MANY = 0.4;

/** The fewest things of a need a passage says, where the need names several. */
const FEWEST_WORDS = 2;

/**
 * How much a passage in a record's title or summary counts over one in
 * its journey when records are put in order: those say what the quest
 * is, so a quest about the need comes before one that mentions it. It
 * orders only: whether a passage holds the need goes by what it says.
 */
const ABOUT_IT = 1.25;

/** What a word every record says still weighs. */
const LEAST_WEIGHT = 0.1;

/** A passage with the need's things it says and what they weigh. */
interface Weighed {
	readonly line: RecalledLine;
	/** What the things it says weigh together, which it holds a need by. */
	readonly sum: number;
	/** That weight as records are ordered by, a title's or summary's raised. */
	readonly weight: number;
}

/** A line of a record with the need's things it says, read word by word. */
interface Read {
	readonly line: RecallLine;
	readonly lower: string;
	readonly said: readonly string[];
}

/** Whether `word` is a joined id rather than a plain word. */
function isJoined(word: string): boolean {
	return /[-_]/u.test(word);
}

/**
 * The things a need names, of its `words`: each joined id, and each
 * plain word that is part of none. A need's words hold an id beside
 * the words it is made of (need-route.ts `wordsOf`), and a passage
 * saying one of those says the id too, so counted as words one shared
 * word would pass for two.
 */
export function unitsOf(words: readonly string[]): string[] {
	const parts = new Set(
		words.filter(isJoined).flatMap((word) => word.split(/[-_]/u)),
	);
	return words.filter((word) => isJoined(word) || !parts.has(word));
}

/** `text` as a pattern that finds it and nothing else. */
function escaped(text: string): string {
	return text.replace(/[.*+?^${}()|[\]\\]/gu, "\\$&");
}

/**
 * The pattern of the places lowercased text may say `word`, before any
 * is read word by word: a plain word wherever its letters stand, a
 * joined id where its parts stand joined or a space apart, as `pr-42`
 * is said by PR 42, and where a part long enough to be a word stands
 * alone, as `merge-gate` is said by the gate before a merge. An id
 * with a number is said only whole (need-route.ts `saysWord`), so its
 * parts are not looked for: `42` is in every time of day.
 */
function placesOf(word: string): string {
	const parts = word.split(/[-_]/u).filter((part) => part !== "");
	if (parts.length < 2) return escaped(word);
	const numbered = parts.some((part) => /^\p{N}+$/u.test(part));
	const alone = numbered
		? []
		: parts.filter((part) => part.length >= SHORTEST_PART);
	return [parts.map(escaped).join("[\\s_-]+"), ...alone.map(escaped)].join("|");
}

/**
 * Whether lowercased text may say any of a need's `words`: what a
 * reader of records keeps a block by, so it reads megabytes and hands
 * on only the blocks worth reading word by word.
 */
export function maySay(words: readonly string[]): (lower: string) => boolean {
	const units = unitsOf(words);
	if (units.length === 0) return () => false;
	const any = new RegExp(units.map(placesOf).join("|"), "u");
	return (lower) => any.test(lower);
}

/**
 * The records that hold a need of these `words`, best first, of the
 * `records` read. `all` is how many records were looked through, those
 * saying none of the words among them, so a word's rarity is counted
 * over every record and not only over those handed in.
 */
export function recalled(
	words: readonly string[],
	records: readonly RecallRecord[],
	all: number = records.length,
): Recalled {
	const units = unitsOf(words);
	if (units.length === 0) return { holders: [], unsaid: [] };
	const any = new RegExp(units.map(placesOf).join("|"), "gu");
	const finders = units.map((unit) => new RegExp(placesOf(unit), "gu"));
	// What a line says is read as a passage's words are, whole words and
	// ids, so a word's rarity is counted by the same reading a record is
	// held by: counted by letters, gate is in navigate and every record
	// says it.
	const read = records.map((record) => ({
		record,
		lines: record.lines.flatMap((line): Read[] => {
			const lower = line.text.toLowerCase();
			const near = nearOf(line.text, lower, any);
			if (near === undefined) return [];
			const said = saidOf(units, near);
			return said.length === 0 ? [] : [{ line, lower, said }];
		}),
	}));
	const weight = weights(
		units,
		read.map(({ lines }) => new Set(lines.flatMap((one) => one.said))),
		Math.max(all, records.length),
	);
	const whole = units.reduce((sum, unit) => sum + (weight.get(unit) ?? 0), 0);
	const unsaid = units.filter((unit) => !weight.has(unit));
	if (whole === 0) return { holders: [], unsaid };
	// Counted over the whole need, the things no record says among them:
	// a need of four words of which one is said anywhere is held by none,
	// where counting only the said would find it by that one shared word.
	const fewest = Math.min(FEWEST_WORDS, units.length);
	const ranked = read.flatMap(({ record, lines }) => {
		const weighed = lines
			.filter((one) => one.said.length >= fewest)
			.flatMap((one) => best(one, units, finders, weight))
			.filter(
				(one) =>
					one.line.says.length >= fewest &&
					one.sum / whole >=
						(one.line.says.length >= MANY_SAID ? SHARE_MANY : SHARE_HELD),
			)
			.sort((a, b) => b.weight - a.weight || newer(a.line, b.line));
		const top = weighed[0];
		if (top === undefined) return [];
		const kept = weighed.slice(0, MOST_LINES);
		const says = new Set(kept.flatMap((one) => one.line.says));
		const holder: Holder = {
			hypha: record.hypha,
			title: record.title,
			...(record.status === undefined ? {} : { status: record.status }),
			...(record.updated === undefined ? {} : { updated: record.updated }),
			says: units.filter((unit) => says.has(unit)),
			lines: kept.map((one) => one.line),
			share: Math.min(1, Math.max(...weighed.map((one) => one.sum)) / whole),
		};
		return [{ holder, weight: top.weight, passages: weighed.length }];
	});
	return {
		holders: ranked
			.sort(
				(a, b) =>
					b.weight - a.weight ||
					b.holder.says.length - a.holder.says.length ||
					b.passages - a.passages ||
					b.holder.hypha.localeCompare(a.holder.hypha),
			)
			.slice(0, MOST_HOLDERS)
			.map((one) => one.holder),
		unsaid,
	};
}

/**
 * The parts of a line within {@link NEAR_CHARS} of a place a thing of
 * the need may be said, each begun and ended at a space so no word is
 * cut into another, and set apart by a full stop so no phrase is read
 * across two; none where there is no such place. A journey's entry
 * runs to thousands of characters and a pass reads thousands of them,
 * so reading each whole, word by word, took a recall seconds of a
 * session's one thread.
 */
function nearOf(text: string, lower: string, any: RegExp): string | undefined {
	const spans: { from: number; to: number }[] = [];
	any.lastIndex = 0;
	for (let hit = any.exec(lower); hit !== null; hit = any.exec(lower)) {
		const from = spaceBefore(lower, hit.index - NEAR_CHARS);
		const to = spaceAfter(lower, hit.index + hit[0].length + NEAR_CHARS);
		const last = spans.at(-1);
		if (last !== undefined && from <= last.to) last.to = Math.max(last.to, to);
		else spans.push({ from, to });
	}
	if (spans.length === 0) return undefined;
	return spans.map(({ from, to }) => text.slice(from, to)).join(" . ");
}

/** Where the word standing at `at` begins, so a cut there splits none. */
function spaceBefore(text: string, at: number): number {
	if (at <= 0) return 0;
	return text.lastIndexOf(" ", at) + 1;
}

/** Where the word standing at `at` ends, so a cut there splits none. */
function spaceAfter(text: string, at: number): number {
	if (at >= text.length) return text.length;
	const space = text.indexOf(" ", at);
	return space < 0 ? text.length : space;
}

/** The things of `units` that `text` says, read as a need's words are. */
function saidOf(units: readonly string[], text: string): string[] {
	const saying = new Set(wordsOf(text));
	return units.filter((unit) => saysWord(unit, saying));
}

/**
 * The passage of a line that says most of the need, with what it
 * weighs; none where no passage says any of it.
 */
function best(
	{ line, lower, said }: Read,
	units: readonly string[],
	finders: readonly RegExp[],
	weight: ReadonlyMap<string, number>,
): Weighed[] {
	const about = line.place === "title" || line.place === "summary";
	const whole = line.text.length <= PASSAGE_CHARS;
	const passages = whole ? [line.text] : passagesOf(line.text, lower, finders);
	const weighed = passages.map((text): Weighed => {
		const says = whole ? said : saidOf(units, text);
		const sum = says.reduce((at, unit) => at + (weight.get(unit) ?? 0), 0);
		return {
			line: { ...line, text, says },
			sum,
			weight: (about ? ABOUT_IT : 1) * sum,
		};
	});
	const top = weighed.sort((a, b) => b.sum - a.sum)[0];
	return top === undefined || top.line.says.length === 0 ? [] : [top];
}

/**
 * A long line as the passages a need may be said in: those beginning
 * {@link LEAD_CHARS} before a place a thing of the need may be said
 * and holding the most of its things, cut at spaces and marked with
 * an ellipsis at each end cut, {@link PASSAGES_MOST} at most. They
 * are chosen by how many of the need's things fall within each, not
 * in the order found, so the passage that says the need together is
 * weighed wherever in the line it stands and whichever word was said
 * first.
 */
function passagesOf(
	text: string,
	lower: string,
	finders: readonly RegExp[],
): string[] {
	const places: { at: number; unit: number }[] = [];
	finders.forEach((finder, unit) => {
		finder.lastIndex = 0;
		let found = 0;
		for (
			let hit = finder.exec(lower);
			hit !== null && found < OCCURRENCES_MOST;
			hit = finder.exec(lower)
		) {
			places.push({ at: hit.index, unit });
			found++;
		}
	});
	places.sort((a, b) => a.at - b.at);
	const windows = places.map(({ at }) => {
		const start = Math.max(0, at - LEAD_CHARS);
		const within = places.filter(
			(one) => one.at >= start && one.at < start + PASSAGE_CHARS,
		);
		return { start, things: new Set(within.map((one) => one.unit)).size };
	});
	const starts: number[] = [];
	for (const { start } of windows.sort(
		(a, b) => b.things - a.things || a.start - b.start,
	)) {
		if (starts.length === PASSAGES_MOST) break;
		// A passage beginning inside the lead of one already chosen says
		// nearly the same words, so it is not weighed twice.
		if (starts.every((chosen) => Math.abs(chosen - start) >= LEAD_CHARS))
			starts.push(start);
	}
	return starts.map((start) => cutAt(text, start));
}

/**
 * {@link PASSAGE_CHARS} of `text` from `start`, begun after and ended
 * before a space so no word or character is cut in two, with an
 * ellipsis at each end that leaves text out.
 */
function cutAt(text: string, start: number): string {
	const space = start === 0 ? -1 : text.indexOf(" ", start);
	const from = space < 0 || space > start + LEAD_CHARS ? start : space + 1;
	const until = from + PASSAGE_CHARS;
	if (until >= text.length)
		return `${from > 0 ? "..." : ""}${text.slice(from)}`;
	const ends = text.lastIndexOf(" ", until);
	const to = ends <= from ? until : ends;
	return `${from > 0 ? "..." : ""}${text.slice(from, to)}...`;
}

/**
 * Each word's weight: the fewer of `all` records say it, the more, as
 * ln((all + 1) / said) with at least a little, so a word every record
 * says still tells two passages apart. A word no record says has none,
 * and is left out.
 */
function weights(
	words: readonly string[],
	saying: readonly ReadonlySet<string>[],
	all: number,
): Map<string, number> {
	const weight = new Map<string, number>();
	for (const word of words) {
		const said = saying.filter((one) => one.has(word)).length;
		if (said > 0) weight.set(word, Math.log((all + 1) / said) + LEAST_WEIGHT);
	}
	return weight;
}

/** Orders two lines newest first, a dated one before an undated. */
function newer(a: RecallLine, b: RecallLine): number {
	return (b.day ?? "").localeCompare(a.day ?? "");
}
