/**
 * What a close says of its hypha's primary plan: to a session whose
 * conclude is refused for the plan's unchecked items, and in the
 * seal's own record where the plan was aborted.
 *
 * On 18 December 2026 a conclude was refused for "1 item of its plan
 * unchecked" and said neither the plan nor the item. Its session
 * could not tell which document held the item, or whether to tick it,
 * finish it or put the plan down, and a plan's items are not in the
 * hypha's README, where it looked first. So the refusal names the
 * plan by its id, the first unchecked item by the number `tick`
 * takes and its first words, how many more follow, and the ways on.
 * It is said to the session alone, after what is open: the row that
 * holds a conclude for the person's word says the count, as it did.
 *
 * An aborted plan's items hold a close only while nothing the hypha
 * delivered is known to have reached the person (plan-drift.ts), and
 * then the refusal says that and names regress: a plan given up does
 * not by itself make its hypha landed. Where the hypha does close
 * over an aborted plan with items unchecked, its Journey line and
 * its answer say the plan was aborted, why, and what was delivered
 * in its place ({@link abortedPlanSaid}), so the close reads as what
 * it was and the session says so to the person. Both are the ruling
 * of the cell that holds what reaches the person, of that day.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { landingsOf, ownChanges } from "../../../mesh/looks/own-landed.ts";
import { refOf } from "../../../mesh/looks/untold.ts";
import { count } from "../../../ui/count.ts";
import { questJourneyLines } from "./journey.ts";
import {
	type PlanOpen,
	primaryPlanDriftIn,
	primaryPlanOpenIn,
} from "./plan-drift.ts";

/** The most of an item's words that are said, in characters. */
const MOST_WORDS = 80;

/** Parts said as one phrase: one, one and another, or a list. */
const SAID_TOGETHER = new Intl.ListFormat("en", { type: "conjunction" });

/** An item's first words: whole where short, else cut at a word's end. */
function firstWords(words: string): string {
	if (words.length <= MOST_WORDS) return words;
	const cut = words.slice(0, MOST_WORDS);
	const end = cut.lastIndexOf(" ");
	return `${(end > 0 ? cut.slice(0, end) : cut).trimEnd()}…`;
}

/** What holds an aborted plan's items, as both sentences say it. */
const HELD_WHILE =
	"hold a close only while no change of this hypha's is known to be on a machine of the person's";

/** The sentence that names `open` and says the ways on. */
function named(open: PlanOpen): string {
	const words = `«${firstWords(open.words)}»`;
	const item =
		open.number === undefined
			? `the item ${words} of ${open.planId}`
			: `item ${open.number} of ${open.planId}, ${words}`;
	const one = open.more === 0;
	const what = one
		? `What is unchecked is ${item}`
		: `What is unchecked starts at ${item}, with ${open.more} more after it, which \`show\` with that plan's id lists`;
	if (open.aborted) {
		return `${what}. That plan is aborted, and an aborted plan's items ${HELD_WHILE}, as now: the hypha has not landed. Where its work is given up, \`regress\` it with a \`reason\`, which asks them once.`;
	}
	const abort = `or \`abort\` that plan where its work is given up, after which its items ${HELD_WHILE}`;
	return one
		? `${what}: \`tick\` it where it is done, finish it, ${abort}.`
		: `${what}: \`tick\` each that is done, finish the rest, ${abort}.`;
}

/**
 * What the session concluding the quest in `questDir` is told of the
 * items its primary plan leaves unchecked, as one sentence: nothing
 * where the plan leaves none or can't be read, which the refusal
 * says in its own words. `reached` is whether something the quest
 * delivered is known to have reached the person, which frees an
 * aborted plan's items.
 */
export function planOpenNamed(questDir: string, reached: boolean): string {
	const open = primaryPlanOpenIn(questDir, reached);
	return open === undefined ? "" : named(open);
}

/** Why the plan `planId` was aborted, as the Journey in `questDir` keeps it. */
function abortedWhy(questDir: string, planId: string): string | undefined {
	let readme: string;
	try {
		readme = readFileSync(join(questDir, "README.md"), "utf8");
	} catch {
		// No README to read a Journey from: no reason is kept.
		return undefined;
	}
	const said = new RegExp(`Aborted plan ${planId}: (.*?)\\.?$`, "u");
	for (const line of questJourneyLines(questDir, readme)) {
		const why = said.exec(line.trim())?.[1]?.trim();
		if (why) return why;
	}
	return undefined;
}

/** What `quest` delivered, as the record under `changes` names it on trunk. */
function deliveredSaid(changes: string, quest: string): string {
	let refs: string[];
	try {
		refs = landingsOf(ownChanges(changes, quest)).map(({ change }) =>
			refOf(change, undefined),
		);
	} catch {
		return "What it delivered in that plan's place could not be read from its record.";
	}
	return refs.length === 0
		? "Its record names no change on trunk delivered in that plan's place."
		: `Delivered in that plan's place, as its record names them on trunk: ${SAID_TOGETHER.format(refs)}.`;
}

/**
 * What the seal of `quest`, whose folder is `questDir`, says of a
 * primary plan that was aborted with items unchecked: that it was,
 * why, as the Journey kept it when the plan was aborted, and what
 * the hypha delivered in its place, as the record of its changes
 * under `changes` names them on trunk. Nothing where its plan is not
 * aborted or leaves no item unchecked.
 */
export function abortedPlanSaid(
	questDir: string,
	quest: string,
	changes: string,
): string | undefined {
	const drift = primaryPlanDriftIn(questDir);
	if (drift?.aborted !== true) return undefined;
	const left = count(drift.total - drift.done, "item");
	const why = abortedWhy(questDir, drift.planId);
	const reason = why ? `: ${why}` : ", and its Journey keeps no reason";
	return `Its plan ${drift.planId} was aborted with ${left} unchecked${reason}. ${deliveredSaid(changes, quest)}`;
}
