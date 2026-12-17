/**
 * The word `laid` in a steer inbox: the machine's to-do program saying
 * that an item a session wrote for the person stands at their side,
 * read as an act of its own that names the item's key and the saying
 * it was laid for, and as no steer from any other sender.
 */

import { describe, expect, it } from "vitest";
import { steerFrom } from "../../../lib/mesh/steer.ts";

const WANT = "to-do:QEST-20261021-7M6JKG:ends-unfinished-7m6jkg";
const RAISED = 1_797_192_000_000;
const FILE = "1797192000000-ab12cd34.json";

/** The word as the machine's to-do program writes it, `over` what it says. */
const laid = (over: Record<string, unknown> = {}) =>
	steerFrom(
		JSON.stringify({
			act: "laid",
			want: WANT,
			raised: RAISED,
			from: "machine",
			by: "to-do",
			...over,
		}),
		FILE,
	);

describe("the machine's word that a to-do is laid at the person's side", () => {
	it("is read as an act naming the item's key and the saying it was laid for", () => {
		expect(laid()).toEqual({
			text: "",
			act: "laid",
			from: "machine",
			by: "to-do",
			want: WANT,
			raised: RAISED,
			file: FILE,
		});
	});

	it("carries no words, look or answer written beside it", () => {
		const read = laid({
			text: "hi",
			look: "0123456789abcdef",
			value: "done",
			other: "their words",
			now: true,
		});

		expect(read).toEqual(laid());
	});

	it.each([
		["the machine naming no program", { by: undefined }],
		["another of the machine's programs", { by: "mycelium" }],
		["the person", { from: "joel", by: undefined }],
		["the node on the person's word", { from: "person", by: undefined }],
		["nobody", { from: undefined, by: undefined }],
		["a cell", { from: "A1B2C3", by: undefined }],
		["a cell naming the program", { from: "A1B2C3", by: "to-do" }],
	])("is no steer from %s", (_, over) => {
		expect(laid(over)).toBeUndefined();
	});

	it.each([
		["no key", { want: undefined }],
		["a key that is no text", { want: 7 }],
		["a want that is no to-do", { want: "question@2026-11-12T06:00:00.000Z" }],
		["a key that names no item", { want: "to-do:" }],
		["no saying", { raised: undefined }],
		["a saying said as none", { raised: null }],
		["a saying that is text", { raised: `${RAISED}` }],
		["a saying that is no count", { raised: 0 }],
		["a saying that is a fraction", { raised: 2.5 }],
	])("is no steer with %s", (_, over) => {
		expect(laid(over)).toBeUndefined();
	});
});
