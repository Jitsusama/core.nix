/**
 * Whether words a session quotes came in to it: a line a person wrote
 * or a peer's message, since a time.
 */

import { describe, expect, it } from "vitest";
import { wordCameIn } from "../../../../lib/internal/session/word-came-in.ts";

const SINCE = "2026-12-16T06:00:00.000Z";
const LATER = "2026-12-16T06:05:00.000Z";
const EARLIER = "2026-12-16T05:55:00.000Z";

const typed = (text: string, timestamp: string) => ({
	type: "message",
	timestamp,
	message: { role: "user", content: [{ type: "text", text }] },
});

const heard = (content: string, timestamp: string) => ({
	type: "custom_message",
	customType: "mesh",
	content,
	timestamp,
});

describe("a word a session quotes", () => {
	it("came in where a line a person wrote since holds it word for word", () => {
		const log = [typed("stop that and hold the gate instead", LATER)];

		expect(
			wordCameIn(log, SINCE, "hold the gate instead"),
			"a span of a typed line",
		).toBe(true);
	});

	it("came in where a peer's message since holds it", () => {
		const log = [
			heard(
				"Mesh message [ab12cd34] (pivot) from KESTREL to @OSPREY at 06:05:\n\nKeep the net green, not the gate.",
				LATER,
			),
		];

		expect(
			wordCameIn(log, SINCE, "Keep the net green, not the gate."),
			"a span of a peer's message",
		).toBe(true);
	});

	it("reads through breaks, runs of blanks, case and the quote marks around it", () => {
		const log = [typed("Hold   the gate\ninstead, please", LATER)];

		expect(
			wordCameIn(log, SINCE, '  "hold the Gate instead" '),
			"the same words, spaced and cased otherwise",
		).toBe(true);
		expect(
			wordCameIn(log, SINCE, "«hold the gate instead»"),
			"the same words in guillemets",
		).toBe(true);
	});

	it("did not where the words were said before the time", () => {
		const log = [typed("hold the gate instead", EARLIER)];

		expect(
			wordCameIn(log, SINCE, "hold the gate instead"),
			"a line from before the mission was stated",
		).toBe(false);
	});

	it("did not where only the session itself or the harness said them", () => {
		const log = [
			{
				type: "message",
				timestamp: LATER,
				message: {
					role: "assistant",
					content: [{ type: "text", text: "hold the gate instead" }],
				},
			},
			{
				type: "message",
				timestamp: LATER,
				message: { role: "toolResult", content: "hold the gate instead" },
			},
			typed(
				"[Automated message, no human input: background work is reporting.] hold the gate instead",
				LATER,
			),
			{
				type: "custom_message",
				customType: "quest-mission",
				content: "hold the gate instead",
				timestamp: LATER,
			},
		];

		expect(
			wordCameIn(log, SINCE, "hold the gate instead"),
			"its own reply, a tool's answer, the harness's turn and a standing context",
		).toBe(false);
	});

	it("did not where nothing is quoted, or what is quoted reads nowhere", () => {
		const log = [typed("hold the gate instead", LATER)];

		expect(wordCameIn(log, SINCE, "  "), "a blank quote").toBe(false);
		expect(wordCameIn(log, SINCE, '""'), "quote marks alone").toBe(false);
		expect(
			wordCameIn(log, SINCE, "hold the net instead"),
			"words nobody said",
		).toBe(false);
	});

	it("reads an entry dated by a count of milliseconds", () => {
		const log = [
			{
				...typed("hold the gate instead", LATER),
				timestamp: Date.parse(LATER),
			},
		];

		expect(
			wordCameIn(log, SINCE, "hold the gate instead"),
			"a line dated by a number",
		).toBe(true);
	});

	it("takes an entry with no date it can read as said before", () => {
		const log = [
			{ ...typed("hold the gate instead", LATER), timestamp: "soon" },
		];

		expect(
			wordCameIn(log, SINCE, "hold the gate instead"),
			"a line that can't be dated",
		).toBe(false);
	});
});
