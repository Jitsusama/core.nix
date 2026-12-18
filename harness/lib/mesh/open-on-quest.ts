/**
 * What stands open on a quest, counted once for the two that go by
 * it: the seal, which holds a conclude while anything is open
 * (extensions/quest-workflow/verbs/seal-asked.ts), and a session's
 * own reading, which tells the count (own-record.ts).
 *
 * Four things are open: the unchecked items of the quest's primary
 * plan, the quests under it still live, the changes it proposed that
 * may be open, and what it has waiting on the person. A fifth is
 * open where its caller asked for it, since it takes asking a node
 * and a host: the changes it merged that are not on a machine the
 * person works at (looks/undelivered.ts). A reading that
 * counted fewer than the seal could say nothing is open to a session
 * the seal then refuses, so both sum from here.
 *
 * The seal alone asks the changes' hosts first, as its quest
 * concludes, and holds only on those read open then or given no
 * answer (looks/own-open.ts). What it is told is kept in the record
 * this counts from, and it holds on none this would not count, so a
 * reading still never counts fewer changes than the seal holds on.
 *
 * What can't be read is not known, and not known is open: each of
 * the four that can't be read counts as one thing open, never as
 * none. A README or a primary plan that is there and can't be read,
 * quests that can't be read, a record of proposed changes or a file
 * of what waits that is there and can't be read are each not known.
 * Known as none: no folder of the quest's, no README in it, no
 * primary plan named, a plan that is sporulated, whatever boxes it
 * holds, a plan with no box or every box checked, no record of
 * changes and no file of what waits. An aborted plan's boxes are
 * none too, but only once something the quest delivered is known to
 * have reached the person ({@link reachedThem}): a plan given up
 * does not by itself make its quest landed
 * (lib/internal/quest/documents/plan-drift.ts).
 */

import { readdirSync } from "node:fs";
import {
	discoverQuests,
	type QuestIndex,
} from "../internal/quest/discovery/discovery.ts";
import { primaryPlanLeftIn } from "../internal/quest/documents/plan-drift.ts";
import { isSealedStatus } from "../internal/quest/status.ts";
import { isRecord } from "../internal/record.ts";
import { openLeftCount } from "./looks/own-open.ts";
import type { Undelivered } from "./looks/undelivered.ts";
import { waitingKnown } from "./waiting.ts";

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

/**
 * What stands open on a quest, a count for each of the four, or
 * nothing known of one that could not be read.
 */
export interface OpenOnQuest {
	/**
	 * Items of its primary plan left unchecked: none of a sporulated
	 * plan's, and none of an aborted plan's once something of the quest's
	 * reached the person.
	 */
	readonly planUnchecked: number | undefined;
	/** Which file left the plan's items not known, where they are not. */
	readonly planUnread?: "readme" | "plan";
	/** Quests right under it that are neither concluded nor retired. */
	readonly liveChildren: number | undefined;
	/**
	 * Changes it proposed that may be open, or nothing known where their
	 * record is there and can't be read.
	 */
	readonly changes: number | undefined;
	/** Things it has waiting on the person. */
	readonly waiting: number | undefined;
	/**
	 * Changes it merged that are not known to be on a machine the person
	 * works at, where the caller asked; left out where it did not.
	 */
	readonly undelivered?: number;
}

/**
 * Every quest the machine holds under `questsRoot`, or nothing where
 * that folder is there and can't be listed: a walk of it finds no
 * quest either way, and only the listing tells quests that can't be
 * read from none at all. A folder that is not there holds none, as a
 * thing known. A walk that gives up on the disk throws, as it does
 * for any caller.
 */
export function questsListed(questsRoot: string): QuestIndex | undefined {
	try {
		readdirSync(questsRoot);
	} catch (error) {
		const gone =
			isRecord(error) && (error.code === "ENOENT" || error.code === "ENOTDIR");
		if (!gone) return undefined;
	}
	return discoverQuests(questsRoot).index;
}

/** How many quests right under `quest` in `index` are still live. */
function liveUnder(index: QuestIndex, quest: string): number {
	return (index.children.get(quest) ?? []).filter((child) => {
		const status = index.quests.get(child)?.doc.frontMatter.status;
		return status !== undefined && !isSealedStatus(status);
	}).length;
}

/**
 * Whether something the quest delivered is known to have reached the
 * person, as `undelivered` counts what it merged: a change on trunk
 * that is on every machine of theirs built from its repository. Not
 * where nobody asked their machines, since nothing is known then.
 */
export function reachedThem(undelivered: Undelivered | undefined): boolean {
	if (undelivered === undefined) return false;
	const { landed, notOn, unread } = undelivered;
	return landed - notOn.length - unread > 0;
}

/**
 * What stands open on `quest`, read from `places`. No plan item is
 * counted where no folder of the quest's is given, and the quests
 * under it are not known where the quests could not be read. What it
 * merged that is `undelivered` is counted where the caller asked and
 * gives it.
 */
export function openOnQuest(
	places: OpenPlaces,
	quest: string,
	undelivered?: Undelivered,
): OpenOnQuest {
	const left = places.questDir
		? primaryPlanLeftIn(places.questDir, reachedThem(undelivered))
		: undefined;
	const drift = left?.known ? left.drift : undefined;
	return {
		planUnchecked:
			left?.known === false ? undefined : drift ? drift.total - drift.done : 0,
		...(left?.known === false ? { planUnread: left.unread } : {}),
		liveChildren: places.index ? liveUnder(places.index, quest) : undefined,
		changes: openLeftCount(places.ownChanges, quest),
		waiting: waitingKnown(places.waiting, quest)?.length,
		...(undelivered ? { undelivered: undelivered.notOn.length } : {}),
	};
}

/**
 * How many things `open` holds in all, each of the four that is not
 * known counted as one, and what is undelivered where it was asked.
 */
export function openCount(open: OpenOnQuest): number {
	return (
		(open.planUnchecked ?? 1) +
		(open.liveChildren ?? 1) +
		(open.changes ?? 1) +
		(open.waiting ?? 1) +
		(open.undelivered ?? 0)
	);
}
