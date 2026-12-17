import { describe, expect, it } from "vitest";
import { QUEST_PARAMETERS } from "../../../../extensions/quest-workflow/wiring/parameters.ts";

/**
 * The most characters the quest tool's parameters may declare. Every
 * session sends them on every turn, about $4 a day for each thousand
 * characters on 11 November 2026, when they ran to 8,411, the largest
 * of the 31 tools a session declares. What a parameter says beyond what
 * the agent acts on belongs in the tool's answers, which say it only
 * when it applies. Lower this as the declaration shrinks.
 */
const MOST_DECLARED = 6_300;

/** What the declaration says of the argument `name`. */
function said(name: keyof typeof QUEST_PARAMETERS.properties): string {
	const property: object = QUEST_PARAMETERS.properties[name];
	return "description" in property ? String(property.description) : "";
}

describe("the quest tool's declaration", () => {
	it(`declares its parameters in at most ${MOST_DECLARED} characters`, () => {
		const declared = JSON.stringify(QUEST_PARAMETERS).length;

		expect(
			declared,
			`the parameters declare ${declared} characters`,
		).toBeLessThanOrEqual(MOST_DECLARED);
	});

	// A cell that reads the declaration to state its mission gave the end
	// in `reason`, which said only «mission: the word» while `until` said
	// only find's date, and was refused: 5 times in 5 sessions on one
	// machine in the day to 17 December 2026.
	it("says what a mission reads of its end and of the word that changes it", () => {
		expect(said("until")).toContain("mission: what ends it.");
		expect(said("role")).toContain(
			"mission: keeper, owner or lead, for no end.",
		);
		expect(said("reason")).toContain(
			"mission: the word that changes one stated.",
		);
	});

	// A cell that read the declaration to add a section to a README read
	// only «the heading to replace or add», gave a heading of its own and
	// learned the four a README gains by being refused, on 17 December
	// 2026.
	it("says which headings a README gains", () => {
		expect(said("title")).toContain(
			"a README adds only Milestones, Spirit, Outcomes, Context.",
		);
	});

	it("says what a spawn, a forced release and a conclude risk", () => {
		expect(said("command")).toContain("past every guard");
		expect(said("force")).toContain(
			"tree-release: only after it refuses, by whose say the refusal names; it loses uncommitted work.",
		);
		expect(said("force")).toContain(
			"reopen-sessions: reopen, not list, when the person asks.",
		);
		expect(said("dryRun")).toContain("doing nothing");
		expect(said("id")).toContain("trees pruned");
	});
});
