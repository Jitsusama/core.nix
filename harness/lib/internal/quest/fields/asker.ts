/**
 * Who asked for a quest, as its record says: the `asker` line its
 * README's front matter keeps from the moment it is made (extensions/
 * quest-workflow/sessions/asker-at-birth.ts), read from the quest
 * itself, or as the quest that leads it where it says none.
 *
 * Two readers go by it and must not disagree: what closing a quest of
 * the person's takes, and what a session is told of its own record
 * (lib/mesh/own-record.ts). So the reading is here once. It answers
 * what the record says and judges nothing: a reader takes a quest
 * that names nobody as the person's, since unsure is theirs. What
 * closes a ramus reads one more thing of it, that a ramus naming the
 * person is its leading hypha's while that stands
 * (./ramus-leading.ts).
 *
 * A quest led by another is part of that quest's work, so one whose
 * own record names no asker is read as asked for by the quest that
 * leads it, by its address, whatever that quest's record says. Until
 * 18 December 2026 it was read by the nearest quest above it that
 * named an asker, so every such quest under one of the person's was
 * theirs, and its close was held for their word. Their say stays on
 * the quest that leads it, which a live quest under it holds open.
 * Only a quest no other leads names nobody.
 *
 * A hypha made before its record named a cell as asker says none, and
 * on 16 December eight cells that cells had started each rang the
 * person inside four minutes, retiring hyphae they never asked for.
 * Such a record does say the cell its work split from (./split-from.ts),
 * so where it names no asker that cell is read as its asker. What
 * that is worth: a split is the claim of whoever started the session,
 * and is written also for a start the person asked through a cell,
 * so a reader that closes work on it asks who asked the start as well
 * ({@link AskerRead.split}).
 */

import { isAddress, questAddress } from "../../../mesh/address.ts";
import type { QuestFrontMatter } from "../../../quest/index.ts";
import type { QuestIndex } from "../discovery/discovery.ts";
import { SPLIT_FROM, splitFromOf } from "./split-from.ts";

/** The key a quest's front matter says who asked for it under. */
export const ASKER = "asker";

/** Who a record names as its asker, and by which of its lines. */
export interface AskerRead {
	/** The asker, as the line says it. */
	readonly asker: string;
	/**
	 * Whether it is read from the cell the work split from, the
	 * record naming no asker: a claim no node vouched for as one.
	 */
	readonly split: boolean;
}

/**
 * Who the record of the hypha `id` in `index` names as its asker, and
 * by which line: what it says itself, else the cell it says its work
 * split from, in the capital letters an asker is written in, else
 * the hypha its record says leads it, by that hypha's address,
 * whether or not the index holds it. A split that names what no
 * session answers to, or the person's or the machine's own name, is
 * no asker. Nothing where it says none of them, which only a hypha
 * no other leads does, or where the hypha is not in the index.
 */
export function askerRead(
	index: QuestIndex,
	id: string,
): AskerRead | undefined {
	const said: QuestFrontMatter | undefined =
		index.quests.get(id)?.doc.frontMatter;
	if (said === undefined) return undefined;
	const asker = said._extra?.[ASKER];
	if (typeof asker === "string" && asker !== "") {
		return { asker, split: false };
	}
	const from = splitFromOf(said._extra?.[SPLIT_FROM]);
	if (from !== undefined && isAddress(from)) {
		return { asker: from.toUpperCase(), split: true };
	}
	const leads = said.parent;
	return leads ? { asker: questAddress(leads), split: false } : undefined;
}

/** Who {@link askerRead} names as the asker of the hypha `id`. */
export function askerSaid(index: QuestIndex, id: string): string | undefined {
	return askerRead(index, id)?.asker;
}
