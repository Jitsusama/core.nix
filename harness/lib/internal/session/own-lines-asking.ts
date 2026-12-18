/**
 * How many lines the person typed between two times that ask a cell
 * where it stands, what holds it or what it is for, read from the
 * record of their lines (own-lines.ts) with no word of any line given
 * back.
 *
 * Joel, 16 November 2026: «i do not want to have to babysit shit …
 * you keep me abreast of progress. i don't want to be a 0 value add
 * middleman.» A month on he still typed it to one cell at a time:
 * «what is stalling you», «what is the purpose of this cell?», «where
 * are we at overall?». Each such line is a place he looks failing to
 * say what a cell's own record already holds, so the count of them a
 * day, by what each asks, is how far those places are from answering,
 * and it falls to none as they do.
 *
 * A line is one kind at most. What a cell is for is judged by the
 * shapes that count it already ({@link asksWhatFor}) and comes first,
 * so that count stays the number it was. What holds a cell comes
 * next, and where it stands last, since «where are you at, and what
 * is blocking you» is asked for the block.
 *
 * The shapes are fixed patterns nobody checks against every line. A
 * question put in other words is missed, and a line that tells a cell
 * to report somewhere else («post the status in the thread») may be
 * counted. They read the line as typed to the cell: «you», «we»,
 * «this», since nobody names the cell he is typing to.
 */

import { asksWhatFor, eachOwn, type TheirOwn } from "./own-lines-asked.ts";

/** What a line asks of the cell it is typed to. */
export type Asking = "purpose" | "stall" | "status";

const shape = (source: string) => new RegExp(source, "iu");

/** Up to `most` words between two others. */
const within = (most: number) => String.raw`(?:\W+\w+){0,${most}}?\W+`;

/** The shapes of a line that asks what holds a cell, or what it wants of him. */
const STALL: readonly RegExp[] = [
	// «what is stalling you», «are you stalled».
	shape(String.raw`\bstall(?:ing|ed|s)?\b`),
	// «what is blocking this», «what's holding you up».
	shape(
		String.raw`\bwhat(?:'s| is| are) (?:blocking|holding|stopping|keeping|slowing)\b`,
	),
	// «why are you stopped», «why have we not moved».
	shape(
		String.raw`\bwhy (?:are|have|did|do) (?:you|we)\b(?: \w+)? (?:stop(?:ped)?|waiting|wait|stuck|idle|parked|paused|not (?:working|moving|moved|doing)|sitting)\b`,
	),
	shape(String.raw`\bwhy (?:aren't|arent|haven't|havent|didn't|didnt) you\b`),
	// «what are you waiting on», «what you are waiting on me for».
	shape(
		String.raw`\bwhat (?:(?:are|were) you|you (?:are|were)) waiting (?:on|for)\b`,
	),
	// «what do you need from me», «what do you need me for».
	shape(String.raw`\bwhat do you (?:need|want)\b${within(2)}(?:from )?me\b`),
	shape(String.raw`\bare you (?:blocked|stuck|waiting|stalled|idle)\b`),
	// «why is this taking so long», «why has it not landed».
	shape(
		String.raw`\bwhy (?:is|has) (?:this|it|that)\b${within(3)}(?:taking|so long|not (?:done|moving|landed|merged)|stuck|stopped)\b`,
	),
	shape(String.raw`\bwhy (?:no|so little) progress\b`),
];

/** What a cell is called in a line, by any of its names. */
const CELL = "(?:cell|quest|session|hypha)";

