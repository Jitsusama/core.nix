import { describe, expect, it } from "vitest";
import {
	choiceFrom,
	choiceSaid,
} from "../../../../lib/internal/session/want-choice.ts";

const CHANGE = "https://harbour.example/wren/oars/pull/12";

describe("a want's choice read from outside", () => {
	it("reads its value, label and description", () => {
		expect(
			choiceFrom({ value: "yes", label: "Yes", description: "Go on." }),
		).toEqual({ value: "yes", label: "Yes", description: "Go on." });
	});

	it("reads what a press on it bids", () => {
		expect(
			choiceFrom({
				value: "Post It",
				label: "Post It",
				bid: { change: CHANGE, mode: "post" },
			}),
		).toEqual({
			value: "Post It",
			label: "Post It",
			bid: { change: CHANGE, mode: "post" },
		});
	});

	it.each([
		["a mode no press bids", { change: CHANGE, mode: "show" }],
		["a field beside the two", { change: CHANGE, mode: "post", by: "x" }],
		["no change", { mode: "post" }],
		["words", "post"],
	])("keeps the choice and drops a bid that is %s", (_, bid) => {
		expect(choiceFrom({ value: "Post It", label: "Post It", bid })).toEqual({
			value: "Post It",
			label: "Post It",
		});
	});

	it.each([
		["nothing", null],
		["words", "yes"],
		["a choice with no label", { value: "yes" }],
		["a choice whose value is no text", { value: 1, label: "Yes" }],
	])("reads %s as no choice", (_, one) => {
		expect(choiceFrom(one)).toBeUndefined();
	});
});

describe("a want's choice said on the bus", () => {
	it("says its own fields and nothing beside", () => {
		const held = {
			value: "Post It",
			label: "Post It",
			bid: { change: CHANGE, mode: "post" as const },
			resolve: () => {},
		};
		expect(choiceSaid(held)).toEqual({
			value: "Post It",
			label: "Post It",
			bid: { change: CHANGE, mode: "post" },
		});
	});

	it("says no description or bid where the choice has none", () => {
		expect(Object.keys(choiceSaid({ value: "yes", label: "Yes" }))).toEqual([
			"value",
			"label",
		]);
	});
});
