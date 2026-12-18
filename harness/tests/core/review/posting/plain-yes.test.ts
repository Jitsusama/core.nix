/**
 * A plain yes and a plain no: the words a person answers with once a
 * session has said what waits on them. On 11 December "you have my
 * word" was refused for a line that said each act; a yes is his word
 * whatever its wording, and nothing but a yes is one.
 */

import { describe, expect, it } from "vitest";
import {
	saysPlainNo,
	saysPlainYes,
	takesItsOwnYes,
	yesKey,
} from "../../../../lib/core/review/posting/plain-yes.ts";

describe("a plain yes", () => {
	it.each([
		"yes",
		"Yes.",
		"yep",
		"ok",
		"okay, do it",
		"do it",
		"go ahead",
		"go for it",
		"you have my word",
		"You have my word.",
		"yes, do all three",
		"yes please",
		"sure, go ahead",
		"approved",
		"**yes**",
		"yes, you have my word",
		"ok, do both",
		"yes, both",
		"yes, all three please",
		"yes\nplease do",
	])("is %j", (line) => {
		expect(saysPlainYes(line), line).toBe(true);
	});

	it.each([
		"",
		"thanks",
		"it",
		"yes, but wait for the checks",
		"ok, what does it change?",
		"yes?",
		"no",
		"do not",
		"don't do it",
		"ok no",
		"do the other one first",
		"yes and then close the old one",
		"> yes",
		"yes\nbut first show me the diff",
		"go ahead and do it once you have my word on the title of it",
		"merge it",
	])("is not %j", (line) => {
		expect(saysPlainYes(line), line).toBe(false);
	});

	// Our security desk and our council read the first cut on
	// 11 December: a word of thanks or of leave-taking was a yes to
	// whatever was held, a merge among it.
	it.each([
		"ok thanks",
		"good, thanks",
		"good for now",
		"ok for now",
		"ok that is all for now",
		"sounds good",
		"fine",
		"it\u2019s fine by me",
		"good on you",
		"go away",
		"agreed",
		"lgtm",
		"it works now",
		"ok i have it",
		"approve it",
		"ship it",
		"yes, just the one",
		"ok what did you find",
	])("is not the acknowledgement %j", (line) => {
		expect(saysPlainYes(line), line).toBe(false);
	});
});

/**
 * Each slip of `word` the reading knows: a letter typed again, one
 * left out, or two neighbours changed round.
 */
function slipsOf(word: string): string[] {
	const slips = new Set<string>();
	for (let at = 0; at < word.length; at++) {
		slips.add(word.slice(0, at) + word.charAt(at) + word.slice(at));
		if (word.length < 3) continue;
		slips.add(word.slice(0, at) + word.slice(at + 1));
		slips.add(
			word.slice(0, at) +
				word.charAt(at + 1) +
				word.charAt(at) +
				word.slice(at + 2),
		);
	}
	slips.delete(word);
	return [...slips];
}

/** The words that assent by themselves. */
const ASSENTS = [
	"yes",
	"yep",
	"yeah",
	"yup",
	"ok",
	"okay",
	"sure",
	"alright",
	"absolutely",
	"definitely",
	"approved",
	"confirmed",
	"granted",
	"proceed",
];

/** The slips that are words of their own, and so no yes. */
const OWN_WORDS = [
	"up",
	"sue",
	"suer",
	"approve",
	"ranted",
	"grated",
	"alight",
	"aright",
	"oaky",
];

// On 18 December Joel typed "yees" to a merge held for his word. It
// was read as any other line, which ended the wait, and the three
// plain yeses he typed after it took nothing.
describe("a yes with a slip of the fingers", () => {
	it.each([
		"yees",
		"Yees.",
		"yess",
		"yesss!",
		"yyeeess",
		"ys",
		"yse",
		"eys",
		"yeha",
		"okk",
		"okya",
		"srue",
		"alrigt",
		"absolutly",
		"definitly",
		"aproved",
		"confrimed",
		"procede",
		"yees please",
		"yees, do it",
		"ok, yess",
		"yees, both",
		"yees\nplease do",
	])("is %j", (line) => {
		expect(saysPlainYes(line), line).toBe(true);
	});

	it("is every slip of a word of assent but a word of its own", () => {
		const unheard = ASSENTS.flatMap((word) =>
			slipsOf(word).filter((slip) => !saysPlainYes(slip)),
		);

		expect([...new Set(unheard)].sort()).toEqual([...OWN_WORDS].sort());
	});

	it("is never a no, which is heard over it", () => {
		const both = ASSENTS.flatMap(slipsOf).filter((slip) => saysPlainNo(slip));

		expect(both).toEqual([]);
	});

	it.each([
		// Half of a two-letter word is no slip of it.
		"o",
		"k",
		"ko",
		// Two slips in one word are another word.
		"eyse",
		"yae",
		"aprovd",
		// Another letter in a letter's place is no slip.
		"nes",
		"yew",
		"nope",
		"nah",
		// A slip beside words that are no yes leaves them no yes.
		"yees, but wait for the checks",
		"yees?",
		"yees no",
		"ok thnaks",
		"approve it",
		"up",
		"sue",
		// A slip of a saying is not read: only a word's.
		"go ahaed",
		"do ti",
	])("is not %j", (line) => {
		expect(saysPlainYes(line), line).toBe(false);
	});
});

describe("a plain no", () => {
	it.each([
		"no",
		"No.",
		"nope",
		"wait",
		"stop",
		"not yet",
		"hold off",
		"don't",
		"do not do that",
		"never mind",
		"cancel that",
		"I said not that one",
		"ok stop",
		"ok, do not",
		"ok, hold on",
		"leave it",
		"skip that",
		"forget it",
		"no, wait for the checks to finish before you do anything to it at all",
	])("is %j", (line) => {
		expect(saysPlainNo(line), line).toBe(true);
	});

	it.each([
		"yes",
		"do it",
		"you have my word",
		"what does it change?",
		"> no",
		"the checks did not run last night and I would like to know why that was",
	])("is not %j", (line) => {
		expect(saysPlainNo(line), line).toBe(false);
	});
});

describe("what a yes to an act is kept under", () => {
	it("is the act's own for a merge, a close and a comment", () => {
		expect(yesKey("merge", "Quay/Wharf#1")).toBe("merge:quay/wharf#1");
		expect(yesKey("close", "Quay/Wharf#1")).toBe("close:quay/wharf#1");
		expect(yesKey("say", "Quay/Wharf#1")).toBe("say:quay/wharf#1");
		expect(takesItsOwnYes("merge"), "a merge").toBe(true);
	});

	it("is one for every act that lands and posts nothing", () => {
		const keys = (
			[
				"edit",
				"ready",
				"unready",
				"reviewers",
				"rerun",
				"reopen",
				"retarget",
			] as const
		).map((act) => yesKey(act, "quay/wharf#1"));

		expect(new Set(keys).size).toBe(1);
		expect(keys[0]).not.toBe(yesKey("merge", "quay/wharf#1"));
		expect(takesItsOwnYes("edit"), "an edit").toBe(false);
	});

	it("is another for another change", () => {
		expect(yesKey("merge", "quay/wharf#1")).not.toBe(
			yesKey("merge", "quay/wharf#2"),
		);
	});
});
