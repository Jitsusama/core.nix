/**
 * What a steer says of an answer kept before it was handed on: the
 * second it was given and the since of the ask it answered, read from
 * the one word `kept`, and nothing where the steer names none.
 */
import { describe, expect, it } from "vitest";
import {
	isPersonsTalk,
	steerFrom,
	steerWrittenAt,
} from "../../../lib/mesh/steer.ts";

const GIVEN = "2026-11-12T06:57:56.000Z";
const SINCE = "2026-11-12T06:40:02.000Z";
const HANDED = "2026-11-12T06:59:33.000Z";
const WANT = `question@${SINCE}`;

/** The steer a file holding `said` is read as. */
const read = (said: object) => steerFrom(JSON.stringify(said), "1-a.json");

/** An answer in words to WANT, handed at HANDED, from the person. */
const answer = { act: "answer", want: WANT, other: "yes", at: HANDED };

describe("a steer that says its answer was kept", () => {
	it("keeps the second it was given and the since of its ask", () => {
		const kept = { given: GIVEN, since: SINCE, hash: "00ff00ff00ff00ff" };
		expect(
			read({ ...answer, from: "person", kept })?.kept,
			"the hash is the daemon's, and is read past",
		).toEqual({ given: GIVEN, since: SINCE });
		expect(
			read({ text: "carry on", from: "joel", kept: { given: GIVEN } })?.kept,
			"words kept with no ask to name",
		).toEqual({ given: GIVEN });
	});

	it("reads a second written another way as the time it is", () => {
		const kept = { given: "2026-11-12T06:57:56Z", since: "not a time" };
		expect(
			read({ ...answer, kept })?.kept,
			"a since that reads as no time is left out",
		).toEqual({ given: GIVEN });
	});

	it("names none where the steer says none that reads as a time", () => {
		const none = [
			undefined,
			null,
			"2026-11-12T06:57:56.000Z",
			{},
			{ given: 1797578270434 },
			{ given: "yesterday", since: SINCE },
			{ since: SINCE, hash: "00ff00ff00ff00ff" },
		];
		for (const kept of none) {
			const steer = read({ ...answer, from: "person", kept });
			expect(steer?.act, `${JSON.stringify(kept)}: still an answer`).toBe(
				"answer",
			);
			expect(
				steer !== undefined && "kept" in steer,
				`${JSON.stringify(kept)} names no second`,
			).toBe(false);
		}
	});

	it("names none on a steer that is not the person's", () => {
		const kept = { given: GIVEN };
		for (const from of ["machine", "ABC123"]) {
			const steer = read({ text: "hello", from, kept });
			expect(steer?.text, `${from}'s words are read`).toBe("hello");
			expect(
				steer !== undefined && "kept" in steer,
				`${from} keeps no answer of the person's`,
			).toBe(false);
		}
	});

	it("changes nothing else a steer says", () => {
		const kept = { given: GIVEN, since: SINCE };
		const plain = read({ ...answer, from: "person", raised: 3 });
		const said = read({ ...answer, from: "person", raised: 3, kept });
		expect(said, "the answer is as it was, but for the word").toEqual({
			...plain,
			kept,
		});
		const talk = read({ text: "merge it", from: "joel", at: HANDED, kept });
		expect(talk && isPersonsTalk(talk), "their talk is their talk").toBe(true);
		expect(
			talk && steerWrittenAt(talk, Date.parse(HANDED) + 1000),
			"when it was written stays what `at` and its name say",
		).toBe(new Date(1).toISOString());
	});
});
