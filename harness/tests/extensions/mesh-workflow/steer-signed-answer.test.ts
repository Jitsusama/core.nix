/**
 * Whose answer an open ask takes. An ask takes an answer as its
 * person's, with no word of who gave it, so one that somebody else
 * signed is given to none: the inbox reads no answer a cell or the
 * machine signed to an ask of the person's (lib/mesh/steer.ts), and the
 * same is held where an answer is given.
 */

import { afterEach, describe, expect, it } from "vitest";
import {
	ANSWER_GONE,
	answerSteered,
} from "../../../extensions/mesh-workflow/steer.ts";
import { withSession } from "../../../lib/core/session/index.ts";
import {
	forgetWants,
	type GivenAnswer,
	sessionWants,
	wantId,
} from "../../../lib/internal/session/wants.ts";

const AT = new Date("2026-11-12T06:00:00.000Z");
const WANT = wantId("question", AT.toISOString());

describe("an answer somebody else signed", () => {
	afterEach(() => forgetWants());

	/** An ask open in session `s1`, and every answer it took. */
	function open(): { taken: GivenAnswer[]; lower: () => void } {
		const taken: GivenAnswer[] = [];
		const lower = withSession("s1", () =>
			sessionWants().raise("question", "Keep the bar?", AT, {
				choices: [{ value: "keep", label: "Keep it" }],
				take: (given) => taken.push(given),
			}),
		);
		return { taken, lower };
	}

	it.each(["P9R1KI", "machine"])(
		"gives an open ask no answer that %s signed",
		(from) => {
			const { taken, lower } = open();
			const told: string[] = [];

			const took = answerSteered(
				{
					text: "",
					act: "answer",
					from,
					want: WANT,
					given: { value: "keep" },
					file: "f",
				},
				"s1",
				(text) => told.push(text),
			);

			expect(took, "taken").toBe(false);
			expect(taken, "the ask took it as the person's").toEqual([]);
			expect(told, "the window says it was lost").toEqual([ANSWER_GONE]);
			lower();
		},
	);

	// How a secret ask sent home ended is the home node's to say.
	it("gives a secret ask sent home the machine's word of how it ended", () => {
		const taken: GivenAnswer[] = [];
		const lower = withSession("s1", () =>
			sessionWants().raise("secret-ask", "A secret for one command", AT, {
				choices: [],
				allowOther: true,
				take: (given) => taken.push(given),
			}),
		);
		const told: string[] = [];

		const took = answerSteered(
			{
				text: "",
				act: "answer",
				from: "machine",
				by: "mycelium",
				want: wantId("secret-ask", AT.toISOString()),
				given: { other: '{"state":"refused"}' },
				file: "f",
			},
			"s1",
			(text) => told.push(text),
		);

		expect(took, "taken").toBe(true);
		expect(taken).toEqual([{ other: '{"state":"refused"}' }]);
		expect(told).toEqual([]);
		lower();
	});
});
