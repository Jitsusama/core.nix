/**
 * The measure's count of what cells are for: each machine's live
 * cells by what their presences say of a mission, and the section
 * that says it.
 */

import { beforeEach, describe, expect, it } from "vitest";
import type { Census } from "../../lib/mesh/liveness.ts";
import {
	formatPurposeCount,
	purposeCount,
	sessionsGone,
	unreachableIn,
} from "../../scripts/purpose-count.ts";

const NOW = Date.parse("2026-12-16T06:07:00.000Z");
const NONE_ASKED = { asked: 0, askedOf: 0, said: 0, files: 0, passedOver: 0 };

let minted = 0;
// Each case mints its sessions from one, so none means what it does
// only because of the cases before it.
beforeEach(() => {
	minted = 0;
});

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
				// Named in letters alone and in lower case, so only the
				// addresses the live cells answer to say it is one.
				presence({
					quest: "QEST-20261201-AAAAA2",
					mission: mission("Watch signing.", "Harbor's word that it is over."),
				}),
				presence({
					quest: "QEST-20261201-AAAAA3",
					mission: { purpose: "It names no end." },
				}),
				presence({ quest: "QEST-20261201-AAAAA4", addresses: ["harbor"] }),
			],
			"kestrel",
			NONE_ASKED,
			NOW,
		).machines;

		expect(here).toMatchObject({ live: 4, stated: 2, cold: 1 });
	});

	it("leaves out a session that says it ended, so it shares no hypha with who took it up", () => {
		const counted = purposeCount(
			[
				presence({
					quest: "QEST-20261201-AAAAA1",
					ended: "2026-12-15T18:00:00.000Z",
				}),
				presence({ quest: "QEST-20261201-AAAAA1" }),
			],
			"kestrel",
			NONE_ASKED,
			NOW,
		);

		expect(counted.machines).toMatchObject([{ live: 1, shared: 0 }]);
	});

	it("leaves out a session judged gone, and says how many it left out", () => {
		const gone = presence({ quest: "QEST-20261201-AAAAA1" });
		const counted = purposeCount(
			[gone, presence({ quest: "QEST-20261201-AAAAA1" })],
			"kestrel",
			NONE_ASKED,
			NOW,
			0,
			new Set([String(gone.session)]),
		);

		expect(counted.machines).toMatchObject([{ live: 1, shared: 0 }]);
		expect(counted.left).toBe(1);
	});

	it("counts a parked cell apart from the live, sharing no quest with them", () => {
		const counted = purposeCount(
			[
				presence({ state: "parked", quest: "QEST-20261201-AAAAA1" }),
				presence({ quest: "QEST-20261201-AAAAA1" }),
			],
			"kestrel",
			NONE_ASKED,
			NOW,
		);

		expect(counted.machines).toMatchObject([{ live: 1, shared: 0 }]);
		expect(counted.parked).toBe(1);
	});

	it("counts apart a cell known only through another machine's link", () => {
		const counted = purposeCount(
			[
				presence({ quest: "QEST-20261201-AAAAA1" }),
				presence({ machine: "osprey", relayedFrom: "tern" }),
			],
			"kestrel",
			NONE_ASKED,
			NOW,
		);

		expect(counted.unread).toBe(1);
		expect(counted.machines).toMatchObject([
			{ machine: "kestrel", live: 1, unquested: 0 },
		]);
		expect(formatPurposeCount(counted)).toContain(
			"1 more cell is known here only by address, through another machine's link, with nothing of its work to read.",
		);
	});

	it("counts a session once, by its newest presence, whichever folder gave it twice", () => {
		const first = presence({
			quest: "QEST-20261201-AAAAA1",
			at: "2026-12-16T06:00:00.000Z",
		});
		const counted = purposeCount(
			[
				first,
				{
					...first,
					at: "2026-12-16T06:05:00.000Z",
					mission: mission("Make the launcher open in time."),
				},
			],
			"kestrel",
			NONE_ASKED,
			NOW,
		);

		expect(counted.machines).toMatchObject([{ live: 1, stated: 1, shared: 0 }]);
	});

	it("puts a cell whose machine says a name that can't be printed on a row of its own", () => {
		const counted = purposeCount(
			[presence({ machine: "../kestrel" })],
			"kestrel",
			NONE_ASKED,
			NOW,
		);

		expect(counted.machines.map((one) => one.machine)).toEqual(["elsewhere"]);
	});

	it("counts the cells that share a hypha, state another's purpose or have no hypha", () => {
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
			[
				null,
				[],
				{ session: "not-a-session", addresses: [], groups: [] },
				{ session: "019a0000-0000-7000-8000-000000000001" },
				"torn",
			],
			"kestrel",
			NONE_ASKED,
			NOW,
		);

		expect(counted.machines).toEqual([]);
	});
});

