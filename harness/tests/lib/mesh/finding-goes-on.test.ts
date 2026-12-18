/**
 * Where a finding for a cell no presence holds goes on by itself, and
 * the sentences its sender and its reader are told.
 */

import { describe, expect, it } from "vitest";
import {
	goesOn,
	sentOnLead,
	wentOnSaid,
} from "../../../lib/mesh/finding-goes-on.ts";
import type { KnownCell } from "../../../lib/mesh/known-cell.ts";

const NOW = new Date("2026-12-18T03:20:00.000Z");

/** A cell whose hypha is sealed, with no other cell on it. */
const ended: KnownCell = {
	address: "ZQ7K2M",
	hypha: {
		id: "QEST-20261217-ZQ7K2M",
		title: "Count the Sends Refused",
		status: "concluded",
	},
	on: [],
};

describe("where a finding for a cell no presence holds goes on", () => {
	it("is the other cells showing a presence on its hypha", () => {
		const on = goesOn({ ...ended, on: ["XP2B6K", "P9R1KI"] }, [], NOW);

		expect(on).toMatchObject({ to: ["XP2B6K", "P9R1KI"] });
		expect(on).not.toHaveProperty("about");
	});

	it("leaves out a cell the same send was written to", () => {
		const cell = { ...ended, on: ["XP2B6K", "P9R1KI"] };

		expect(goesOn(cell, ["XP2B6K"], NOW)).toMatchObject({ to: ["P9R1KI"] });
		expect(goesOn(cell, ["XP2B6K", "P9R1KI"], NOW)).toBeUndefined();
	});

	it("is a need about its hypha's title where no cell is on it", () => {
		expect(goesOn(ended, [], NOW)).toMatchObject({
			to: [],
			about: "Count the Sends Refused",
		});
	});

	it("is a need about the finding's own words where the title only says its id", () => {
		const untitled = {
			...ended,
			hypha: { id: "QEST-20261217-ZQ7K2M", title: "QEST-20261217-ZQ7K2M" },
		};
		const { hypha: _none, ...unrecorded } = ended;

		expect(goesOn(untitled, [], NOW)).not.toHaveProperty("about");
		expect(goesOn(unrecorded, [], NOW)).not.toHaveProperty("about");
	});

	it("is nowhere while its cell is being carried", () => {
		const carried: KnownCell = {
			address: "ZQ7K2M",
			hypha: { id: "QEST-20261217-ZQ7K2M", status: "active" },
			machine: "kestrel",
			went: true,
			carried: { to: "osprey", since: "2026-12-18T03:10:00.000Z" },
			on: ["XP2B6K"],
		};

		expect(goesOn(carried, [], NOW)).toBeUndefined();
		// Past the hour a carry is said as under way for, it goes on.
		const later = new Date("2026-12-18T05:00:00.000Z");
		expect(goesOn(carried, [], later)).toMatchObject({ to: ["XP2B6K"] });
	});
});

describe("what a finding that went on says", () => {
	it("tells its reader whom it was addressed to and that hypha", () => {
		const on = goesOn({ ...ended, on: ["XP2B6K"] }, [], NOW);

		expect(on && sentOnLead(on)).toBe(
			"The mesh sent this finding on: it was addressed to ZQ7K2M, which no session goes by now, and its hypha is QEST-20261217-ZQ7K2M.",
		);
	});

	it("tells its sender why no session answers, then the cells it went to", () => {
		const on = goesOn({ ...ended, on: ["XP2B6K", "P9R1KI"] }, [], NOW);

		expect(on && wentOnSaid(on, NOW)).toBe(
			"no session goes by ZQ7K2M: its cell ended. This finding went on by itself to XP2B6K and P9R1KI, which show a presence on its hypha QEST-20261217-ZQ7K2M «Count the Sends Refused».",
		);
	});

	it("tells its sender the need and the hypha it is about", () => {
		const on = goesOn(ended, [], NOW);

		expect(on && wentOnSaid(on, NOW)).toBe(
			"no session goes by ZQ7K2M: its cell ended. This finding went on by itself to need, about its hypha QEST-20261217-ZQ7K2M «Count the Sends Refused», which no other live cell shows a presence on.",
		);
	});

	it("says a need about its own words where no hypha's record is its own", () => {
		const on = goesOn(
			{ address: "ZQ7K2M", machine: "osprey", went: true, on: [] },
			[],
			NOW,
		);

		expect(on && sentOnLead(on)).toBe(
			"The mesh sent this finding on: it was addressed to ZQ7K2M, which no session goes by now.",
		);
		expect(on && wentOnSaid(on, NOW)).toBe(
			"osprey, the machine ZQ7K2M was last on, tells of no session by that address here: its cell ended, or osprey is stopped or out of reach. This finding went on by itself to need, about its own words.",
		);
	});
});
