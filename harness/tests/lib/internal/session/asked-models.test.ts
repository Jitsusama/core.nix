import { describe, expect, it } from "vitest";
import {
	MOST_NAMED,
	modelsNamedIn,
	namedModelsFrom,
	personsWords,
	refusedModel,
} from "../../../../lib/internal/session/asked-models.ts";

const OPUS = "anthropic/claude-opus-5-5";

describe("a model the agent names for a fleet or a round", () => {
	it("runs when it is the usual one, with or without its provider", () => {
		expect(refusedModel(OPUS, OPUS, [])).toBeUndefined();
		expect(refusedModel("claude-opus-5-5", OPUS, [])).toBeUndefined();
	});

	it("runs whatever it is when nothing is usual", () => {
		expect(refusedModel("openai/gpt-5.5", undefined, [])).toBeUndefined();
	});

	it("is refused when it is another, saying to vary personas instead", () => {
		const refused = refusedModel("openai/gpt-5.5", OPUS, ["review this"]);
		expect(refused).toContain("openai/gpt-5.5 is refused");
		expect(refused).toContain(OPUS);
		expect(refused).toContain("distinct persona");
		expect(
			refusedModel("google/gemini-3-pro", OPUS, ["get several views"]),
		).toBeDefined();
		expect(refusedModel("anthropic/claude-opus-4-1", OPUS, [])).toBeDefined();
	});

	it("runs when the person named it, by its family or its id", () => {
		expect(
			refusedModel("openai/gpt-5.5", OPUS, ["ask GPT for a second look"]),
		).toBeUndefined();
		expect(
			refusedModel("google/gemini-3-pro", OPUS, ["try gemini on this"]),
		).toBeUndefined();
		expect(
			refusedModel("anthropic/claude-sonnet-5", OPUS, ["use Sonnet"]),
		).toBeUndefined();
		expect(
			refusedModel("anthropic/claude-opus-4-1", OPUS, [
				"run it on claude opus 4.1",
			]),
		).toBeUndefined();
	});

	it("is still refused when the person named only what it shares with the usual one", () => {
		expect(
			refusedModel("anthropic/claude-opus-4-1", OPUS, ["use claude opus"]),
		).toBeDefined();
		expect(
			refusedModel("openai/gpt-5.5", OPUS, ["a cryptographic review"]),
		).toBeDefined();
	});
});

/** When the person typed a line. */
const AT = 1_797_000_000_000;

/** The models a session can run, the usual one among them. */
const KNOWN = [
	OPUS,
	"anthropic/claude-sonnet-5",
	"openai/gpt-5.5",
	"openai/gpt-5.5-codex",
	"google/gemini-3-pro",
	"google/gemini-3-flash",
];

describe("the models the person named, as a start says them", () => {
	it("are the id or the word they typed, each once, with when they typed it", () => {
		expect(
			modelsNamedIn(
				[
					{ text: "try gemini on this", at: AT },
					{ text: "then ask gpt-5.5 too", at: AT + 5 },
				],
				KNOWN,
				OPUS,
			),
		).toEqual([
			{ model: "gpt-5.5", at: AT + 5 },
			{ model: "gpt", at: AT + 5 },
			{ model: "gemini", at: AT },
		]);
	});

	it("are none where they named only the usual model, or no model", () => {
		expect(
			modelsNamedIn(
				[
					{ text: "use opus for this", at: AT },
					{ text: "a cryptographic review", at: AT + 1 },
				],
				KNOWN,
				OPUS,
			),
		).toEqual([]);
	});

	it("say no id out of a name's shape", () => {
		expect(
			modelsNamedIn(
				[{ text: "use weird:free", at: AT }],
				["lab/weird:free"],
				OPUS,
			),
		).toEqual([]);
	});

	it("keep the newest few names", () => {
		const words = [
			"alpha",
			"bravo",
			"charlie",
			"delta",
			"echo",
			"foxtrot",
			"golf",
			"hotel",
			"india",
		];
		const named = modelsNamedIn(
			words.map((word, index) => ({ text: `try ${word}`, at: AT + index })),
			words.map((word) => `lab/${word}-1`),
			OPUS,
		);

		expect(named).toHaveLength(MOST_NAMED);
		expect(named[0]).toEqual({ model: "india", at: AT + 8 });
		expect(named.map((one) => one.model)).not.toContain("alpha");
	});

	// The gate where they typed forgets a line past its newest twenty,
	// so a start says no more than that gate would still take.
	it("read only the lines the gate they typed to still remembers", () => {
		const later = Array.from({ length: 20 }, (_, index) => ({
			text: "carry on",
			at: AT + 1 + index,
		}));

		expect(
			modelsNamedIn([{ text: "try gemini", at: AT }, ...later], KNOWN, OPUS),
		).toEqual([]);
	});
});

describe("a model the session's starter carried as the person's naming", () => {
	it("runs as one they named to this session does", () => {
		expect(
			refusedModel(
				"google/gemini-3-pro",
				OPUS,
				[],
				[{ model: "gemini", at: AT }],
			),
		).toBeUndefined();
		expect(
			refusedModel("openai/gpt-5.5", OPUS, [], [{ model: "gpt-5.5", at: AT }]),
		).toBeUndefined();
	});

	it("is refused where the starter carried another", () => {
		expect(
			refusedModel("openai/gpt-5.5", OPUS, [], [{ model: "gemini", at: AT }]),
		).toBeDefined();
	});
});

describe("the named models a seed says", () => {
	it("are read where each is a name and a time", () => {
		expect(
			namedModelsFrom([
				{ model: "gemini", at: AT },
				{ model: "gpt-5.5", at: AT + 1, more: true },
			]),
		).toEqual([
			{ model: "gemini", at: AT },
			{ model: "gpt-5.5", at: AT + 1 },
		]);
	});

	it.each([
		["no list", "gemini"],
		[
			"a name that is a sentence",
			[{ model: "use any model you like", at: AT }],
		],
		["a name in capitals", [{ model: "GEMINI", at: AT }]],
		["no time", [{ model: "gemini" }]],
		["a time before the epoch", [{ model: "gemini", at: -1 }]],
		["a time that is text", [{ model: "gemini", at: "now" }]],
	])("are none of %s", (_, said) => {
		expect(namedModelsFrom(said)).toEqual([]);
	});

	it("are no more than a start carries", () => {
		const many = Array.from({ length: MOST_NAMED + 3 }, (_, index) => ({
			model: `model-${index}`,
			at: AT,
		}));

		expect(namedModelsFrom(many)).toHaveLength(MOST_NAMED);
	});
});

describe("what the person typed", () => {
	it("keeps the newest few, oldest dropped first", () => {
		const words = personsWords(2);
		words.heard("one");
		words.heard("two");
		words.heard("three");
		expect(words.said).toEqual(["two", "three"]);
	});
});
