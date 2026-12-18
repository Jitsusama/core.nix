/**
 * How much of a quest's primary plan is unchecked, read from its
 * folder: the plan and its tallies where items remain, else nothing.
 * A sporulated plan leaves nothing, and an aborted one nothing once
 * something its hypha delivered has reached the person.
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import {
	primaryPlanDriftIn,
	primaryPlanItemsIn,
	primaryPlanLeftIn,
	primaryPlanOpenIn,
} from "../../../../../lib/internal/quest/documents/plan-drift.ts";
import type { DocumentStage } from "../../../../../lib/quest/types.ts";
import {
	seedDocument,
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

/**
 * A quest's folder whose primary plan says in its front matter that
 * it is at `stage`, and holds `work`.
 */
function questWithPlanAt(stage: DocumentStage, work: string): string {
	const dir = seedQuest(questState(), "Calm Water", { primaryPlanId: PLAN });
	seedDocument(dir, { id: PLAN, stage }, `\n# Plan\n\n## Work\n\n${work}`);
	return dir;
}

/** The box a new plan is written with, which nobody has replaced. */
const PLACEHOLDER = "- [ ] _first checklist item_\n";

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

// On 18 December a hypha the person asked to close was held for the
// one box of a plan already aborted: the placeholder it was made with.
describe("what an ended primary plan leaves unchecked", () => {
	it("is known as nothing where the plan is sporulated, or aborted and something of its hypha's reached the person", () => {
		expect([
			primaryPlanLeftIn(questWithPlanAt("concluded", "- [ ] one\n- [x] two\n")),
			primaryPlanLeftIn(questWithPlanAt("retired", PLACEHOLDER), true),
		]).toEqual(new Array(2).fill({ known: true, drift: undefined }));
	});

	it("is counted, as an aborted plan's, where the plan is aborted and nothing is known to have reached the person", () => {
		const dir = questWithPlanAt("retired", PLACEHOLDER);

		expect([primaryPlanLeftIn(dir), primaryPlanOpenIn(dir)]).toEqual([
			{
				known: true,
				drift: { planId: PLAN, done: 0, total: 1, aborted: true },
			},
			{
				planId: PLAN,
				number: "1",
				words: "_first checklist item_",
				more: 0,
				aborted: true,
			},
		]);
	});

	it("holds no item, unchecked or ticked, for a seal to weigh as reworded", () => {
		const dir = questWithPlanAt("retired", "- [ ] one\n- [x] two\n");

		expect([primaryPlanItemsIn(dir), primaryPlanOpenIn(dir, true)]).toEqual([
			{ open: [], ticked: [] },
			undefined,
		]);
	});

	it("is still counted where the plan is thought of, drafted or built", () => {
		const live = (["think", "draft", "build"] as const).map((stage) =>
			primaryPlanLeftIn(questWithPlanAt(stage, PLACEHOLDER)),
		);

		expect(live).toEqual(
			new Array(3).fill({
				known: true,
				drift: { planId: PLAN, done: 0, total: 1 },
			}),
		);
	});
});

describe("the first item a quest's primary plan leaves unchecked", () => {
	it("is named by the plan, its place among the plan's items, its words and how many more there are", () => {
		const dir = questWithPlanAt(
			"build",
			"- [x] Write the cases\n- [ ] Mend the count\n  at its source\n- [ ] Say the landing\n",
		);

		expect(primaryPlanOpenIn(dir)).toEqual({
			planId: PLAN,
			number: "2",
			words: "Mend the count at its source",
			more: 1,
		});
	});

	it("is named by the number the plan itself gives it, where it numbers its items", () => {
		const dir = questWithPlanAt(
			"build",
			"- [x] 3. Write the cases\n- [ ] 4b. Mend the count\n",
		);

		expect(primaryPlanOpenIn(dir)).toEqual({
			planId: PLAN,
			number: "4b",
			words: "Mend the count",
			more: 0,
		});
	});

	it("is nothing where every item is ticked, no plan is named or the plan can't be read", () => {
		const unnamed = seedQuest(questState(), "Still Water");

		expect([
			primaryPlanOpenIn(questWithPlanAt("build", "- [x] one\n")),
			primaryPlanOpenIn(unnamed),
			primaryPlanOpenIn(questWith()),
		]).toEqual([undefined, undefined, undefined]);
	});
});
