/**
 * How much of a quest's primary plan is unchecked, read from its
 * folder: the plan and its tallies where items remain, else nothing.
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { primaryPlanDriftIn } from "../../../../../lib/internal/quest/documents/plan-drift.ts";
import {
	seedQuest,
	useQuestsRoot,
} from "../../../../core/quest/support/quests.ts";

const PLAN = "PLAN-20261215-PLAN01";
const questState = useQuestsRoot();

/** A quest's folder whose README names `PLAN` as primary, holding `plan` where given. */
function questWith(plan?: string): string {
	const dir = seedQuest(questState(), "Calm Water", { primaryPlanId: PLAN });
	if (plan === undefined) return dir;
	mkdirSync(join(dir, "plans"), { recursive: true });
	writeFileSync(join(dir, "plans", `${PLAN}.md`), plan);
	return dir;
}

describe("what a quest's primary plan leaves unchecked", () => {
	it("is the plan and its tallies where an item is unchecked", () => {
		const dir = questWith("# Plan\n\n- [x] one\n- [X] two\n- [ ] three\n");

		expect(primaryPlanDriftIn(dir)).toEqual({
			planId: PLAN,
			done: 2,
			total: 3,
		});
	});

	it("is nothing where every item is checked or the plan has none", () => {
		expect([
			primaryPlanDriftIn(questWith("- [x] one\n")),
			primaryPlanDriftIn(questWith("# Plan\n\nwords only\n")),
		]).toEqual([undefined, undefined]);
	});

	it("is nothing where the plan it names, its README or a primary plan is missing", () => {
		const unnamed = seedQuest(questState(), "Still Water");

		expect([
			primaryPlanDriftIn(questWith()),
			primaryPlanDriftIn(join(questState().questsRoot, "QEST-20261215-GONE00")),
			primaryPlanDriftIn(unnamed),
		]).toEqual([undefined, undefined, undefined]);
	});
});
