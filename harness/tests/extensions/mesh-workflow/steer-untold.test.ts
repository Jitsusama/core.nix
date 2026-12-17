/**
 * An answer to an ask that stands and could tell nobody of it.
 *
 * An ask's `take` that reads the answer and finds nothing to tell
 * its session through keeps nothing of it, and what it answers still
 * stands. Such an answer was said taken, so the person's list read
 * "Taken" over a row that never left. It is now said failed, with a
 * why that says the row still waits and to answer it again.
 */

import { afterEach, describe, expect, it } from "vitest";
import {
	ANSWER_OVER,
	ANSWER_UNREAD,
	ANSWER_UNTOLD,
	answerSteered,
	HELD_OVER,
	HELD_UNREAD,
	HELD_UNTOLD,
	OVER,
	steerText,
} from "../../../extensions/mesh-workflow/steer.ts";
import { withSession } from "../../../lib/core/session/index.ts";
import { GONE, UNREAD, UNTOLD } from "../../../lib/internal/session/took.ts";
import {
	forgetWants,
	sessionWants,
	wantId,
} from "../../../lib/internal/session/wants.ts";

const AT = new Date("2026-11-12T06:00:00.000Z");
const WANT = wantId("approval", AT.toISOString());

describe("the person's own words to an asking that was over by then", () => {
	afterEach(() => forgetWants());

	it("reach the session as their line, said written to an asking that was over", () => {
		const lower = withSession("s1", () =>
			sessionWants().raise("question", "Keep the bar?", AT, {
				choices: [{ value: "keep", label: "Keep it" }],
				allowOther: true,
				take: () => GONE,
			}),
		);
		const told: string[] = [];
		const handed: unknown[][] = [];

		const took = answerSteered(
			{
				text: "",
				act: "answer",
				from: "person",
				want: wantId("question", AT.toISOString()),
				given: { other: "Keep it, and say why." },
				file: "f",
			},
			"s1",
			(text) => told.push(text),
			(words, to) => handed.push([words, to]),
		);

		expect(took, "taken, as a line").toBe(true);
		expect(handed).toEqual([["Keep it, and say why.", OVER]]);
		expect(told, "nothing is said lost").toEqual([]);
		lower();
	});

	it.each([
		["a pick to it", GONE, { value: "keep" }, HELD_OVER, ANSWER_OVER],
		[
			"their words to an ask that read them as none of its answers",
			UNREAD,
			{ other: "Keep it, and say why." },
			HELD_UNREAD,
			ANSWER_UNREAD,
		],
	])("%s stays failed, handed to nobody", (_, became, given, window, why) => {
		const lower = withSession("s1", () =>
			sessionWants().raise("question", "Keep the bar?", AT, {
				choices: [{ value: "keep", label: "Keep it" }],
				allowOther: true,
				take: () => became,
			}),
		);
		const told: (string | undefined)[][] = [];
		const handed: unknown[][] = [];

		const took = answerSteered(
			{
				text: "",
				act: "answer",
				from: "person",
				want: wantId("question", AT.toISOString()),
				given,
				file: "f",
			},
			"s1",
			(text, onTheirList) => told.push([text, onTheirList]),
			(words, to) => handed.push([words, to]),
		);

		expect(took, "taken").toBe(false);
		expect(handed).toEqual([]);
		expect(told).toEqual([[window, why]]);
		lower();
	});

	it("are framed as their word, and as no answer to what the session asks now", () => {
		const text = steerText(
			{ text: "Keep it, and say why.", file: "f" },
			{ busy: false },
			{ to: OVER },
		);

		expect(text).toMatch(
			/written to an ask of yours that was over by the time/u,
		);
		expect(text).toMatch(/not as the answer to anything you ask now/u);
		expect(text.endsWith("]\n\nKeep it, and say why."), text).toBe(true);
	});
});

describe("an answer its ask read and could tell nobody of", () => {
	afterEach(() => forgetWants());

	it("is not taken, and its why says the row still waits", () => {
		const lower = withSession("s1", () =>
			sessionWants().raise("approval", "Held for your word: a merge", AT, {
				choices: [{ value: "yes", label: "Merge it" }],
				take: () => UNTOLD,
			}),
		);
		const told: (string | undefined)[][] = [];

		const took = answerSteered(
			{
				text: "",
				act: "answer",
				want: WANT,
				given: { value: "yes" },
				file: "f",
			},
			"s1",
			(text, onTheirList) => told.push([text, onTheirList]),
		);

		expect(took, "taken").toBe(false);
		expect(told).toEqual([[HELD_UNTOLD, ANSWER_UNTOLD]]);
		expect(ANSWER_UNTOLD).toMatch(
			/nothing took the answer.*still waits.*again/u,
		);
		lower();
	});

	it.each([
		[GONE, HELD_OVER, ANSWER_OVER, /did nothing/u],
		[
			UNREAD,
			HELD_UNREAD,
			ANSWER_UNREAD,
			/nothing took the answer.*still waits/u,
		],
	])(
		"is not taken where its ask says %s, and its why says what became of it",
		(became, window, why, says) => {
			const lower = withSession("s1", () =>
				sessionWants().raise("approval", "Held for your word: a merge", AT, {
					choices: [{ value: "yes", label: "Merge it" }],
					take: () => became,
				}),
			);
			const told: (string | undefined)[][] = [];

			const took = answerSteered(
				{
					text: "",
					act: "answer",
					want: WANT,
					given: { value: "yes" },
					file: "f",
				},
				"s1",
				(text, onTheirList) => told.push([text, onTheirList]),
			);

			expect(took, "taken").toBe(false);
			expect(told).toEqual([[window, why]]);
			expect(why).toMatch(says);
			lower();
		},
	);
});
