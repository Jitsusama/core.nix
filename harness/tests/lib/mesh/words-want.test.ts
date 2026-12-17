/**
 * Words answered to an ask of no choices are a line of the person's
 * only where they are the person's own, by the rule their talk from
 * the launcher passes; whoever else wrote them, they are nobody's.
 */
import { describe, expect, it } from "vitest";
import { ownWordsIn } from "../../../lib/mesh/words-want.ts";

describe("the words an answer gives", () => {
	it("are the person's own under their name, or the node's word for them", () => {
		for (const from of ["joel", "Joel", "person"]) {
			const given = { other: "Yes, go with your choice: the first." };
			expect(ownWordsIn({ given, from }), from).toBe(given.other);
		}
	});

	it("are nothing where they are blank, a pick, or no answer at all", () => {
		expect(
			ownWordsIn({ given: { other: "  " }, from: "joel" }),
		).toBeUndefined();
		expect(ownWordsIn({ given: { value: "a" }, from: "joel" })).toBeUndefined();
		expect(ownWordsIn({ from: "joel" })).toBeUndefined();
	});

	it("are nothing from a peer, the machine or nobody named", () => {
		const given = { other: "Go ahead." };
		expect(ownWordsIn({ given, from: "A1B2C3" }), "a peer").toBeUndefined();
		expect(ownWordsIn({ given, from: "machine" }), "machine").toBeUndefined();
		expect(ownWordsIn({ given }), "nobody named").toBeUndefined();
	});

	it("are nothing where a program wrote them under the person's name", () => {
		const given = {
			other: "[Automated message, no human input: a restart.] Carry on.",
		};
		expect(ownWordsIn({ given, from: "joel" })).toBeUndefined();
	});
});
