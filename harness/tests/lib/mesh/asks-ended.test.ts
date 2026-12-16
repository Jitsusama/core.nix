/**
 * The line a hypha's Journey keeps of what its cell asked the person
 * as its session ended for good.
 */

import { describe, expect, it } from "vitest";
import { asksEndedLine, asksNamed } from "../../../lib/mesh/asks-ended.ts";

const HELD = {
	kind: "approval",
	said: "Held for your word: conclude the tide table",
	since: "2026-12-16T16:36:30.000Z",
} as const;

const ASKED = {
	kind: "question",
	said: "Which ferry?",
	since: "2026-12-16T17:24:20.000Z",
} as const;

describe("what a session asked its person, as it ends for good", () => {
	it("names each ask in its own words and since when, to the minute", () => {
		expect(asksNamed([HELD, ASKED])).toBe(
			"«Held for your word: conclude the tide table» (asked 2026-12-16T16:36Z) | «Which ferry?» (asked 2026-12-16T17:24Z)",
		);
	});

	it("says which cell ended, how many it asked and why they left the list", () => {
		expect(asksEndedLine("SKIFF1", [HELD])).toBe(
			"Its cell SKIFF1 ended for good while it asked the person 1 thing, which left their list with it, since no session is left to take an answer: «Held for your word: conclude the tide table» (asked 2026-12-16T16:36Z).",
		);
		expect(asksEndedLine("SKIFF1", [HELD, ASKED])).toContain(
			"asked the person 2 things",
		);
	});

	it("keeps no line where it asked nothing", () => {
		expect(asksEndedLine("SKIFF1", [])).toBeUndefined();
	});
});
