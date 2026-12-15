/**
 * What stands open on a quest, counted once for the two that go by
 * it: the seal, which holds a conclude while anything is open
 * (extensions/quest-workflow/verbs/seal-asked.ts), and a session's
 * own reading, which tells the count (own-record.ts).
 *
 * Four things are open: the unchecked items of the quest's primary
 * plan, the quests under it still live, the changes it proposed that
 * may be open, and what it has waiting on the person. A reading that
 * counted fewer than the seal could say nothing is open to a session
 * the seal then refuses, so both sum from here.
 *
 * A record of proposed changes that is there and can't be read is
 * not known, and counts as one thing open, never as none.
 */

import type { QuestIndex } from "../internal/quest/discovery/discovery.ts";
import { primaryPlanDriftIn } from "../internal/quest/documents/plan-drift.ts";
import { isSealedStatus } from "../internal/quest/status.ts";
import { openLeftCount } from "./looks/own-open.ts";
import { waitingOf } from "./waiting.ts";

/** Where what stands open on a quest is read from. */
export interface OpenPlaces {
	/** The quest's own folder, or nothing where the machine holds none. */
	readonly questDir: string | undefined;
	/** Every quest the machine holds, or nothing where they can't be read. */
	readonly index: QuestIndex | undefined;
	/** The folder of what each quest proposed (looks/own-changes.ts). */
	readonly ownChanges: string;
	/** The folder of what each quest has waiting on the person. */
	readonly waiting: string;
}

/** What stands open on a quest, a count for each of the four. */
export interface OpenOnQuest {
	/** Items of its primary plan left unchecked. */
	readonly planUnchecked: number;
	/** Quests right under it that are neither concluded nor retired. */
	readonly liveChildren: number;
	/**
	 * Changes it proposed that may be open, or nothing known where their
	 * record is there and can't be read.
	 */
	readonly changes: number | undefined;
	/** Things it has waiting on the person. */
	readonly waiting: number;
}

/** How many quests right under `quest` in `index` are still live. */
function liveUnder(index: QuestIndex, quest: string): number {
	return (index.children.get(quest) ?? []).filter((child) => {
		const status = index.quests.get(child)?.doc.frontMatter.status;
		return status !== undefined && !isSealedStatus(status);
	}).length;
}

/**
 * What stands open on `quest`, read from `places`. No plan item is
 * counted where no folder of the quest's is given, and no quest under
 * it where the quests could not be read.
 */
export function openOnQuest(places: OpenPlaces, quest: string): OpenOnQuest {
	const drift = places.questDir
		? primaryPlanDriftIn(places.questDir)
		: undefined;
	return {
		planUnchecked: drift ? drift.total - drift.done : 0,
		liveChildren: places.index ? liveUnder(places.index, quest) : 0,
		changes: openLeftCount(places.ownChanges, quest),
		waiting: waitingOf(places.waiting, quest).length,
	};
}

/**
 * How many things `open` holds in all, changes that are not known
 * counted as one.
 */
export function openCount(open: OpenOnQuest): number {
	return (
		open.planUnchecked + open.liveChildren + (open.changes ?? 1) + open.waiting
	);
}
