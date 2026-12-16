/**
 * Who said words a session quotes, where they came in to it: the
 * person in a line they wrote, or a peer in a message, since a time.
 */

import { describe, expect, it } from "vitest";
import {
	THE_PERSON,
	wordCameIn,
} from "../../../../lib/internal/session/word-came-in.ts";
import { RESUMED_TEXT } from "../../../../lib/mesh/steer.ts";

const SINCE = "2026-12-16T06:00:00.000Z";
const LATER = "2026-12-16T06:05:00.000Z";
const EARLIER = "2026-12-16T05:55:00.000Z";
const WORD = "hold the gate instead";

const typed = (text: string, timestamp: string) => ({
	type: "message",
	timestamp,
	message: { role: "user", content: [{ type: "text", text }] },
});

/**
 * A delivery of one message of KESTREL's as a log keeps it: the text
 * the session was shown, with the harness's words around the peer's,
 * and the message itself beside it.
 */
const heard = (text: string, timestamp: string) => ({
	type: "custom_message",
	customType: "mesh",
	content: `Mesh message [ab12cd34] (pivot) from KESTREL to @OSPREY at 06:05:\n\n${text}\n\nA pivot: your orchestrator changes what you are doing. Put down what it names and take up what it says.\n\nAt a glance, other peers' work: SKIFF said to rebuild the net instead.\nThis peer had said: "I would rather keep the gate".`,
	details: { messages: [{ from: "KESTREL", text }] },
	timestamp,
});

describe("a word a session quotes", () => {
	it("came in from the person where a line they wrote since holds it word for word", () => {
		const log = [typed(`stop that and ${WORD}`, LATER)];

		expect(wordCameIn(log, SINCE, WORD)).toBe(THE_PERSON);
	});

	it("came in from a peer where a message of theirs since holds it", () => {
		const log = [heard("Keep the net green, not the gate.", LATER)];

		expect(wordCameIn(log, SINCE, "Keep the net green, not the gate.")).toBe(
			"KESTREL",
		);
	});

	it("reads through breaks, runs of blanks, case and the quote marks around it", () => {
		const log = [typed("Hold   the gate\ninstead, please", LATER)];

		expect(wordCameIn(log, SINCE, '  "hold the Gate instead" ')).toBe(
			THE_PERSON,
		);
		expect(wordCameIn(log, SINCE, "«hold the gate instead»")).toBe(THE_PERSON);
	});

	it("did not where the words were said before the time", () => {
		const log = [typed(WORD, EARLIER)];

		expect(wordCameIn(log, SINCE, WORD)).toBeUndefined();
	});

	it("did not where only the session itself or the harness said them", () => {
		const log = [
			{
				type: "message",
				timestamp: LATER,
				message: {
					role: "assistant",
					content: [{ type: "text", text: WORD }],
				},
			},
			{
				type: "message",
				timestamp: LATER,
				message: { role: "toolResult", content: WORD },
			},
			typed(
				`[Automated message, no human input: background work is reporting.] ${WORD}`,
				LATER,
			),
			{
				type: "custom_message",
				customType: "quest-mission",
				content: WORD,
				timestamp: LATER,
			},
		];

		expect(
			wordCameIn(log, SINCE, WORD),
			"its own reply, a tool's answer, the harness's turn and a standing context",
		).toBeUndefined();
	});

	it("did not where the harness wrote them under no header", () => {
		const log = [
			typed(RESUMED_TEXT, LATER),
			typed(
				"This session is being ended (its quest concluded): say in your own words what it leaves.",
				LATER,
			),
		];

		expect(
			wordCameIn(log, SINCE, "carry on where you left off"),
			"what a session reads when it is resumed",
		).toBeUndefined();
		expect(
			wordCameIn(log, SINCE, "say in your own words what it leaves"),
			"what a session is asked as it is ended",
		).toBeUndefined();
	});

	it("did not where only the words shown around a peer's message hold them", () => {
		const log = [heard("Keep the net green, not the gate.", LATER)];

		expect(
			wordCameIn(log, SINCE, "take up what it says"),
			"what the harness says of a pivot",
		).toBeUndefined();
		expect(
			wordCameIn(log, SINCE, "rebuild the net instead"),
			"another peer's work at a glance",
		).toBeUndefined();
		expect(
			wordCameIn(log, SINCE, "I would rather keep the gate"),
			"the session's own words said back to it",
		).toBeUndefined();
		expect(
			wordCameIn([{ ...heard(WORD, LATER), details: undefined }], SINCE, WORD),
			"a delivery that keeps no message beside its text",
		).toBeUndefined();
	});

	it("did not where nothing is quoted, too little is, or what is quoted reads nowhere", () => {
		const log = [typed(WORD, LATER)];

		expect(wordCameIn(log, SINCE, "  "), "a blank quote").toBeUndefined();
		expect(wordCameIn(log, SINCE, '""'), "quote marks alone").toBeUndefined();
		expect(wordCameIn(log, SINCE, "the gate"), "two words").toBeUndefined();
		expect(
			wordCameIn(log, SINCE, "hold the net instead"),
			"words nobody said",
		).toBeUndefined();
	});

	it("reads an entry dated by a count of milliseconds", () => {
		const log = [{ ...typed(WORD, LATER), timestamp: Date.parse(LATER) }];

		expect(wordCameIn(log, SINCE, WORD)).toBe(THE_PERSON);
	});

	it("takes an entry with no date it can read as said before", () => {
		const log = [{ ...typed(WORD, LATER), timestamp: "soon" }];

		expect(wordCameIn(log, SINCE, WORD)).toBeUndefined();
	});
});
