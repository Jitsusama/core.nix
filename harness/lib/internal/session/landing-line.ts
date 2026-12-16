/**
 * The one rule a landing's line for the person is held to: it opens
 * with the act they do or the thing they see, or it is the one word
 * that says the change alters nothing they meet.
 *
 * Every merge gives a line for its person (review_offer's merge
 * refuses one without it), and nothing held how the line opens. Of
 * the 110 lines sessions wrote for their merges in the three days to
 * 17:30 UTC on 16 December 2026, as one machine kept them, 88 opened
 * with a status word: 52 with "Merged" ("Merged only, not on your
 * laptop yet: once an update carries it...") and 36 with "Nothing"
 * ("Nothing to see or try: ..."). The person came back to a list of
 * them (WCJQSG, their steward, 16 December), each saying first what
 * its place in the list already says, and what they could see or do
 * after a clause or not at all.
 *
 * So a line that opens with such a word is refused by what takes it,
 * and a change that alters nothing the person meets says one word,
 * {@link NOTHING_FOR_PERSON}, in place of a sentence saying so: its
 * landing is then kept with no line for them (landings.ts), since a
 * line that only says there is nothing to read is one more to read.
 * Whether their machine runs the change yet is no part of the line
 * either: the merge says it (lib/mesh/looks/runs-yet.ts).
 */

/** The one word a line is, where its change alters nothing the person meets. */
export const NOTHING_FOR_PERSON = "nothing";

/**
 * The words that say where a change stands, which a landing says
 * without the line: those the count found opening lines, and "Landed",
 * which says the same as "Merged".
 */
const STATUS_WORDS: readonly string[] = ["merged", "nothing", "landed"];

/**
 * What follows a status word where it is said of the change, as
 * "Merged only", "Merged, not on..." and "Nothing to see" say it. Any
 * other word after it makes it part of a thing the person sees, as in
 * "Landed rows keep their place" and "Nothing rings twice", which
 * pass.
 */
const SAID_OF_THE_CHANGE: readonly string[] = [
	"and",
	"at",
	"but",
	"else",
	"for",
	"he",
	"here",
	"in",
	"into",
	"new",
	"not",
	"now",
	"on",
	"only",
	"onto",
	"she",
	"they",
	"to",
	"today",
	"with",
	"without",
	"yet",
	"you",
];

/**
 * The word a line opens with, past any space, and what stands after
 * it: the word that follows, or nothing where a stop, a comma or the
 * line's end does. A word runs through its apostrophe and its hyphen,
 * so "Landed's rows" opens with a name and no status.
 */
const OPENING = /^\s*([A-Za-z][A-Za-z'\u2019-]*)(?:\s+([A-Za-z]+))?/;

/**
 * Whether `line` is the one word that says its change alters nothing
 * the person meets, in either case and with or without a full stop.
 */
export function saysNothing(line: string | undefined): boolean {
	return line?.trim().replace(/\.$/, "").toLowerCase() === NOTHING_FOR_PERSON;
}

/**
 * The status word `line` opens with, as written, where it is said of
 * the change: none where the line opens with anything else, where the
 * word names a thing the person sees, or where the line is the one
 * word {@link saysNothing} takes.
 */
export function statusOpening(line: string): string | undefined {
	if (saysNothing(line)) return undefined;
	const [, first, next] = OPENING.exec(line) ?? [];
	if (!first || !STATUS_WORDS.includes(first.toLowerCase())) return undefined;
	return next === undefined || SAID_OF_THE_CHANGE.includes(next.toLowerCase())
		? first
		: undefined;
}
