import { describe, expect, it } from "vitest";
import { choicesKept } from "../../../../lib/mesh/looks/choice.ts";

const CHANGE = "https://harbour.example/wren/oars/pull/12";

describe("the choices a look's file keeps", () => {
	it("keeps each label as its own value, trimmed", () => {
		expect(choicesKept({ choices: [" Keep It ", "Roll It Back"] })).toEqual([
			{ value: "Keep It", label: "Keep It" },
			{ value: "Roll It Back", label: "Roll It Back" },
		]);
	});

	it("keeps what follows each choice, in step", () => {
		expect(
			choicesKept({
				choices: ["Keep It", "Roll It Back"],
				follows: [" It stays as it is. ", ""],
			}),
		).toEqual([
			{ value: "Keep It", label: "Keep It", follows: "It stays as it is." },
			{ value: "Roll It Back", label: "Roll It Back" },
		]);
	});

	it("keeps what a press on a choice bids, where the pointing says one", () => {
		expect(
			choicesKept({
				choices: ["Post It", "Don't Post It", "Later"],
				bids: [
					{ change: CHANGE, mode: "post" },
					{ change: CHANGE, mode: "decline" },
					undefined,
				],
			}),
		).toEqual([
			{
				value: "Post It",
				label: "Post It",
				bid: { change: CHANGE, mode: "post" },
			},
			{
				value: "Don't Post It",
				label: "Don't Post It",
				bid: { change: CHANGE, mode: "decline" },
			},
			{ value: "Later", label: "Later" },
		]);
	});

	it("keeps none for a pointing that offers none", () => {
		expect(choicesKept({})).toEqual([]);
	});
});
