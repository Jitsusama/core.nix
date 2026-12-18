import { appendFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { linksForLoaded } from "../../../../extensions/quest-workflow/lookup.ts";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import { fakePi } from "../../../support/fake-pi.ts";
import { homeFolder, recordedCtx } from "../_helpers.ts";

const folder = homeFolder("quest-links-");

function buildState() {
	return createQuestState({ questsRoot: join(folder.root, "quests") });
}

describe("links projection", () => {
	it("lists only real quests, not mentioned document ids", async () => {
		const state = buildState();
		await handle(state, fakePi(), recordedCtx(folder.root), {
			action: "create",
			kind: "quest",
			title: "Target",
		});
		const targetId = state.questId as string;

		const home = buildState();
		await handle(home, fakePi(), recordedCtx(folder.root), {
			action: "create",
			kind: "quest",
			title: "Home",
		});
		const homeDir = home.questDir as string;

		// Mention the real quest and a document id that resolves to no
		// quest, the shape that used to render as a titleless quest.
		appendFileSync(
			join(homeDir, "README.md"),
			`\n\nSee ${targetId} and PLAN-20200101-AAAAAA for detail.\n`,
		);

		const links = linksForLoaded(home);
		const ids = links?.outgoing.quests.map((q) => q.id) ?? [];
		expect(ids).toContain(targetId);
		expect(ids).not.toContain("PLAN-20200101-AAAAAA");
	});
});
