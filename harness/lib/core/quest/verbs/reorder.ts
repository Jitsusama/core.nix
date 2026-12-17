/**
 * Rank-and-priority verbs: top, bottom, bump, sink,
 * before, after, renumber (sibling rank within a priority
 * bucket), plus promote / demote / drive / park / defer
 * (cross-bucket priority moves).
 */

import {
	discoverQuests,
	siblingRanks,
} from "../../../internal/quest/discovery/discovery.ts";
import { appendJourneyByPath } from "../../../internal/quest/documents/append-journey.ts";
import { nextRank } from "../../../internal/quest/fields/ranking.ts";
import { recordStructuralOp } from "../../../internal/quest/fields/structural-journal.ts";
import { isSealedStatus } from "../../../internal/quest/status.ts";
import type { QuestPriority } from "../../../quest/index.ts";
import { count } from "../../../ui/count.ts";
import {
	type RankAction,
	reorderSiblings,
	setQuestPriorityByDir,
	setQuestRankByDir,
} from "../lifecycle.ts";
import { PRIORITY_WORDS, saidId, saidPriority } from "../said.ts";
import type { QuestState } from "../state.ts";
import {
	ok,
	type QuestResult,
	type QuestToolParams,
	refuse,
} from "./shared.ts";

/** Reorder the loaded quest within its sibling set. */
export function reorder(
	state: QuestState,
	params: QuestToolParams,
): QuestResult {
	const questId = params.id ?? state.questId;
	if (!questId) {
		return refuse("Extend a hypha first or pass the hypha id in `id`.");
	}
	let action: RankAction;
	switch (params.action) {
		case "top":
			action = { kind: "top" };
			break;
		case "bottom":
			action = { kind: "bottom" };
			break;
		case "bump":
			action = { kind: "bump" };
			break;
		case "sink":
			action = { kind: "sink" };
			break;
		case "renumber":
			action = { kind: "renumber" };
			break;
		case "before":
		case "after":
			if (!params.target) {
				return refuse(
					`\`${params.action}\` needs a \`target\` hypha id to position against.`,
				);
			}
			action = { kind: params.action, target: params.target };
			break;
		default:
			return refuse(`Unknown reorder action ${params.action}.`);
	}
	const result = reorderSiblings(state, questId, action);
	if (!result.ok) return refuse(result.guidance);
	return ok(
		`Reordered ${count(result.result.changes.length, "hypha", "hyphae")} in the sibling set.`,
		{ changes: result.result.changes },
	);
}

/** The priority buckets, from the most pressing to the least. */
const LADDER: readonly QuestPriority[] = [
	"driving",
	"active",
	"queued",
	"bench",
	"someday",
];

/**
 * Move the quest `params.id` names, or the loaded one, to the bucket
 * `target` picks from where it is: at the end of that bucket, written
 * in its Journey, and recorded so `undo` puts priority and rank back.
 * An id that names no quest is refused, never read as the loaded one.
 */
function movePriority(
	state: QuestState,
	op: string,
	params: QuestToolParams | undefined,
	target: (from: QuestPriority) => QuestPriority,
): QuestResult {
	const questId = params?.id ?? state.questId;
	if (!questId) {
		return refuse("Extend a hypha first or pass its tag in `id`.");
	}
	const { index } = discoverQuests(state.questsRoot);
	const entry = index.quests.get(questId);
	if (!entry) {
		return refuse(`No hypha with id "${questId}" under ${state.questsRoot}.`);
	}
	const fm = entry.doc.frontMatter;
	if (isSealedStatus(fm.status)) {
		return refuse(
			`Hypha "${questId}" has ended; regrow it before changing its growth.`,
		);
	}
	const from = fm.priority;
	const to = target(from);
	const [was, now] = [saidPriority(from), saidPriority(to)];
	if (to === from) {
		return ok(`${saidId(questId)} is already ${now}.`, { from, to });
	}
	// The end of the destination bucket, rather than colliding at rank 1.
	const rank = nextRank(siblingRanks(index, fm.parent ?? null, to, questId));
	const moved = setQuestPriorityByDir(entry.dir, to);
	if (!moved.ok) return refuse(moved.guidance);
	const ranked = setQuestRankByDir(entry.dir, rank);
	const changes = [
		{ id: questId, field: "priority" as const, old: from, new: to },
		...(ranked.ok
			? [
					{
						id: questId,
						field: "rank" as const,
						old: String(fm.rank),
						new: String(rank),
					},
				]
			: []),
	];
	recordStructuralOp(state.questsRoot, op, changes);
	if (questId === state.questId) state.questPriority = to;
	appendJourneyByPath(entry.dir, `Moved from ${was} to ${now}.`);
	return ok(`${saidId(questId)} is now ${now} (was ${was}).`, { from, to });
}

/** Shift a quest one priority bucket up or down: the one named, or the loaded one. */
export function priorityShift(
	state: QuestState,
	direction: "up" | "down",
	params?: QuestToolParams,
): QuestResult {
	// A step is relative, so a growth named beside it that reached
	// here is one nobody could read: refuse it rather than ignore it.
	if (params?.priority !== undefined) {
		return refuse(
			`Unknown growth "${params.priority}". Use ${PRIORITY_WORDS}, or leave it out to move one step.`,
		);
	}
	const op = direction === "up" ? "promote" : "demote";
	return movePriority(state, op, params, (from) => {
		const at = LADDER.indexOf(from);
		const step = direction === "up" ? -1 : 1;
		return LADDER[Math.min(LADDER.length - 1, Math.max(0, at + step))] ?? from;
	});
}

/** Jump a quest straight to a named priority bucket: the one named, or the loaded one. */
export function priorityJump(
	state: QuestState,
	to: QuestPriority,
	params?: QuestToolParams,
): QuestResult {
	return movePriority(state, `move to ${to}`, params, () => to);
}
