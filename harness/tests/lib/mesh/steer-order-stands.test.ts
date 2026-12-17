/**
 * The two words an ordered carry that stands is written with: the time
 * it stands until, on the order, and the act that takes it back.
 */

import { describe, expect, it } from "vitest";
import { steerWakes } from "../../../lib/mesh/parked.ts";
import { steerFrom } from "../../../lib/mesh/steer.ts";
import { orderedAsWritten } from "../../../lib/mesh/steer-who.ts";

const UNTIL = "2026-12-17T07:42:00.000Z";
const ORDER = {
	act: "ordered-carry",
	to: "skiff",
	why: "kestrel is being emptied",
	by: "node@kestrel",
	from: "node@kestrel",
};

const read = (steer: object, here = "kestrel") =>
	steerFrom(JSON.stringify(steer), "f", here);

describe("an ordered carry that says how long it stands", () => {
	it("is read with the time it names", () => {
		expect(
			read({ ...ORDER, standsUntil: UNTIL })?.ordered?.standsUntil,
		).toEqual(new Date(UNTIL));
	});

	it.each([
		["none", {}],
		["words that are no time", { standsUntil: "a while" }],
		["a number", { standsUntil: 1_797_493_320_000 }],
		["true", { standsUntil: true }],
		["a year alone", { standsUntil: "2027" }],
		["a date in words", { standsUntil: "17 December 2026 07:42 UTC" }],
		["a time with no zone", { standsUntil: "2026-12-17T07:42:00" }],
	])(
		"is read as an order a refusal spends where it names %s",
		(_what, over) => {
			const ordered = read({ ...ORDER, ...over })?.ordered;

			expect(ordered?.to).toBe("skiff");
			expect(ordered?.standsUntil).toBeUndefined();
		},
	);

	it("keeps its time where a seat puts it back to start again first", () => {
		const ordered = read({ ...ORDER, standsUntil: UNTIL })?.ordered;
		if (ordered === undefined) throw new Error("no order was read");

		expect(read(orderedAsWritten(ordered))?.ordered?.standsUntil).toEqual(
			new Date(UNTIL),
		);
	});
});

describe("the steer that takes an ordered carry back", () => {
	const WITHDRAWN = {
		act: "ordered-carry-withdrawn",
		to: "skiff",
		by: "node@kestrel",
		from: "node@kestrel",
	};

	it("is read as an order withdrawn, with no reason and no act of the person's", () => {
		const steer = read(WITHDRAWN);

		expect(steer?.ordered).toEqual({
			to: "skiff",
			why: "",
			by: "node@kestrel",
			withdrawn: true,
		});
		expect(steer?.act).toBeUndefined();
		expect(steer?.text).toBe("");
	});

	it("gives no order, whatever else it says", () => {
		const ordered = read({
			...WITHDRAWN,
			why: "go after all",
			standsUntil: UNTIL,
			endedRun: true,
		})?.ordered;

		expect(ordered).toEqual({
			to: "skiff",
			why: "",
			by: "node@kestrel",
			withdrawn: true,
		});
	});

	it.each([
		["another machine's node", { by: "node@osprey", from: "node@osprey" }],
		["the person", { by: "joel", from: "joel" }],
		["a writer other than who it says ordered it", { from: "WCJQSG" }],
		["no machine", { to: "../skiff" }],
	])(
		"is no withdrawal that names this machine's node where it names %s",
		(_what, over) => {
			const steer = read({ ...WITHDRAWN, ...over });

			// Its `by` is all the ordering matches a kept order's against.
			expect(
				steer?.ordered?.withdrawn === true &&
					steer.ordered.by === "node@kestrel",
				JSON.stringify(steer),
			).toBe(false);
		},
	);

	it("wakes no parked session, which keeps no order to let go", () => {
		const steer = read(WITHDRAWN);
		if (steer === undefined) throw new Error("no steer was read");

		expect(steerWakes(steer), "a withdrawal").toBe(false);
		const order = read(ORDER);
		if (order === undefined) throw new Error("no order was read");
		expect(steerWakes(order), "an order still wakes one").toBe(true);
	});
});
