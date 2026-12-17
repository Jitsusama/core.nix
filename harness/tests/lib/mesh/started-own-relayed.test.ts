/**
 * A start a cell asked on another machine names that cell, whole.
 *
 * Such a start is counted toward nobody on the machine it lands on, so
 * its node names the cell only in the ask it relays: on 17 December ten
 * of ten hyphae such starts made on one machine named the cell that
 * asked and no cell they split from. The cell and its time are read from
 * that ask, by the reading the hypha's asker takes.
 */

import { describe, expect, it } from "vitest";
import { cellStartedWholeIn } from "../../../lib/mesh/started-own.ts";

const HASH = "a".repeat(64);
const AT = 1_796_763_809_000;

/** What a node answers of a start it counted toward CELL42 on its own machine. */
const whole = (more: object = {}) => ({
	Ok: {
		StartedOwn: {
			held: "hold-7",
			by: { cell: "CELL42" },
			at: AT + 40,
			asked_of: { address: "CELL42", at: AT + 40, words: HASH, joined: 0 },
			...more,
		},
	},
});

/** An ask a cell made on osprey, as the node that took its start says it. */
const over = { by: { cell: "CELL77" }, at: AT, words: HASH, from: "osprey" };

/** A start taken over a relay from osprey and counted toward nobody. */
const relayed = (asked: unknown = over, more: object = {}) =>
	whole({ by: "unknown", asked, relayed_from: "osprey", ...more });

describe("a start a cell asked on another machine, as a node's answer says it whole", () => {
	it("names the cell a relayed ask names, and when the node that counted it did", () => {
		expect(cellStartedWholeIn(relayed())).toEqual({
			cell: "CELL77",
			at: AT,
			unasked: true,
		});
	});

	it("names the cell the start was counted toward before one a relayed ask names", () => {
		const both = whole({ asked: over, relayed_from: "osprey" });

		expect(cellStartedWholeIn(both)).toEqual({
			cell: "CELL42",
			at: AT + 40,
			unasked: true,
		});
	});

	it("says a person's word stands beside a relayed cell's where its session said they are behind it", () => {
		expect(cellStartedWholeIn(relayed(over, { behind: true }))).toEqual({
			cell: "CELL77",
			at: AT,
			unasked: false,
		});
	});

	it("names a relayed cell and no time where its ask says none a date holds", () => {
		const said = cellStartedWholeIn(relayed({ ...over, at: "now" }));

		expect(said).toEqual({ cell: "CELL77", unasked: true });
	});

	it.each([
		[
			"no machine relayed the start",
			relayed(over, { relayed_from: undefined }),
		],
		["another machine relayed it", relayed(over, { relayed_from: "tern" })],
		["the ask names no machine", relayed({ ...over, from: undefined })],
		[
			"the ask names the cell by what no session answers to",
			relayed({ ...over, by: { cell: "ABC" } }),
		],
		[
			"the ask names the cell by the person's own name",
			relayed({ ...over, by: { cell: "person" } }),
		],
		["the person asked over the relay", relayed({ ...over, by: "person" })],
	])(
		"is no start of a cell's where it was counted toward nobody and %s",
		(_why, answer) => {
			expect(cellStartedWholeIn(answer)).toBeUndefined();
		},
	);
});
