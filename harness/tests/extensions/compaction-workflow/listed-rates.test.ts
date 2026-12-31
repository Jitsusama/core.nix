/**
 * A Claude Code model newer than pi's price list reports every rate
 * zero; it is weighed at listed Anthropic rates so the trigger can
 * still compact ahead.
 */

import type { Api, Model } from "@earendil-works/pi-ai";
import { describe, expect, it } from "vitest";
import { ratesOf } from "../../../extensions/compaction-workflow/listed-rates.ts";

const zero = { input: 0, output: 0, cacheRead: 0, cacheWrite: 0 };
const opus = { input: 4, output: 20, cacheRead: 0.2, cacheWrite: 5 };
const fable51 = { input: 10, output: 50, cacheRead: 0.25, cacheWrite: 12.5 };
const fable5 = { input: 10, output: 50, cacheRead: 1, cacheWrite: 12.5 };

const model = (provider: string, id: string, cost: typeof zero) =>
	({ provider, id, cost }) as unknown as Model<Api>;

const listed = [
	model("anthropic", "claude-fable-5", fable5),
	model("anthropic", "claude-fable-5-1", fable51),
	model("anthropic", "claude-opus-5-5", opus),
];
const catalogue = {
	getAll: () => listed,
	find: (provider: string, id: string) =>
		listed.find((m) => m.provider === provider && m.id === id),
};

describe("the rates a model is weighed at", () => {
	it("keeps a model's own rates where it has a cache read price", () => {
		const own = { ...opus, input: 3 };
		expect(
			ratesOf(model("claude-code", "claude-opus-5-5", own), catalogue),
		).toBe(own);
	});

	it("takes the listed rates of the same model where its own are zero", () => {
		expect(
			ratesOf(model("claude-code", "claude-opus-5-5", zero), catalogue),
		).toBe(opus);
	});

	it("takes the newest listed model of its family where it is newer than the list", () => {
		expect(
			ratesOf(model("claude-code", "claude-fable-5-2", zero), catalogue),
		).toBe(fable51);
	});

	it("keeps its zeros where nothing of its family is listed, so nothing is guessed", () => {
		expect(ratesOf(model("claude-code", "default", zero), catalogue)).toBe(
			zero,
		);
	});
});
