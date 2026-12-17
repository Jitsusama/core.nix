import { describe, expect, it } from "vitest";
import {
	layCost,
	sayLayCost,
} from "../../../../lib/internal/cache/lay-cost.ts";

/**
 * What a lay costs a running session is read from two requests: the
 * last it sent before the restart and the first it sends after. The
 * shapes here are the ones measured on 16 December 2026: a tool hidden
 * from the middle of the list, a cache asked for an hour where it was
 * asked for five minutes, and a restart that only added messages.
 */

const HOUR = { type: "ephemeral", ttl: "1h" };
const FIVE = { type: "ephemeral" };

const tool = (name: string, more: object = {}) => ({
	name,
	description: `The ${name} tool.`,
	input_schema: { type: "object" },
	...more,
});

const said = (role: string, text: string, more: object = {}) => ({
	role,
	content: [{ type: "text", text, ...more }],
});

/** A request with these tools, marked as pi marks one, kept for `life`. */
function request(
	names: readonly string[],
	messages: readonly unknown[],
	life: object = HOUR,
) {
	return {
		model: "a-model",
		thinking: { type: "adaptive" },
		system: [{ type: "text", text: "You are pi.", cache_control: life }],
		tools: names.map((name, at) =>
			tool(name, at === names.length - 1 ? { cache_control: life } : {}),
		),
		messages,
	};
}

const NAMES = ["read", "bash", "quest", "work"];
const first = [said("user", "first", { cache_control: HOUR })];
const next = [
	said("user", "first"),
	said("assistant", "ok"),
	said("user", "second", { cache_control: HOUR }),
];

