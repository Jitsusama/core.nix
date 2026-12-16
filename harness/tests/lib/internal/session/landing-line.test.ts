/**
 * The one rule a landing's line for the person is held to.
 *
 * WCJQSG, the person's steward, 16 December: "he came back to dozens
 * of landing lines that open «Nothing to see or try» or «Merged
 * only»". Of the 110 lines sessions wrote for their merges in the
 * three days before, 88 opened with a status word: 52 with Merged and
 * 36 with Nothing.
 */

import { describe, expect, it } from "vitest";
import {
	NOTHING_FOR_PERSON,
	saysNothing,
	statusOpening,
} from "../../../../lib/internal/session/landing-line.ts";

describe("the status word a landing's line opens with", () => {
	it.each([
		[
			"Merged only, not on your laptop yet: once an update carries it, a moved session keeps its files.",
			"Merged",
		],
		["Nothing to see or try: a test's name changed.", "Nothing"],
		["landed: the bar keeps its branch", "landed"],
		["  Merged.", "Merged"],
		["Merged with the one before it; nothing to try.", "Merged"],
		["Nothing he can see yet: a review round keeps its files.", "Nothing"],
	])("is named of %j", (line, word) => {
		expect(statusOpening(line), "the word it opens with").toBe(word);
	});

	it.each([
		["Type /harness to read which code a session runs."],
		["The status bar keeps the branch at narrow widths."],
		["Mergers of two cells now keep both records."],
		["Landed rows keep their place when one is read."],
		["Landed's rows keep their place when one is read."],
		["Nothing rings twice when the agents daemon restarts."],
		["Merged changes leave For You once they are read."],
		[NOTHING_FOR_PERSON],
		[""],
	])("is none of %j, which opens with what they see or do", (line) => {
		expect(statusOpening(line), "no status word opens it").toBeUndefined();
	});
});

describe("a line that says nothing changes for the person", () => {
	it.each([["nothing"], ["Nothing"], ["  nothing.  "]])(
		"is %j, the one word",
		(line) => {
			expect(saysNothing(line), "it says nothing changes").toBe(true);
		},
	);

	it.each([
		["Nothing to see or try."],
		["Nothing for you: a test's name changed."],
		["nothing much"],
		[""],
		[undefined],
	])("is not %j, which says more or less than the word", (line) => {
		expect(saysNothing(line), "it is not the one word").toBe(false);
	});
});
