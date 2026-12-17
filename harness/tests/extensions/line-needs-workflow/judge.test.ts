/**
 * Two models judge a line: the light one reads every line, the
 * session's own only a line the light one would send, and both must
 * say it asks beyond. A model that can't be asked leaves the line
 * unjudged, never sent.
 */

import { describe, expect, it } from "vitest";
import {
	type Complete,
	JUDGE_WITHIN_MS,
	judgeLine,
	lightModel,
} from "../../../extensions/line-needs-workflow/judge.ts";
import type { CompletionRegistry } from "../../../lib/completion/index.ts";
import { JUDGE_SYSTEM } from "../../../lib/mesh/line-judge.ts";

const registry: CompletionRegistry = {
	getAvailable: () => [],
	find: () => undefined,
	getApiKeyAndHeaders: async () => ({ ok: true }),
};

const OWN = { provider: "osprey", id: "deep-1" };
const LIGHT = { provider: "osprey", id: "light-1" };
const JUDGED = {
	title: "Mend the Skiff's Rudder",
	at: "2026-12-16T04:25:10.000Z",
	words: "cells should end themselves when their work is done",
};

const BEYOND = '{"beyond": true, "about": "cells ending themselves"}';
const WITHIN = '{"beyond": false, "about": ""}';

/** A backend that answers each model as `answers` says, noting who was asked. */
function backend(answers: Record<string, string | Error | undefined>) {
	const asked: {
		model?: string;
		reasoning?: string;
		system: string;
		exact?: boolean;
	}[] = [];
	const complete: Complete = async (_registry, request) => {
		asked.push({
			model: request.model,
			reasoning: request.reasoning,
			system: request.systemPrompt,
			...(request.exact !== undefined && { exact: request.exact }),
		});
		const answer = answers[request.model ?? ""];
		if (answer instanceof Error) throw answer;
		return answer === undefined
			? { ok: false, text: "", error: "504 from the gateway" }
			: {
					ok: true,
					text: answer,
					provider: request.provider,
					model: request.model,
				};
	};
	return { asked, complete };
}