describe("what a lay costs a running session", () => {
	it("is nothing where its next request leads as its last did", () => {
		const cost = layCost(request(NAMES, first), request(NAMES, next));

		expect(cost.reasons).toEqual([]);
		expect(sayLayCost(cost)).toBe(
			"Laying this keeps a running session's cache: its next request leads with the same 4 tools, system prompt and 1 message as its last, and asks for the same cache life.",
		);
	});

	it("is its cache where a tool leaves the list", () => {
		const cost = layCost(
			request(NAMES, first),
			request(["read", "bash", "work"], next),
		);

		expect(sayLayCost(cost)).toBe(
			"Laying this will cost every running session its cache: the tools that lead its request lose quest, tool 3 of 4, so each tool after it moves.",
		);
	});

	it("is its cache where a tool joins the list", () => {
		const cost = layCost(
			request(["read", "bash", "work"], first),
			request(NAMES, next),
		);

		expect(cost.reasons).toEqual([
			"the tools that lead its request gain quest, tool 3 of 4, so each tool after it moves",
		]);
	});

	it("is its cache where a tool is declared otherwise", () => {
		const after = request(NAMES, next);
		const cost = layCost(request(NAMES, first), {
			...after,
			tools: after.tools.map((declared) =>
				declared.name === "bash"
					? { ...declared, description: "Runs a command." }
					: declared,
			),
		});

		expect(cost.reasons).toEqual([
			"the tools that lead its request declare bash otherwise, tool 2 of 4",
		]);
	});

	it("is its cache where the tools come in another order", () => {
		const cost = layCost(
			request(NAMES, first),
			request(["read", "quest", "bash", "work"], next),
		);

		expect(cost.reasons).toEqual([
			"the tools that lead its request come in another order from tool 2 of 4, quest where bash was",
		]);
	});

	it("is its cache where it asks for another cache life", () => {
		const cost = layCost(
			request(NAMES, [said("user", "first", { cache_control: FIVE })], FIVE),
			request(NAMES, next),
		);

		expect(sayLayCost(cost)).toBe(
			"Laying this will cost every running session its cache: it asks for its cache to be kept 1h where it asked 5m, and the provider reads what was written under another life only for a request that adds nothing.",
		);
	});

	it("is nothing where the same system prompt goes as two blocks", () => {
		const after = request(NAMES, next);
		const cost = layCost(request(NAMES, first), {
			...after,
			system: [
				{ type: "text", text: "You are", cache_control: HOUR },
				{ type: "text", text: " pi.", cache_control: HOUR },
			],
		});

		expect(cost.reasons).toEqual([]);
	});

	it("is its cache where the system prompt differs", () => {
		const after = request(NAMES, next);
		const cost = layCost(request(NAMES, first), {
			...after,
			system: [{ type: "text", text: "You are py.", cache_control: HOUR }],
		});

		expect(cost.reasons).toEqual([
			"its system prompt differs from character 10 of 11",
		]);
	});

	it("is its conversation's where a message it sent differs", () => {
		const cost = layCost(request(NAMES, first), {
			...request(NAMES, next),
			messages: [said("user", "fist"), ...next.slice(1)],
		});

		expect(cost.reasons).toEqual([
			"message 1 of the 1 it had sent differs, so the conversation from there is written again",
		]);
	});

	it("is its conversation's where it sends fewer messages", () => {
		const cost = layCost(request(NAMES, next), request(NAMES, first));

		expect(cost.reasons).toEqual([
			"message 2 of the 3 it had sent differs, so the conversation from there is written again",
		]);
	});

	it("is its cache where it asks another model", () => {
		const cost = layCost(request(NAMES, first), {
			...request(NAMES, next),
			model: "another-model",
		});

		expect(cost.reasons).toEqual([
			"it asks another-model where it asked a-model, and a cache is one model's",
		]);
	});

	it("is its conversation's where it asks for thinking otherwise", () => {
		const cost = layCost(request(NAMES, first), {
			...request(NAMES, next),
			thinking: { type: "enabled", budget_tokens: 1024 },
		});

		expect(cost.reasons).toEqual([
			"it asks for thinking otherwise, and the provider reads no conversation cached under another",
		]);
	});

	it("names each reason, the head's first", () => {
		const cost = layCost(
			request(NAMES, [said("user", "first", { cache_control: FIVE })], FIVE),
			request(["read", "bash", "work"], next),
		);

		expect(sayLayCost(cost)).toBe(
			"Laying this will cost every running session its cache: the tools that lead its request lose quest, tool 3 of 4, so each tool after it moves; it asks for its cache to be kept 1h where it asked 5m, and the provider reads what was written under another life only for a request that adds nothing.",
		);
	});

	it("is its cache where its next request marks nothing to be cached", () => {
		const unmarked = JSON.parse(
			JSON.stringify(request(NAMES, next), (key, held) =>
				key === "cache_control" ? undefined : held,
			),
		);

		expect(layCost(request(NAMES, first), unmarked).reasons).toEqual([
			"it marks nothing to be cached where it marked for 1h, and the provider reads a cache only where a request marks one",
		]);
	});

	it("is its cache where it sends a part this doesn't know otherwise", () => {
		const cost = layCost(request(NAMES, first), {
			...request(NAMES, next),
			tool_choice: { type: "any" },
		});

		expect(cost.reasons).toEqual([
			"it sends tool_choice otherwise, and nothing here says a cache outlives that",
		]);
	});

	it("is nothing where only what no cache is kept under differs", () => {
		const cost = layCost(
			{ ...request(NAMES, first), max_tokens: 8000, metadata: { user: "a" } },
			{ ...request(NAMES, next), max_tokens: 16000, stream: true },
		);

		expect(cost.reasons).toEqual([]);
	});

	it.each([
		["before", undefined, request(NAMES, next)],
		["before", { tools: [] }, request(NAMES, next)],
		["before", { messages: [] }, request(NAMES, next)],
		["after", request(NAMES, first), "nothing"],
		["after", request(NAMES, first), { messages: "none" }],
	])(
		"is not said where what it sent %s the restart is no request",
		(when, before, after) => {
			const cost = layCost(before, after);

			expect(cost.unread).toBe(
				`what it sent ${when} the restart reads as no request a session sends`,
			);
			expect(sayLayCost(cost)).toBe(
				`Nothing says whether laying this keeps a running session's cache: what it sent ${when} the restart reads as no request a session sends.`,
			);
		},
	);
});
