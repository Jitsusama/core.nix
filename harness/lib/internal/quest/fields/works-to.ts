/**
 * The quest whose Context a quest works to, as its own README names it.
 *
 * A quest's sessions read another quest's Context in their prompt
 * where the quest itself says so, in `works-to`: a pull its own cell
 * chose and can drop, set with the quest tool's `config`. Until 16
 * December only a mark did that, pushing a marked quest's Context
 * into every quest below it, which no cell there had chosen and no
 * cell outside the tree could have. Any quest may be named, marked
 * or not, above it or not, and naming one grants that quest nothing:
 * it is told of it nowhere and orders nothing by it.
 */

import type { QuestFrontMatter } from "../../../quest/types.ts";
import { isQuest } from "../workspace/above.ts";

/** The field a README names it in. */
export const WORKS_TO = "works-to";

/**
 * The quest `fm` names as the one it works to, or nothing where it
 * names none, itself, or what is no quest's id: a reader follows the
 * name into the quests root, so only an id is one.
 */
export function worksTo(fm: QuestFrontMatter): string | undefined {
	const named = fm._extra?.[WORKS_TO];
	if (typeof named !== "string") return undefined;
	const id = named.trim();
	return isQuest(id) && id !== fm.id ? id : undefined;
}
