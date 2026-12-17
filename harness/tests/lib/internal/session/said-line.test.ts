/**
 * When a log last holds a line the person said. What counts as such a
 * line is held in tests/extensions/standing-widget/told.test.ts, by
 * the strip that first read it.
 */

import { describe, expect, it } from "vitest";
import { automatedText } from "../../../../lib/internal/automated.ts";
import { ownWordsAsk } from "../../../../lib/internal/quest/sessions/necromass.ts";
import { personLastWroteAt } from "../../../../lib/internal/session/said-line.ts";
import { RESUMED_TEXT } from "../../../../lib/mesh/steer.ts";

const user = (content: unknown) => ({
	type: "message",
	message: { role: "user", content },
});

describe("personLastWroteAt", () => {
	const dated = (content: unknown, timestamp: unknown) => ({
		...user(content),
		timestamp,
	});
	const WROTE = "2026-12-11T09:30:00.000Z";
	const AFTER = "2026-12-11T11:00:00.000Z";

	it("is the date of the last line a person wrote, and nothing where none is dated", () => {
		const harness = automatedText("background work", "j1 exited 0");
		expect(
			personLastWroteAt([
				dated("first", "2026-12-11T08:00:00.000Z"),
				dated("second", WROTE),
				dated(harness, "2026-12-11T10:00:00.000Z"),
			]),
		).toBe(Date.parse(WROTE));
		expect(personLastWroteAt([dated(harness, WROTE)])).toBe(undefined);
		expect(personLastWroteAt([user("undated")]), "no date").toBe(undefined);
		expect(personLastWroteAt([dated("odd", "noon")]), "no date read").toBe(
			undefined,
		);
	});

	// An old log holds a peer's steer with no header over it, which reads
	// as a person's words and is none of the person's own.
	it("passes over a steer somebody else wrote, though no header says so", () => {
		const steer =
			"[ABC123 is asking from outside this window: answer first, in a line or two, then do what is asked.]\n\nwho holds the lock?";
		expect(personLastWroteAt([dated("mine", WROTE), dated(steer, AFTER)])).toBe(
			Date.parse(WROTE),
		);
	});

	// Both come as a user's message under no header, and neither is a
	// word of theirs: a session ended an hour after they left it would
	// else say they wrote in it as it ended.
	it.each([
		["the ask a session is sent as its quest ends", ownWordsAsk("its quest")],
		["the sentence a bare Resume writes", RESUMED_TEXT],
	])("passes over %s", (_what, harness) => {
		expect(
			personLastWroteAt([dated("mine", WROTE), dated(harness, AFTER)]),
		).toBe(Date.parse(WROTE));
		expect(personLastWroteAt([dated(harness, AFTER)])).toBe(undefined);
	});

	it("reads a date as a count of milliseconds or a zoned time, and no other", () => {
		expect(personLastWroteAt([dated("x", Date.parse(WROTE))])).toBe(
			Date.parse(WROTE),
		);
		expect(
			personLastWroteAt([dated("x", "2026-12-11T09:30:00")]),
			"no zone",
		).toBe(undefined);
		expect(personLastWroteAt([dated("x", "0")]), "a bare count").toBe(
			undefined,
		);
		expect(personLastWroteAt([dated("x", Number.NaN)])).toBe(undefined);
	});
});
