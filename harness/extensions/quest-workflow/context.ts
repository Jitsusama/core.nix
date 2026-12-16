/**
 * The context of the hypha a session extends: which hypha the
 * conversation is at the tip of, which document is focused and at what
 * stage, in the mycelium's words (lib/core/quest/said.ts). It is a standing context
 * (lib/prompt), so a load, focus or stage change is said as a message
 * rather than re-rendered into the system prompt, which would rewrite
 * the cached conversation at the next prompt.
 */

import {
	saidId,
	saidKind,
	saidPriority,
	saidStage,
	saidStatus,
} from "../../lib/core/quest/said.ts";
import type { StandingContextWording } from "../../lib/prompt/index.ts";
import type { QuestState } from "./state.ts";

const LABEL = "[Hypha context]";

/**
 * How the quest context reads. The customType is the one sessions
 * already carry, so their persisted ledgers keep reading.
 */
export const QUEST_CONTEXT: StandingContextWording = {
	customType: "quest-workflow-context",
	inPrompt: (text) => `\n\n${LABEL} ${text}`,
	changed: (text) =>
		`${LABEL} Now: ${text ?? "This session extends no hypha."} This supersedes the hypha context given earlier.`,
};

/** The one-line context for the hypha a session extends, or null for none. */
export function renderQuestContext(state: QuestState): string | null {
	if (!state.questId) return null;
	const tag = saidId(state.questId);
	const kind = saidKind(state.questKind ?? "quest");
	const status = saidStatus(state.questStatus ?? "active");
	const growth = saidPriority(state.questPriority ?? "active");
	const parts = [
		`This session extends hypha ${tag} (${kind}, ${status}, ${growth}).`,
	];
	if (state.questTitle) parts.push(`Title: ${state.questTitle}.`);
	if (state.documentId) {
		parts.push(
			`Focused document: ${state.documentId} (${state.documentKind}, ${saidStage(state.documentStage)}).`,
		);
	}
	return parts.join(" ");
}
