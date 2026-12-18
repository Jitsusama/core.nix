/**
 * What a search of a hypha's document or Journey asks for, and how well
 * a line holds it: whole, as it was written, or else most of its words
 * in any order.
 *
 * A search first read only for the words as written, so a session that
 * remembered a row of its record by a few of its words, in another
 * order or another form, was told no line held them and was handed the
 * document's whole list of items in their place: 5 times in 2 sessions
 * on one machine in the day to 2026-12-17, 2 to 6 KB each. A line that
 * holds what was asked whole still wins, and only where none does are
 * the lines holding the most of its words found.
 *
 * Every word it asks for is counted, the short ones and the marks too.
 * Only those of three letters or more were at first, so a search for
 * `bound by` had one word to count and was told no line held it, of a
 * line that said `bound, by`: one of 5 searches of a plan that 3
 * sessions on one machine then made from the shell, in the day to
 * 2026-12-18. A line that holds most of the longer words is still
 * found, whatever short ones were asked for beside them, so a word
 * like `to` or `a` that a session adds from memory hides no line.
 */

/** How well a line holds what a search asks for whole, above any count of words. */
export const WHOLE: number = Number.POSITIVE_INFINITY;

/**
 * How long a word must be to be held wherever its letters are, inside
 * another word too. A shorter one, or a mark, is held only where it
 * stands by itself: `a`, `an` and `of` are inside nearly every line,
 * and would make every line hold some of any search.
 */
const HELD_INSIDE_LETTERS = 3;

/** A letter or a digit, which a short word may not stand against. */
const LETTER = "[\\p{L}\\p{N}]";

/** What a search asks for, read once and put to every line. */
export interface Sought {
	/**
	 * What it asks for whole, in lower case: the words as written, or
	 * each side of an `a|b`.
	 */
	readonly alternatives: readonly string[];
	/**
	 * The words counted where no line holds it whole, in lower case and
	 * each once, on either side of an `a|b`. None where it has fewer
	 * than two, since one word is held whole or not at all.
	 */
	readonly words: readonly string[];
	/**
	 * How well `line` holds it: {@link WHOLE} where it holds one of the
	 * alternatives as written, else how many of the words it holds, and
	 * 0 where that is not most of them, nor most of those of three
	 * letters or more: most is at least two, and more than half.
	 */
	held(line: string): number;
	/**
	 * Where `line` first holds it, for a long line cut round that: an
	 * alternative as written, else the first of its longer words, else
	 * of its short ones; -1 where it holds none.
	 */
	firstAt(line: string): number;
}

/**
 * What `query` asks a search for. The words match without case, and
 * `a|b` (or grep's `a\|b`) asks for either, where every side holds
 * something, so a table's `| H17 |` stays itself.
 */
export function soughtBy(query: string): Sought {
	const alternatives = alternativesOf(query);
	const counted = [
		...new Set(alternatives.flatMap((one) => one.split(/\s+/))),
	].filter(Boolean);
	const words = counted.length > 1 ? counted : [];
	const places = words.map(placeOf);
	const longer = places.filter((_, at) => isLong(words[at] ?? ""));
	const most = (of: number) => Math.max(2, Math.floor(of / 2) + 1);
	return {
		alternatives,
		words,
		held(line) {
			const lower = line.toLowerCase();
			if (alternatives.some((one) => lower.includes(one))) return WHOLE;
			const holds = (at: (lower: string) => number) => at(lower) >= 0;
			const count = places.filter(holds).length;
			const enough =
				count >= most(places.length) ||
				longer.filter(holds).length >= most(longer.length);
			return enough ? count : 0;
		},
		firstAt(line) {
			const lower = line.toLowerCase();
			const first = (found: readonly number[]) =>
				Math.min(...found.filter((at) => at >= 0));
			const at = [
				alternatives.map((one) => lower.indexOf(one)),
				longer.map((one) => one(lower)),
				places.map((one) => one(lower)),
			]
				.map(first)
				.find(Number.isFinite);
			return at ?? -1;
		},
	};
}

/** Whether a word is long enough to be held inside another. */
function isLong(word: string): boolean {
	return [...word].length >= HELD_INSIDE_LETTERS;
}

/**
 * Where a line in lower case first holds `word`, or -1: anywhere, for
 * one of three letters or more, and for a shorter one or a mark only
 * where no letter or digit stands against a letter or digit at its
 * edge, so `by` is not held by `nearby`, nor `§3` by `§31`.
 */
function placeOf(word: string): (lower: string) => number {
	if (isLong(word)) return (lower) => lower.indexOf(word);
	const edge = new RegExp(LETTER, "u");
	const letters = [...word];
	const before = edge.test(letters[0] ?? "") ? `(?<!${LETTER})` : "";
	const after = edge.test(letters.at(-1) ?? "") ? `(?!${LETTER})` : "";
	const written = word.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
	const alone = new RegExp(`${before}${written}${after}`, "u");
	return (lower) => lower.search(alone);
}

/**
 * What a search asks for whole, in lower case: the words as written, or
 * each side of a `|` when every side holds something. None for a search
 * that asks for nothing.
 */
function alternativesOf(query: string): string[] {
	const whole = query.trim().replace(/\\\|/g, "|").toLowerCase();
	if (!whole) return [];
	const sides = whole.split("|").map((one) => one.trim());
	return sides.length > 1 && sides.every(Boolean) ? sides : [whole];
}

/**
 * The best of what a search found, by how well each holds what was
 * asked: every line that holds it whole, or, where none does, those
 * holding the most of its words, and how well that is. Nothing found
 * is held 0.
 */
export function bestHeld<Line>(
	found: readonly Line[],
	held: (line: Line) => number,
): { readonly lines: Line[]; readonly held: number } {
	const each = found.map((line) => ({ line, held: held(line) }));
	const best = each.reduce((most, one) => Math.max(most, one.held), 0);
	return {
		lines:
			best === 0
				? []
				: each.filter((one) => one.held === best).map((one) => one.line),
		held: best,
	};
}
