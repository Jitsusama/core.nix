/**
 * The measure's count of what cells are for: each machine's live
 * cells by what their presences say of a mission, and the section
 * that says it.
 */

import { describe, expect, it } from "vitest";
import {
	formatPurposeCount,
	purposeCount,
} from "../../scripts/purpose-count.ts";

const NOW = Date.parse("2026-12-16T06:07:00.000Z");
const NONE_ASKED = { asked: 0, askedOf: 0, said: 0, files: 0 };

let minted = 0;

/** A presence as its file gives one, on a session of its own. */
function presence(
	given: Record<string, unknown> = {},
): Record<string, unknown> {
	minted += 1;
	const tail = String(minted).padStart(12, "0");
	return {
		session: `019a0000-0000-7000-8000-${tail}`,
		addresses: [`CELL${String(minted).padStart(2, "0")}`],
		groups: [],
		...given,
	};
}

/** A mission as a presence says one. */
function mission(purpose: string, when = "The count reads so for a day.") {
	return {
		purpose,
		end: { when },
		by: "cell",
		at: "2026-12-15T08:13:36.181Z",
		changes: 0,
	};
}

describe("the count of what cells are for", () => {
	it("counts each machine's live cells, the one with most first", () => {
		const counted = purposeCount(
			[
				presence({ machine: "osprey", quest: "QEST-20261201-AAAAA1" }),
				presence({ quest: "QEST-20261201-AAAAA2" }),
				presence({ quest: "QEST-20261201-AAAAA3" }),
			],
			"kestrel",
			NONE_ASKED,
			NOW,
		);

		expect(counted.at).toBe("2026-12-16T06:07:00.000Z");
		expect(counted.machines.map((one) => [one.machine, one.live])).toEqual([
			["kestrel", 2],
			["osprey", 1],
		]);
	});

	it("counts a mission said whole, and whether it reads cold", () => {
		const [here] = purposeCount(
			[
				presence({
					quest: "QEST-20261201-AAAAA1",
					mission: mission("Make the launcher open in time."),
				}),
				presence({
					quest: "QEST-20261201-AAAAA2",
					mission: mission("Watch signing.", "CELL01's word that it is over."),
				}),
				presence({
					quest: "QEST-20261201-AAAAA3",
					mission: { purpose: "It names no end." },
				}),
				presence({ quest: "QEST-20261201-AAAAA4" }),
			],
			"kestrel",
			NONE_ASKED,
			NOW,
		).machines;

		expect(here).toMatchObject({ live: 4, stated: 2, cold: 1 });
	});

	it("counts the cells that share a quest, state another's purpose or have no quest", () => {
		const same = mission("Keep the site true to what ships.");
		const [here] = purposeCount(
			[
				presence({ quest: "QEST-20261201-AAAAA1", mission: same }),
				presence({ quest: "QEST-20261201-AAAAA1", mission: same }),
				presence({
					quest: "QEST-20261201-AAAAA2",
					mission: mission("KEEP THE SITE TRUE TO WHAT SHIPS."),
				}),
				presence(),
			],
			"kestrel",
			NONE_ASKED,
			NOW,
		).machines;

		expect(here).toMatchObject({ live: 4, shared: 2, same: 3, unquested: 1 });
	});

	it("passes over what is no presence of a session", () => {
		const counted = purposeCount(
			[null, [], { session: "not-a-session" }, "torn"],
			"kestrel",
			NONE_ASKED,
			NOW,
		);

		expect(counted.machines).toEqual([]);
	});
});

describe("the measure's section on what cells are for", () => {
	it("says the totals, the lines typed and a row a machine", () => {
		const section = formatPurposeCount(
			purposeCount(
				[
					presence({
						quest: "QEST-20261201-AAAAA1",
						mission: mission("Make the launcher open in time."),
					}),
					presence({ machine: "osprey" }),
				],
				"kestrel",
				{ asked: 2, askedOf: 1, said: 40, files: 2 },
				NOW,
			),
		);

		expect(section).toContain("## What Cells Are For");
		expect(section).toContain(
			"Of 2 live cells on 2 machines, 1 states what it is for and what ends it, and 1 of those in words that read cold",
		);
		expect(section).toContain("0 share a quest with another live cell");
		expect(section).toContain("1 has no quest");
		expect(section).toContain(
			"In the last day Joel typed 2 lines, to 1 cell, asking a cell what it is for",
		);
		expect(section).toContain("of the 40 lines he typed here");
		expect(section).toContain("| kestrel | 1 | 1 | 1 | 0 | 0 | 0 |");
		expect(section).toContain("| osprey | 1 | 0 | 0 | 0 | 0 | 1 |");
	});

	it("says so where the machine holds no line of his, rather than a nought", () => {
		const section = formatPurposeCount(
			purposeCount([presence()], "kestrel", NONE_ASKED, NOW),
		);

		expect(section).toContain(
			"This machine's record holds no line Joel typed in the last day",
		);
		expect(section).not.toContain("typed 0 lines");
	});

	it("says so where no cell is live", () => {
		const section = formatPurposeCount(
			purposeCount([], "kestrel", NONE_ASKED, NOW),
		);

		expect(section).toContain("This machine's mesh holds no live cell.");
		expect(section).not.toContain("| Machine |");
	});
});
