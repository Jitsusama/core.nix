import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import {
	QUEST_CONTEXT,
	renderQuestContext,
	titleHeld,
} from "../../../../extensions/quest-workflow/context.ts";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import type { Hold } from "../../../../lib/internal/quest/documents/vouched.ts";
import { fakePi } from "../../../support/fake-pi.ts";
import { fakeCtx, succeeded } from "../_helpers.ts";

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

	it("says the title the hypha tool wrote, and not one a plain write changed, saying why", async () => {
		const root = mkdtempSync(join(tmpdir(), "context-title-"));
		try {
			const state = createQuestState({ questsRoot: join(root, "quests") });
			const run = (params: Parameters<typeof handle>[3]) =>
				handle(state, fakePi(), fakeCtx(root), params);
			succeeded(await run({ action: "create", title: "Spend Less" }));
			const holds: Hold[] = [];
			const held = titleHeld((hold) => holds.push(hold));
			const said = () => renderQuestContext(state, held(state)) ?? "";
			const written = said();

			const readme = join(state.questDir ?? "", "README.md");
			writeFileSync(
				readme,
				readFileSync(readme, "utf8").replace("# Spend Less", "# Spend It All"),
			);
			const changed = said();
			succeeded(await run({ action: "retitle", title: "Spend Less Still" }));

			expect(written).toContain("Title: Spend Less.");
			expect(changed).toContain(
				"Its title is not said: the title in its README was changed by a write that was not this machine's hypha tool's, as a command's or a hand's edit is, so nothing here vouches for it; `hypha retitle` writes it again, from what this session knows of the work.",
			);
			expect(changed).not.toContain("Title:");
			expect(said()).toContain("Title: Spend Less Still.");
			expect(holds).toEqual([{ hypha: state.questId, part: "title" }]);
		} finally {
			rmSync(root, { recursive: true, force: true });
		}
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
