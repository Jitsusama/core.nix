/**
 * The context of the hypha a session extends: which hypha the
 * conversation is at the tip of, which document is focused and at what
 * stage, in the mycelium's words (lib/core/quest/said.ts). It is a standing context
 * (lib/prompt), so a load, focus or stage change is said as a message
 * rather than re-rendered into the system prompt, which would rewrite
 * the cached conversation at the next prompt.
 *
 * The title is said only where the hypha tool wrote it
 * (quest/documents/vouched.ts): it lies in a README a fenced command
 * can write, and what it wrote there was said in the prompt as what
 * the hypha is. One a plain write changed is not said, and the line
 * says why and that `hypha retitle` writes it again.
 */

import { readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import {
	saidId,
	saidKind,
	saidPriority,
	saidStage,
	saidStatus,
} from "../../lib/core/quest/said.ts";
import {
	type HoldTold,
	heldIn,
	NOT_THE_TOOLS,
	vouchedStamp,
} from "../../lib/internal/quest/documents/vouched.ts";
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

/** What is said in a title's place where the README's is held. */
const TITLE_HELD = `Its title is not said: the title in its README ${NOT_THE_TOOLS}; \`hypha retitle\` writes it again, from what this session knows of the work.`;

/**
 * Whether the title of the hypha a session extends is held, read
 * again only when its README or the sums kept of it change. `told`
 * is told the hold, to count it.
 */
export function titleHeld(told?: HoldTold): (state: QuestState) => boolean {
	let last: { stood: string; held: boolean } | undefined;
	return (state) => {
		if (!state.questDir || !state.questTitle) return false;
		const readme = join(state.questDir, "README.md");
		try {
			const stood = `${readme} ${statSync(readme).mtimeMs} ${vouchedStamp(readme)}`;
			if (last?.stood !== stood) {
				const held = heldIn(readme, readFileSync(readme, "utf8"), told);
				last = { stood, held: held.includes("title") };
			}
			return last.held;
		} catch {
			// No README to read: the title the session loaded stands.
			return false;
		}
	};
}

/**
 * The one-line context for the hypha a session extends, or null for
 * none; with its title left unsaid where `held` says it is held.
 */
export function renderQuestContext(
	state: QuestState,
	held = false,
): string | null {
	if (!state.questId) return null;
	const tag = saidId(state.questId);
	const kind = saidKind(state.questKind ?? "quest");
	const status = saidStatus(state.questStatus ?? "active");
	const growth = saidPriority(state.questPriority ?? "active");
	const parts = [
		`This session extends hypha ${tag} (${kind}, ${status}, ${growth}).`,
	];
	if (state.questTitle) {
		parts.push(held ? TITLE_HELD : `Title: ${state.questTitle}.`);
	}
	if (state.documentId) {
		parts.push(
			`Focused document: ${state.documentId} (${state.documentKind}, ${saidStage(state.documentStage)}).`,
		);
	}
	return parts.join(" ");
}
