import { describe, expect, it } from "vitest";
import {
	HYPHA_ACTIONS,
	RANK_ACTIONS,
} from "../../../../extensions/quest-workflow/actions.ts";
import {
	KEPT_PARAMETERS,
	QUEST_PARAMETERS,
} from "../../../../extensions/quest-workflow/wiring/parameters.ts";

/**
 * The most characters the quest tool's parameters may declare. Every
 * session sends them on every turn, about $4 a day for each thousand
 * characters on 11 November 2026, when they ran to 8,411, the largest
 * of the 31 tools a session declares. What a parameter says beyond what
 * the agent acts on belongs in the tool's answers, which say it only
 * when it applies. Lower this as the declaration shrinks. It rose
 * by 130 on 16 December for `answered`, a parameter of its own since
 * no other says the person answered: how to use it is said by the
 * refusal that holds a close, where it applies. It rose by 90 on
 * 17 December for the kinds of work an inoculate may say, which pick
 * its session's model: a session that starts another through this
 * tool reads no other declaration that names them. It rose by 400 on
 * 18 December for the fence a fresh session starts in on the person's
 * own machine: its starter says none before the start, so what that
 * fence refuses there is said where the start is asked. It rose by 35
 * the same day for the machine a `host` starts a session on: a caller
 * that reads only «the shared pi host» names this machine beside it.
 * It rose by 260 that day for `stays`, the why a start gives that its
 * session stays on its machine: only a start can give it, so no
 * refusal comes first to say it, and it must say the why quotes
 * nothing the person typed, since a presence carries it to every
 * machine.
 */
const MOST_DECLARED = 7_215;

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

	// The steward's ruling of 18 December: a why goes wherever its
	// session's presence is read, so a starter is told it is a sentence
	// of its own.
	it("says a why to stay is the starter's own sentence, quoting nothing the person typed", () => {
		expect(said("stays")).toContain(
			"in a sentence of your own quoting nothing the person typed",
		);
	});

	// A sprouted cell that read «germinate: … rebranch: …» beside a
	// reclassify it was told to make named the leading hypha anyway and
	// was refused for having none: 5 times in 5 sessions on one machine
	// on 18 December 2026. Reclassify takes it now, and says so here.
	it("says a reclassify to a ramus takes its leading hypha", () => {
		expect(said("leading")).toContain(
			"germinate, reclassify: a ramus's leading hypha.",
		);
	});

	// A cell that wanted a session on its own machine with no window read
	// «attended or background, in the shared pi host», named the machine
	// beside it and was refused: 5 times in 5 sessions on one machine in
	// the day to 18 December 2026.
	it("says a host is this machine's and takes no other machine", () => {
		expect(said("host")).toBe(
			"inoculate: attended or background, in this machine's shared pi host; takes no other machine.",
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

	// A cell that read «retitle: `id`'s new H1» beside an `id` that
	// defaults for every other act gave a title alone and was refused: 5
	// times in 5 sessions on one machine in the day to 17 December 2026.
	it("says what a retitle with no id renames", () => {
		expect(said("title")).toContain(
			"retitle: `id`'s new H1, else this session's hypha's.",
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

	it("offers no act that ranks one hypha above another", () => {
		const offered = RANK_ACTIONS.filter((act) => HYPHA_ACTIONS.includes(act));

		expect(offered).toEqual([]);
		expect(Object.keys(QUEST_PARAMETERS.properties)).not.toContain("target");
	});

	it("takes a rank's acts under the name the tool had", () => {
		const action: object = KEPT_PARAMETERS.properties.action;

		expect(action).toMatchObject({
			enum: expect.arrayContaining([...RANK_ACTIONS]),
		});
		expect(Object.keys(KEPT_PARAMETERS.properties)).toContain("target");
	});

	it("offers the acts that tie hyphae, and says how a tie is named", () => {
		const ref: object = QUEST_PARAMETERS.properties.ref;

		expect(HYPHA_ACTIONS).toEqual(expect.arrayContaining(["tie", "untie"]));
		expect(ref).toMatchObject({
			description: expect.stringContaining("fuses, nourishes or draws"),
		});
	});
});
