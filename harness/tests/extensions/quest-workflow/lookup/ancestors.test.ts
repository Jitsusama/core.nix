import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { ancestorsOf } from "../../../../extensions/quest-workflow/lookup.ts";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import { fakePi } from "../../../support/fake-pi.ts";
import { fakeCtx, homeFolder } from "../_helpers.ts";

const folder = homeFolder("ancestors-");

function buildState() {
	return createQuestState({ questsRoot: join(folder.root, "quests") });
}

async function createQuest(
	state: ReturnType<typeof buildState>,
	title: string,
	parent?: string,
): Promise<string> {
	const result = await handle(state, fakePi(), fakeCtx(folder.root), {
		action: "create",
		title,
		...(parent ? { kind: "subquest", parent } : {}),
	});
	if (!result.ok) throw new Error(result.guidance);
	return (result.details as { id: string }).id;
}

describe("ancestorsOf", () => {
	it("traces the parent chain nearest-first", async () => {
		const state = buildState();
		const root = await createQuest(state, "Root");
		const mid = await createQuest(state, "Mid", root);
		const leaf = await createQuest(state, "Leaf", mid);

		const chain = ancestorsOf(state, leaf);
		expect(chain?.map((a) => a.id)).toEqual([mid, root]);
	});

	it("returns an empty chain for a top-level quest", async () => {
		const state = buildState();
		const top = await createQuest(state, "Top");
		expect(ancestorsOf(state, top)).toEqual([]);
	});

	it("returns undefined for an unknown id", () => {
		const state = buildState();
		expect(ancestorsOf(state, "QEST-20260101-NOPE00")).toBeUndefined();
	});

	it("is reachable through the ancestors verb", async () => {
		const state = buildState();
		const root = await createQuest(state, "Root");
		const child = await createQuest(state, "Child", root);
		const result = await handle(state, fakePi(), fakeCtx(folder.root), {
			action: "ancestors",
			id: child,
		});
		expect(result).toMatchObject({ ok: true });
		if (!result.ok) throw new Error("unreachable");
		expect(
			(result.details as { ancestors: { id: string }[] }).ancestors,
		).toHaveLength(1);
	});
});
