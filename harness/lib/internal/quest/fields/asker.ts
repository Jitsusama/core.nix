/**
 * Who asked for a quest, as its record says: the `asker` line its
 * README's front matter keeps from the moment it is made (extensions/
 * quest-workflow/verbs/seal-asked.ts), read from the quest or from
 * the nearest quest above it that says one.
 *
 * Two readers go by it and must not disagree: what closing a quest of
 * the person's takes, and what a session is told of its own record
 * (lib/mesh/own-record.ts). So the walk is here once. It answers what
 * the record says and judges nothing: a reader takes a quest that
 * names nobody as the person's, since unsure is theirs.
 */

import type { QuestFrontMatter } from "../../../quest/index.ts";
import type { QuestIndex } from "../discovery/discovery.ts";

/** The key a quest's front matter says who asked for it under. */
export const ASKER = "asker";

/** How many quests above one are read for who asked, at most. */
const MOST_ABOVE = 16;

/**
 * Who the record of the quest `id` in `index` names as its asker: what
 * it says itself, else what the nearest quest above it says. Nothing
 * where none of them says, where the quest is not in the index, or
 * where the walk runs past {@link MOST_ABOVE} quests.
 */
export function askerSaid(index: QuestIndex, id: string): string | undefined {
	let at: string | null = id;
	for (let above = 0; at !== null && above < MOST_ABOVE; above += 1) {
		const said: QuestFrontMatter | undefined =
			index.quests.get(at)?.doc.frontMatter;
		if (said === undefined) return undefined;
		const asker = said._extra?.[ASKER];
		if (typeof asker === "string" && asker !== "") return asker;
		at = said.parent ?? null;
	}
	return undefined;
}
