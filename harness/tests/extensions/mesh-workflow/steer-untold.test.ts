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
	ANSWER_UNTOLD,
	answerSteered,
	HELD_UNTOLD,
} from "../../../extensions/mesh-workflow/steer.ts";
import { withSession } from "../../../lib/core/session/index.ts";
import { UNTOLD } from "../../../lib/internal/session/took.ts";
import {
	forgetWants,
	sessionWants,
	wantId,
} from "../../../lib/internal/session/wants.ts";

const AT = new Date("2026-11-12T06:00:00.000Z");
const WANT = wantId("approval", AT.toISOString());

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
});
