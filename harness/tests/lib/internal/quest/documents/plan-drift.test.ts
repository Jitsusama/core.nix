/**
 * How much of a quest's primary plan is unchecked, read from its
 * folder: the plan and its tallies where items remain, else nothing.
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import {
	primaryPlanDriftIn,
	primaryPlanLeftIn,
} from "../../../../../lib/internal/quest/documents/plan-drift.ts";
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

describe("whether what a quest's primary plan leaves unchecked is known", () => {
	it("is known, as the plan and its tallies, where an item is unchecked", () => {
		expect(primaryPlanLeftIn(questWith("- [x] one\n- [ ] two\n"))).toEqual({
			known: true,
			drift: { planId: PLAN, done: 1, total: 2 },
		});
	});

	it("is known as nothing where there is no README, no primary plan named, no checkbox or none unchecked", () => {
		const unnamed = seedQuest(questState(), "Still Water");

		expect([
			primaryPlanLeftIn(join(questState().questsRoot, "QEST-20261215-GONE00")),
			primaryPlanLeftIn(unnamed),
			primaryPlanLeftIn(questWith("# Plan\n\nwords only\n")),
			primaryPlanLeftIn(questWith("- [x] one\n")),
		]).toEqual(new Array(4).fill({ known: true, drift: undefined }));
	});

	it("is not known where the plan the README names is not there", () => {
		expect(primaryPlanLeftIn(questWith())).toEqual({
			known: false,
			unread: "plan",
		});
	});

	it("is not known where the README is there and says nothing that parses", () => {
		const dir = questWith("- [ ] one\n");
		writeFileSync(join(dir, "README.md"), "# Calm Water\n\nno front matter\n");

		expect(primaryPlanLeftIn(dir)).toEqual({ known: false, unread: "readme" });
	});

	it("is not known where the README is there and is no file to read", () => {
		const dir = join(questState().questsRoot, "QEST-20261215-ODD000");
		mkdirSync(join(dir, "README.md"), { recursive: true });

		expect(primaryPlanLeftIn(dir)).toEqual({ known: false, unread: "readme" });
	});
});