/** The shapes of a line that asks where a cell or its work stands. */
const STATUS: readonly RegExp[] = [
	// «where are we at», «where is this at», «where do we stand»,
	// «where are you?»; never «where are the logs kept».
	shape(
		String.raw`\bwhere (?:are|is|do|does) (?:you|we|this|that|it|things|everything)\b(?: all)?(?: at\b| stand\b| now\b|\s*[,?]|\s*$)`,
	),
	// «i don't understand where you are», «tell me where we stand».
	shape(String.raw`\bwhere (?:things|we|you) (?:are|stand)\b`),
	// «what are you doing», «what is this cell working on».
	shape(
		String.raw`\bwhat(?:'s| is| are) (?:you|this ${CELL}|we)\b(?: \w+)? (?:doing|working on|up to|busy with)\b`,
	),
	// «what have you done», «what you have done», «what did you finish».
	shape(
		String.raw`\bwhat (?:(?:have|did) you|you have) (?:done|do|been doing|accomplish(?:ed)?|finish(?:ed)?|deliver(?:ed)?)\b`,
	),
	// «status?», «any progress?», «what's the status», «give me an update».
	shape(String.raw`^\W*(?:status|progress|update)\W*$`),
	shape(
		String.raw`\b(?:any|what(?:'s| is) (?:the|your)|give me (?:a|an|the|your)|your) (?:\w+ )?(?:status|progress|update)\b`,
	),
	shape(String.raw`\bupdate me\b`),
	// «what is next», «what's left»; never «what is left of the disk».
	shape(
		String.raw`\bwhat(?:'s| is) (?:next|left|remaining|outstanding)\b(?! (?:of|on|in) (?:the|that|a)\b)`,
	),
	// «are you done», «is this still running».
	shape(
		String.raw`\b(?:are you|is this|is that|is it) (?:done|finished|complete|still (?:working|going|running)|alive)\b`,
	),
	shape(
		String.raw`\b(?:did|have) you (?:finish|finished|complete|completed)\b`,
	),
	// «how is this going», «how are we doing».
	shape(
		String.raw`\bhow(?:'s| is| are) (?:this|it|that|things|we|you)\b(?: \w+)? (?:going|coming(?: along)?|progressing|doing)\b`,
	),
];

/**
 * What `words` ask of the cell they are typed to, by the fixed shapes
 * above, or nothing where they ask none of the three.
 */
export function askingOf(words: string): Asking | undefined {
	if (asksWhatFor(words)) return "purpose";
	if (STALL.some((one) => one.test(words))) return "stall";
	if (STATUS.some((one) => one.test(words))) return "status";
	return undefined;
}

/** How many lines asked each thing. */
export type ByAsking = Readonly<Record<Asking, number>>;

/** What the record holds of such lines in a span, with no words. */
export interface AskingCounted extends ByAsking {
	/** Every line typed or said from the launcher in the span, asking or not. */
	readonly said: number;
	/**
	 * The asking lines of each quest whose session was asked, under its
	 * id; those said to a session with no quest loaded are under "".
	 */
	readonly asked: ReadonlyMap<string, ByAsking>;
	/** How many day files of the record were read for the span. */
	readonly files: number;
	/** How many could not be read, a folder that can't be listed as one. */
	readonly passedOver: number;
}

/**
 * Count the lines of the record in `folder` typed or said from `from`
 * up to and including `to`, both in milliseconds since the epoch, by
 * what each asks of its cell; only the lines `ours` says are said to
 * a session of the realm counted. Never throws, as {@link eachOwn}.
 */
export function countAsking(
	folder: string,
	from: number,
	to: number,
	ours: (session: string) => boolean = () => true,
): AskingCounted {
	const all = { purpose: 0, stall: 0, status: 0 };
	const asked = new Map<string, Record<Asking, number>>();
	let said = 0;
	if (!(Number.isFinite(from) && Number.isFinite(to))) {
		return { ...all, said, asked, files: 0, passedOver: 0 };
	}
	const read = eachOwn(folder, from, to, (own: TheirOwn) => {
		if (!ours(own.session)) return;
		said += 1;
		const asking = askingOf(own.words);
		if (asking === undefined) return;
		all[asking] += 1;
		const quest = own.quest ?? "";
		const cell = asked.get(quest) ?? { purpose: 0, stall: 0, status: 0 };
		cell[asking] += 1;
		asked.set(quest, cell);
	});
	return { ...all, said, asked, ...read };
}
