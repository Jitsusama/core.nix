/**
 * Mark no hypha as orchestrating, and clear a mark one still carries.
 *
 * Until 16 December `orchestrate` wrote a mark into a hypha's README,
 * and the session on it was then the orchestrator of every hypha below
 * (see lib/internal/quest/fields/orchestration.ts): their sessions
 * named it in their presence and answered to it, which none of them
 * had chosen. What the mark gave that a cell wants, another hypha's
 * Context in its sessions' prompts, a hypha now names for itself
 * (`works-to`, quest/fields/works-to.ts). So nothing writes the mark:
 * the verb refuses and says that, and a session started to orchestrate
 * (lifecycle.ts) loads its hypha and marks nothing. A README written
 * before then keeps its mark until `unorchestrate` clears it.
 */

import { appendJourneyByPath } from "../../../lib/internal/quest/documents/append-journey.ts";
import { mutateQuestFrontMatter } from "../../../lib/internal/quest/fields/mutate.ts";
import { orchestrates } from "../../../lib/internal/quest/fields/orchestration.ts";
import type { QuestFrontMatter } from "../../../lib/quest/types.ts";
import type { QuestState } from "../state.ts";
import { addressOf } from "./address.ts";
import {
	ok,
	type QuestResult,
	type QuestToolParams,
	refuse,
} from "./shared.ts";

/** What `orchestrate` answers, whatever it names: it marks nothing. */
const NOT_MARKED =
	"Not marked: no session answers to one above it, so no hypha is marked as orchestrating. For a hypha's sessions to read another hypha's Context in their prompt, name it in the hypha itself: `config` with its id and ref `works-to=` and the other's id. `unorchestrate` clears a mark a hypha still carries.";

/** Refuse to mark a hypha, saying what a cell does in the mark's place. */
export function orchestrate(): QuestResult {
	return refuse(NOT_MARKED);
}

/**
 * Clear the `orchestrator` mark on the hypha `id` names, else the
 * loaded one. A document id is refused: only a hypha carries a mark.
 */
export function unorchestrate(
	state: QuestState,
	params: QuestToolParams,
): QuestResult {
	const target = addressOf(state, params.id, { focused: false });
	if ("refusal" in target) return refuse(target.refusal);
	if (target.documentId) {
		return refuse(
			`${target.documentId} is a document; only a hypha carries a mark. Name its hypha, ${target.questId}, instead.`,
		);
	}
	let changed = false;
	const outcome = mutateQuestFrontMatter(target.questDir, (fm) => {
		if (!orchestrates(fm)) return undefined;
		changed = true;
		return unmarked(fm);
	});
	if (!outcome.ok) return refuse(outcome.guidance);
	if (!changed) {
		return ok(`${target.questId} does not orchestrate; nothing to clear.`);
	}
	appendJourneyByPath(
		target.questDir,
		"No longer orchestrating: the hyphae below it answer to the next orchestrator above, if any.",
	);
	return ok(
		`${target.questId} no longer orchestrates. The hyphae below it answer to the next orchestrator above it, if any, once their presence is next published.`,
	);
}

/** A quest's front matter without the mark, wherever it was kept. */
function unmarked(fm: QuestFrontMatter): QuestFrontMatter {
	const { orchestrator: _dropped, ...rest } = fm;
	if (!rest._extra || !("orchestrator" in rest._extra)) return rest;
	const { orchestrator: _extraDropped, ...extra } = rest._extra;
	return Object.keys(extra).length > 0
		? { ...rest, _extra: extra }
		: { ...rest, _extra: undefined };
}
