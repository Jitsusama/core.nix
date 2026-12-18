/**
 * A look raised as a want says which lay it is in its ask, so what
 * keeps the person's answer for a look they have not been heard on
 * can't hand it to a later look in the same words. A look laid before
 * looks carried one says the ask it always said, at a start too: a
 * want whose ask changed under it would stand again as new.
 */

import { afterEach, describe, expect, it, vi } from "vitest";
import {
	forgetLookEnder,
	forgetLookTeller,
	raiseLook,
	raiseStanding,
} from "../../../extensions/mesh-workflow/look-want.ts";
import type { WantEvent } from "../../../lib/internal/session/wants.ts";
import { bound, lookAt } from "./support/looks.ts";

const choices = [
	{ value: "go", label: "Merge It", follows: "It merges." },
	{ value: "wait", label: "Leave It" },
];

afterEach(() => {
	vi.useRealTimers();
	forgetLookTeller();
	forgetLookEnder();
});

/** The ask of the newest approval said standing. */
function asked(heard: readonly WantEvent[]) {
	const said = heard.at(-1);
	if (!(said && "since" in said)) throw new Error("none stands");
	return said.ask;
}

describe("the lay a look's want says", () => {
	it("is the look's own, so two looks in the same words say different asks", () => {
		const one = bound();
		const other = bound();
		const target = "https://example.test/tour";

		raiseLook(
			lookAt(target, { choices, lay: "0123456789ab" }),
			one.tell,
			one.wants,
		);
		raiseLook(
			lookAt(target, { choices, lay: "ba9876543210" }),
			other.tell,
			other.wants,
		);

		expect(asked(one.heard)?.lay).toBe("0123456789ab");
		expect(asked(other.heard)?.lay).toBe("ba9876543210");
	});

	it("is left out for a look laid before looks carried one, raised at a start, its ask byte for byte the same", () => {
		// The clock moves between the two wants, as it does on a loaded
		// machine: each ask names its raising, counted on from when its
		// wants began, so wants begun by the clock say two asks here.
		vi.useFakeTimers({ toFake: ["Date"] });
		vi.setSystemTime(new Date("2026-12-02T16:30:00.000Z"));
		const older = bound();
		vi.setSystemTime(new Date("2026-12-02T16:30:00.001Z"));
		const newer = bound();
		const look = lookAt("https://example.test/tour", { choices });

		raiseStanding([look], older.tell, older.wants);
		raiseStanding([{ ...look, lay: "0123456789ab" }], newer.tell, newer.wants);

		const { lay, ...rest } = asked(newer.heard) ?? {};
		expect(lay).toBe("0123456789ab");
		expect(JSON.stringify(asked(older.heard))).toBe(JSON.stringify(rest));
	});

	it("is not said where the record's is no twelve hex", () => {
		const { heard, wants, tell } = bound();

		raiseLook(
			lookAt("https://example.test/tour", { choices, lay: "not a lay" }),
			tell,
			wants,
		);

		expect("lay" in (asked(heard) ?? {}), "a lay was said").toBe(false);
	});
});
