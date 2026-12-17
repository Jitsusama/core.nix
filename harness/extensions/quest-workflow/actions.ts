/**
 * Canonical verb registry for the quest tool. Fully
 * pi-agnostic; most of it lives in agentic-harness.core, and the
 * verbs this package adds on top are appended here.
 */

import {
	QUEST_ACTIONS as CORE_ACTIONS,
	suggestAction as suggestCoreAction,
} from "../../lib/core/quest/actions.ts";
import { saidActions } from "../../lib/core/quest/said.ts";
import { nearestWord } from "../../lib/internal/nearest.ts";

/**
 * Verbs this package has that core's registry does not yet. `retitle`
 * landed here first because the quests under one parent needed new
 * titles the same evening, and a core release waits on a person.
 * `queue-first` and `queue-normal` came the same way, for one lab's
 * builds to go ahead of the rest that night. `orchestrate` and
 * `unorchestrate` came for a mark on a quest whose session orchestrated
 * the quests below it; the first now refuses and the second clears a
 * mark one still carries (verbs/orchestrate.ts). `need-add` and `need-remove`
 * say what a quest needs of a machine, in mycelium's words, which core
 * knows nothing of. `budget` names what a quest's model calls draw on,
 * which core knows nothing of either, and `budget-sweep` names one for
 * every live quest nothing ever named one for. `necromass` reads what
 * the cells on a quest left as they ended, which core's sweep writes.
 * `mission` states what a quest's cell is for and what ends it, in
 * the words a mycelium node will say of the cell. `lines` reads the
 * lines the person typed that a quest holds whole, and sets what
 * stands against one. `tie` and `untie` keep the ties a quest names to
 * other quests, each by its cause, and `tie` alone reads the web
 * around one from both ends.
 */
const LOCAL_ACTIONS = [
	"retitle",
	"queue-first",
	"queue-normal",
	"orchestrate",
	"unorchestrate",
	"need-add",
	"need-remove",
	"budget",
	"budget-sweep",
	"necromass",
	"mission",
	"lines",
	"tie",
	"untie",
] as const;

/** The acts that place one quest above or below another in a priority. */
export const RANK_ACTIONS = [
	"top",
	"bottom",
	"bump",
	"sink",
	"before",
	"after",
	"renumber",
] as const;

/** Every action the quest tool takes. */
export const QUEST_ACTIONS = [...CORE_ACTIONS, ...LOCAL_ACTIONS] as const;

/**
 * Actions the workflow keeps that the tool offers under no word of
 * their own: the three spawns that named a layout, which `inoculate`
 * takes in its `layout`, and the three that put a quest straight into
 * a priority, which `feed` and `starve` take in their `priority`. Each
 * is still taken by the word kept (wiring/renames.ts). The acts that ranked
 * one quest above another are offered nowhere either: a hypha keeps a
 * growth and no place in a queue, since Joel said on 21 November 2026
 * that a task list "is not a mycelial network". The name the tool had
 * still takes them, so a rank a record keeps can be put right.
 */
const UNSAID: ReadonlySet<string> = new Set([
	"spawn-tab",
	"spawn-pane",
	"spawn-window",
	"drive",
	"park",
	"defer",
	...RANK_ACTIONS,
]);

/**
 * Every action the hypha tool offers, in the mycelium's words where it
 * has one for what the workflow keeps (lib/core/quest/said.ts).
 */
export const HYPHA_ACTIONS: readonly string[] = QUEST_ACTIONS.filter(
	(action) => !UNSAID.has(action),
).flatMap(saidActions);

/** One action the quest tool takes. */
export type QuestAction = (typeof QUEST_ACTIONS)[number];

/** Whether `action` is one the quest tool takes. */
export function isQuestAction(action: string): action is QuestAction {
	return (QUEST_ACTIONS as readonly string[]).includes(action);
}

/** How much of a local verb a typo must share before it is suggested. */
const SHARED_PREFIX = 3;

/**
 * The action a mistyped one most likely meant, if any is close, in the
 * word the tool offers it under: the nearest of those by edit distance,
 * else core's nearest kept word as the mycelium says it, else a local
 * verb it is the start of.
 */
export function suggestAction(typed: string): string | undefined {
	const kept = suggestCoreAction(typed);
	return (
		nearestWord(typed, HYPHA_ACTIONS) ??
		(kept !== undefined ? saidActions(kept)[0] : undefined) ??
		(typed.length >= SHARED_PREFIX
			? LOCAL_ACTIONS.find((action) => action.startsWith(typed))
			: undefined)
	);
}
