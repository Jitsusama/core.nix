/**
 * What a conclude refused for its plan's unchecked items tells its
 * session of them: the plan by its id, the first unchecked item by
 * the number `tick` takes and its first words, how many more follow,
 * and the three ways on.
 *
 * On 18 December 2026 a conclude was refused for "1 item of its plan
 * unchecked" and said neither the plan nor the item. Its session
 * could not tell which document held the item, or whether to tick it,
 * finish it or put the plan down, and a plan's items are not in the
 * hypha's README, where it looked first.
 *
 * It is said to the session alone, after what is open: the row that
 * holds a conclude for the person's word says the count, as it did.
 */

import { type PlanOpen, primaryPlanOpenIn } from "./plan-drift.ts";

/** The most of an item's words that are said, in characters. */
const MOST_WORDS = 80;

/** An item's first words: whole where short, else cut at a word's end. */
function firstWords(words: string): string {
	if (words.length <= MOST_WORDS) return words;
	const cut = words.slice(0, MOST_WORDS);
	const end = cut.lastIndexOf(" ");
	return `${(end > 0 ? cut.slice(0, end) : cut).trimEnd()}…`;
}

/** The sentence that names `open` and says the ways on. */
function named(open: PlanOpen): string {
	const words = `«${firstWords(open.words)}»`;
	const item =
		open.number === undefined
			? `the item ${words} of ${open.planId}`
			: `item ${open.number} of ${open.planId}, ${words}`;
	const abort =
		"`abort` that plan where its work is given up, which leaves none of its items open";
	return open.more === 0
		? `What is unchecked is ${item}: \`tick\` it where it is done, finish it, or ${abort}.`
		: `What is unchecked starts at ${item}, with ${open.more} more after it, which \`show\` with that plan's id lists: \`tick\` each that is done, finish the rest, or ${abort}.`;
}

/**
 * What the session concluding the quest in `questDir` is told of the
 * items its primary plan leaves unchecked, as one sentence: nothing
 * where the plan leaves none, is ended, or can't be read, which the
 * refusal says in its own words.
 */
export function planOpenNamed(questDir: string): string {
	const open = primaryPlanOpenIn(questDir);
	return open === undefined ? "" : named(open);
}
