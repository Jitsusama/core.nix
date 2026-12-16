import { describe, expect, it } from "vitest";
import { QUEST_PARAMETERS } from "../../../../extensions/quest-workflow/wiring/parameters.ts";

/**
 * The most characters the quest tool's parameters may declare. Every
 * session sends them on every turn, about $4 a day for each thousand
 * characters on 11 November 2026, when they ran to 8,411, the largest
 * of the 31 tools a session declares. What a parameter says beyond what
 * the agent acts on belongs in the tool's answers, which say it only
 * when it applies. Lower this as the declaration shrinks. It rose
 * by 130 on 16 December for `answered`, a parameter of its own since
 * no other says the person answered: how to use it is said by the
 * refusal that holds a close, where it applies.
 */
const MOST_DECLARED = 6_430;

describe("the quest tool's declaration", () => {
	it(`declares its parameters in at most ${MOST_DECLARED} characters`, () => {
		const declared = JSON.stringify(QUEST_PARAMETERS).length;

		expect(
			declared,
			`the parameters declare ${declared} characters`,
		).toBeLessThanOrEqual(MOST_DECLARED);
	});

	it("says what a spawn, a forced release and a conclude risk", () => {
		const said = (name: keyof typeof QUEST_PARAMETERS.properties) => {
			const property: object = QUEST_PARAMETERS.properties[name];
			return "description" in property ? String(property.description) : "";
		};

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