describe("the sessions a count leaves out as gone", () => {
	/** A census that takes as gone each presence answering to GONE01. */
	const judge = async (everyone: Census["present"]): Promise<Census> => {
		const left = (one: Census["present"][number]) =>
			one.addresses.includes("GONE01");
		return {
			present: everyone.filter((one) => !left(one)),
			gone: everyone.filter(left),
			resuming: [],
		};
	};
	const noNode = async () => undefined;

	it("names a session whose presence is judged gone, and no other", async () => {
		const gone = presence({ addresses: ["GONE01"] });

		const sessions = await sessionsGone([gone, presence()], noNode, judge);

		expect([...sessions]).toEqual([gone.session]);
	});

	it("keeps a session that another of its presences says is there", async () => {
		const gone = presence({ addresses: ["GONE01"] });

		const sessions = await sessionsGone(
			[gone, { ...gone, addresses: ["CELL09"] }],
			noNode,
			judge,
		);

		expect([...sessions]).toEqual([]);
	});

	it("judges no presence that says it ended, which the count leaves out itself", async () => {
		const judged: string[] = [];
		const there = presence();

		await sessionsGone(
			[presence({ ended: "2026-12-15T18:00:00.000Z" }), there],
			noNode,
			async (everyone) => {
				judged.push(...everyone.map((one) => one.session));
				return { present: everyone, gone: [], resuming: [] };
			},
		);

		expect(judged).toEqual([there.session]);
	});

	it("takes the machine's own answer: gone where its process is, there where it names none", async () => {
		// No process here both bears this pid and started when this says.
		const dead = presence({ owner: { pid: 4_194_303, startedAt: 1 } });

		const sessions = await sessionsGone([dead, presence()], noNode);

		expect([...sessions]).toEqual([dead.session]);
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
				{ asked: 2, askedOf: 1, said: 40, files: 2, passedOver: 0 },
				NOW,
			),
		);

		expect(section).toContain("## What Cells Are For");
		expect(section).toContain(
			"Of 2 live cells on 2 machines, 1 states what it is for and what ends it, and 1 of those in words that read cold",
		);
		expect(section).toContain("0 share a hypha with another live cell");
		expect(section).toContain("1 has no hypha");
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

		expect(section).toContain(
			"This machine's mesh holds no live cell it can read.",
		);
		expect(section).not.toContain("| Machine |");
	});

	it("says how many presences of sessions that are gone it left out", () => {
		const gone = presence();
		const section = formatPurposeCount(
			purposeCount(
				[gone, presence()],
				"kestrel",
				NONE_ASKED,
				NOW,
				0,
				new Set([String(gone.session)]),
			),
		);

		expect(section).toContain("Of 1 live cell on 1 machine");
		expect(section).toContain(
			"1 presence of a session that is gone is left out.",
		);
	});

	it("says how many cells are parked and counted apart", () => {
		const section = formatPurposeCount(
			purposeCount(
				[presence({ state: "parked" }), presence()],
				"kestrel",
				NONE_ASKED,
				NOW,
			),
		);

		expect(section).toContain("Of 1 live cell on 1 machine");
		expect(section).toContain(
			"1 more cell is parked, put down to be woken, and counted apart.",
		);
	});

	it("counts apart the cells on a machine the node can't reach, and says so", () => {
		const stating = mission("Keep the site true to what ships.");
		const counted = purposeCount(
			[
				presence({ machine: "osprey", quest: "QEST-20261201-AAAAA1" }),
				presence({ machine: "osprey", quest: "QEST-20261201-AAAAA1" }),
				presence({ machine: "skiff" }),
				presence({ quest: "QEST-20261201-AAAAA2", mission: stating }),
			],
			"kestrel",
			NONE_ASKED,
			NOW,
			0,
			new Set(),
			new Set(["osprey", "skiff"]),
		);

		expect(counted.machines).toMatchObject([
			{ machine: "kestrel", live: 1, stated: 1, shared: 0, unquested: 0 },
		]);
		expect(counted.unreachable).toEqual({ cells: 3, machines: 2 });
		expect(formatPurposeCount(counted)).toContain(
			"3 more cells are on 2 machines this machine's node can't reach, and are counted apart.",
		);
	});

	it("says one cell on one machine it can't reach in the singular", () => {
		const section = formatPurposeCount(
			purposeCount(
				[presence({ machine: "tern" }), presence()],
				"kestrel",
				NONE_ASKED,
				NOW,
				0,
				new Set(),
				new Set(["tern"]),
			),
		);

		expect(section).toContain("Of 1 live cell on 1 machine");
		expect(section).toContain(
			"1 more cell is on 1 machine this machine's node can't reach, and is counted apart.",
		);
	});

	it("says a node that listed no machines, and counts every cell as live", () => {
		const counted = purposeCount(
			[presence({ machine: "tern" }), presence()],
			"kestrel",
			NONE_ASKED,
			NOW,
			0,
			new Set(),
			"unlisted",
		);

		expect(counted.unreachable).toBeUndefined();
		expect(formatPurposeCount(counted)).toContain(
			"Of 2 live cells on 2 machines",
		);
		expect(formatPurposeCount(counted)).toContain(
			"This machine's node listed no machines, so a cell on one it can't reach is counted among the live.",
		);
	});

	it("reads the machines a node's listing says it can't reach", () => {
		const listing = JSON.stringify({
			Ok: {
				Machines: [
					{ name: "kestrel", state: "ready" },
					{ name: "osprey", state: "unreachable" },
					{ name: "skiff", state: "unreachable" },
					{ state: "unreachable" },
				],
			},
		});

		expect(unreachableIn(listing)).toEqual(new Set(["osprey", "skiff"]));
		expect(unreachableIn(undefined)).toBe("unlisted");
		expect(unreachableIn("no listing")).toBe("unlisted");
		expect(unreachableIn(JSON.stringify({ Err: "no node" }))).toBe("unlisted");
		expect(unreachableIn(JSON.stringify({ Ok: { Machines: [] } }))).toEqual(
			new Set(),
		);
	});

	it("says what it could not read as that, never as none", () => {
		const section = formatPurposeCount(
			purposeCount(
				[presence()],
				"kestrel",
				{ ...NONE_ASKED, passedOver: 2 },
				NOW,
				1,
			),
		);

		expect(section).toContain(
			"No line Joel typed in the last day could be read from this machine's record. 2 files of the record could not be read, so there may be more.",
		);
		expect(section).toContain(
			"1 mesh folder could not be listed, so there may be more cells than these.",
		);
	});
});