describe("judging a line with two models", () => {
	it("keeps a line the light model keeps, and asks nobody else", async () => {
		const { asked, complete } = backend({ "light-1": WITHIN });

		const judgement = await judgeLine(
			JUDGED,
			{ light: LIGHT, own: OWN },
			registry,
			complete,
		);

		expect(judgement).toEqual({
			judged: true,
			verdict: { beyond: false, about: "" },
			by: ["osprey/light-1"],
		});
		expect(asked.map(({ model }) => model)).toEqual(["light-1"]);
	});

	it("sends a line both say asks beyond, about what the session's own model said", async () => {
		const { complete } = backend({
			"light-1": '{"beyond": true, "about": "cells"}',
			"deep-1": BEYOND,
		});

		const judgement = await judgeLine(
			JUDGED,
			{ light: LIGHT, own: OWN },
			registry,
			complete,
		);

		expect(judgement).toEqual({
			judged: true,
			verdict: { beyond: true, about: "cells ending themselves" },
			by: ["osprey/light-1", "osprey/deep-1"],
		});
	});

	it("keeps a line the session's own model keeps, whatever the light one said", async () => {
		const { complete } = backend({ "light-1": BEYOND, "deep-1": WITHIN });

		const judgement = await judgeLine(
			JUDGED,
			{ light: LIGHT, own: OWN },
			registry,
			complete,
		);

		expect(judgement).toMatchObject({
			judged: true,
			verdict: { beyond: false },
		});
	});

	it("asks the session's own model alone where there is no lighter one", async () => {
		const { asked, complete } = backend({ "deep-1": BEYOND });

		const judgement = await judgeLine(JUDGED, { own: OWN }, registry, complete);

		expect(judgement).toMatchObject({ judged: true, by: ["osprey/deep-1"] });
		expect(asked).toHaveLength(1);
	});

	it("asks the session's own model where the light one gave no verdict", async () => {
		const { complete } = backend({ "light-1": undefined, "deep-1": WITHIN });
		const both = { light: LIGHT, own: OWN };

		const judgement = await judgeLine(JUDGED, both, registry, complete);

		expect(judgement).toEqual({
			judged: true,
			verdict: { beyond: false, about: "" },
			by: ["osprey/deep-1"],
		});
	});

	it("asks each to think a little, with the judge's own instructions", async () => {
		const { asked, complete } = backend({
			"light-1": BEYOND,
			"deep-1": BEYOND,
		});

		await judgeLine(JUDGED, { light: LIGHT, own: OWN }, registry, complete);

		expect(asked).toEqual([
			// `exact`: the prompt holds the person's line, so it goes to the
			// model named or to none.
			{ model: "light-1", reasoning: "low", system: JUDGE_SYSTEM, exact: true },
			{ model: "deep-1", reasoning: "low", system: JUDGE_SYSTEM, exact: true },
		]);
	});

	it.each([
		["gave no answer", undefined, "osprey/deep-1 gave no answer: 504"],
		[
			"threw",
			new Error("socket closed"),
			"osprey/deep-1 failed: socket closed",
		],
		["answered with no verdict", "It asks beyond.", "answered with no verdict"],
	])(
		"leaves a line unjudged where the session's own model %s",
		async (_how, answer, why) => {
			const { complete } = backend({ "light-1": BEYOND, "deep-1": answer });

			const judgement = await judgeLine(
				JUDGED,
				{ light: LIGHT, own: OWN },
				registry,
				complete,
			);

			expect(judgement).toMatchObject({
				judged: false,
				why: expect.stringContaining(why),
			});
		},
	);

	it("takes no verdict from a model that answered in the asked one's place", async () => {
		const complete: Complete = async () => ({
			ok: true,
			text: BEYOND,
			provider: "osprey",
			model: "other-1",
		});

		const judgement = await judgeLine(JUDGED, { own: OWN }, registry, complete);

		expect(judgement).toEqual({
			judged: false,
			why: "osprey/deep-1 could not be asked",
		});
	});

	it("holds each model to a bound", async () => {
		let signal: AbortSignal | undefined;
		const complete: Complete = async (_registry, request) => {
			signal = request.signal;
			return { ok: true, text: WITHIN, provider: "osprey", model: "deep-1" };
		};

		await judgeLine(JUDGED, { own: OWN }, registry, complete);

		expect(signal).toMatchObject({ aborted: false });
		expect(JUDGE_WITHIN_MS).toBeLessThanOrEqual(30_000);
	});
});

describe("the model that reads every line first", () => {
	const cost = (cacheRead: number) => ({
		input: cacheRead * 10,
		output: cacheRead * 50,
		cacheRead,
		cacheWrite: cacheRead * 12,
	});
	const models = [
		{ id: "deep-1", provider: "osprey", cost: cost(1.5) },
		{ id: "mid-1", provider: "osprey", cost: cost(0.3) },
		{ id: "light-1", provider: "osprey", cost: cost(0.1) },
		{ id: "tiny-1", provider: "tern", cost: cost(0.01) },
	];

	it("is the cheapest of the session's own provider", () => {
		expect(lightModel(models, OWN)).toEqual(LIGHT);
	});

	it("is none where the session's own model is the cheapest", () => {
		expect(lightModel(models, LIGHT)).toBeUndefined();
	});

	it("is none where the provider lists no model with a price", () => {
		expect(lightModel([{ id: "deep-1", provider: "osprey" }], OWN)).toBe(
			undefined,
		);
	});

	it("is none for a session still on a kind of work, whose provider lists only kinds that price nothing", () => {
		const kinds = [
			{ id: "find", provider: "role", cost: cost(0) },
			{ id: "build", provider: "role", cost: cost(0) },
		];
		expect(
			lightModel([...models, ...kinds], { provider: "role", id: "find" }),
		).toBeUndefined();
	});

	it("is the one the machine's config names, of any provider", () => {
		expect(
			lightModel(models, OWN, { provider: "tern", model: "tiny-1" }),
		).toEqual({ provider: "tern", id: "tiny-1" });
	});
});
