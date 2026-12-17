import { describe, expect, it } from "vitest";
import {
	QUEST_CONTEXT,
	renderQuestContext,
} from "../../../../extensions/quest-workflow/context.ts";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";

function loaded(documentId?: string) {
	const state = createQuestState({ questsRoot: "/quests" });
	state.questId = "QEST-20261128-F0BKO3";
	state.questKind = "quest";
	state.questStatus = "active";
	state.questPriority = "driving";
	state.questTitle = "Spend Less";
	if (documentId) {
		state.documentId = documentId;
		state.documentKind = "plan";
		state.documentStage = "build";
	}
	return state;
}

describe("renderQuestContext", () => {
	it("names the hypha by its tag, its title and the focused document", () => {
		expect(renderQuestContext(loaded("PLAN-1"))).toBe(
			"This session extends hypha F0BKO3 (hypha, growing, apical). Title: Spend Less. Focused document: PLAN-1 (plan, fruiting).",
		);
	});

	it("says a ramus, an anastomosis and a hypha at rest in the mycelium's words", () => {
		const state = loaded();
		state.questKind = "subquest";
		state.questStatus = "concluded";
		state.questPriority = "bench";

		expect(renderQuestContext(state)).toBe(
			"This session extends hypha F0BKO3 (ramus, autolysed, sclerotial). Title: Spend Less.",
		);
		state.questKind = "sidequest";
		expect(renderQuestContext(state)).toContain("(anastomosis, ");
	});

	it("says no word the mycelium's replaced", () => {
		const said = `${renderQuestContext(loaded("PLAN-1"))} ${QUEST_CONTEXT.changed(null)}`;

		expect(said).not.toMatch(/quest|loaded|driving|build/i);
	});

	it("is nothing when the session extends no hypha", () => {
		expect(
			renderQuestContext(createQuestState({ questsRoot: "/quests" })),
		).toBeNull();
	});
});

describe("QUEST_CONTEXT", () => {
	it("labels the line in the system prompt", () => {
		expect(QUEST_CONTEXT.inPrompt("A line.")).toBe(
			"\n\n[Hypha context] A line.",
		);
	});

	it("says a change supersedes the earlier context", () => {
		expect(QUEST_CONTEXT.changed("A line.")).toBe(
			"[Hypha context] Now: A line. This supersedes the hypha context given earlier.",
		);
	});

	it("says so when the session retracts from its hypha", () => {
		expect(QUEST_CONTEXT.changed(null)).toContain(
			"This session extends no hypha.",
		);
	});

	it("keeps the customType sessions already persist their ledger under", () => {
		expect(QUEST_CONTEXT.customType).toBe("quest-workflow-context");
	});
});
