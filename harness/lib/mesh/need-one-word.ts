/**
 * A need takes no cell by one word alone where many cells work on
 * that word.
 *
 * A need reaches a cell by the words its title, repository and
 * subjects share with what the need is about, and one shared word is
 * enough (need-route.ts). On 17 December 2026 a cell at rest, its work
 * on the bash gate merged and waiting only on its close, was woken
 * three times and answered five needs that were no work of its own,
 * each found by bash alone or by gate alone, on a context past 200
 * thousand tokens: about 11 dollars of the 54.86 it cost. It was
 * listening, not parked, on a hypha not sealed, so no rule passed it
 * by (need-passes-by.ts). On one worker machine that day 19 needs went
 * to a cell by one word alone, and 18 of those cells said the need
 * was no work of theirs.
 *
 * So a need is routed first as it always was. Where the cell found
 * works on one word of it alone, and `MANY_HOLD` cells or more work on
 * that word, the need takes no cell so: that cell, and every cell
 * whose one word of the need is such a word, is read as working on
 * none of it, and the need is routed again. It then goes on as it does
 * past a cell at rest: to the next cell that works on more of it, or
 * on a word few cells work on, by the list of cells where no hub or
 * tie reaches one. Where none does it is lost as a need no cell works
 * on, and may start a cell of its own (the need tool).
 *
 * A need found by two words or more, or by a word fewer cells work on,
 * is routed once and goes where it went before. A cell named by
 * address is no need, and is woken as before. Nothing here is said on
 * a message or in a presence: which cell was passed by is told to the
 * asker alone, in its send's answer.
 */

import { type NeedAsked, type Reach, routeNeed } from "./need-route.ts";

/**
 * How many cells work on a word before it alone finds a need no cell:
 * six, which keeps the rule to words plainly common. Of the 18 needs
 * one worker machine saw turned away on 17 December 2026 that went by
 * one word alone, 13 went by a word seven or more cells worked on, as
 * the node listed 470 cells late that day: daemon 7, gate 10, asks 11,
 * merge 17, run 19, harness 28 and session 76. The other five went by
 * a word two to five cells worked on, as did the one need taken, so
 * that day's needs set no lower bar apart.
 */
export const MANY_HOLD = 6;

/** The cell a need took by no one word, and why. */
export interface OneWordPassed {
	/** The cell the need would have gone to. */
	readonly cell: string;
	/** The one word of the need that cell works on. */
	readonly word: string;
	/** How many cells but the asker's work on that word. */
	readonly held: number;
	/**
	 * Each word of the need that many cells work on and some cell works
	 * on alone of it, `word` among them: no cell was taken by it, though
	 * cells work on it.
	 */
	readonly common: readonly string[];
}

/**
 * `reach` as a need `asked` is routed over it, and the cell it passed
 * by where routing found one by a single word many cells work on: in
 * that reach no cell works on such a word where it is the cell's only
 * word of the need, and the need goes by the list of cells once no hub
 * or tie reaches another. `reach` itself, and no cell passed by, for
 * any other need.
 */
export function pastOneWord(
	asked: NeedAsked,
	reach: Reach,
): { readonly reach: Reach; readonly passed?: OneWordPassed } {
	const first = routeNeed(asked, reach);
	const [word, ...more] = first.by ?? [];
	const selves = new Set([asked.asker, ...(asked.selves ?? [])]);
	const found = first.fit;
	if (found === null || selves.has(found)) return { reach };
	if (word === undefined || more.length > 0) return { reach };
	const saying = new Set(asked.words);
	const shared = (words: readonly string[]) => [
		...new Set(words.filter((one) => saying.has(one))),
	];
	const holding = new Map<string, number>();
	for (const { address, words } of reach.foragers) {
		if (selves.has(address)) continue;
		for (const one of shared(words)) {
			holding.set(one, (holding.get(one) ?? 0) + 1);
		}
	}
	const held = (one: string) => holding.get(one) ?? 0;
	if (held(word) < MANY_HOLD) return { reach };
	const common = new Set([word]);
	const foragers = reach.foragers.map((cell) => {
		if (selves.has(cell.address)) return cell;
		const [only, ...others] = shared(cell.words);
		// The cell found works on one word as routing reads the need,
		// whatever else its words share with what was said.
		const alone =
			cell.address === found ? word : others.length === 0 ? only : undefined;
		if (alone === undefined || held(alone) < MANY_HOLD) return cell;
		common.add(alone);
		return { ...cell, words: cell.words.filter((one) => one !== alone) };
	});
	return {
		reach: { ...reach, foragers, far: true },
		passed: { cell: found, word, held: held(word), common: [...common] },
	};
}
