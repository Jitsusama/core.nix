/**
 * Which of the person's kinds of notice a session says its own look
 * or landing is. What a landing carries of it is held beside the
 * landing's other cases (landings.test.ts).
 *
 * Joel, 15 December, of the page that says only what waits on him
 * rings: "let's build it and iterate as we go along". The page: "A
 * session says which kind each of its things is, and your laptop
 * works out the kind of everything else." Its one unknown is whether
 * sessions will call too much of their own news important, so the
 * words that teach the kinds are held here on both sides.
 */
import { describe, expect, it } from "vitest";
import {
	isSaidNoticeKind,
	NOTICE_KIND_WORDS,
	SAID_NOTICE_KINDS,
} from "../../../../lib/internal/session/notice-kind.ts";

describe("the kinds a session may say", () => {
	it("are important, interest and none, in the words every record uses", () => {
		expect(SAID_NOTICE_KINDS).toEqual(["important", "interest", "none"]);
	});

	// Needs is worked out from what a thing is (a want, a look with
	// choices, a ready wait), so the count he reads as waiting on him
	// means one thing.
	it("never include needs, which is worked out and not said", () => {
		expect(isSaidNoticeKind("needs"), "needs, said by a session").toBe(false);
		expect(isSaidNoticeKind("urgent"), "a word no record uses").toBe(false);
		expect(isSaidNoticeKind(undefined), "nothing said").toBe(false);
		for (const kind of SAID_NOTICE_KINDS)
			expect(isSaidNoticeKind(kind), kind).toBe(true);
	});
});

describe("the words that teach when each kind is said", () => {
	// The surprise is important: what he will meet today without
	// looking for it, as a change to what every session runs on or to
	// how his machines or his sessions behave.
	it("keep important to what they meet today unlooked for and would be surprised by", () => {
		expect(NOTICE_KIND_WORDS).toContain(
			"important only where they will meet it today without looking for it and would otherwise be surprised: a change to what every session runs on, or to how their machines or their sessions behave;",
		);
	});

	// The offer is interest: the page's table puts a thing to try under
	// might interest you, where it waits until he likes.
	it("say a thing they may try when they like is interest, not important", () => {
		expect(NOTICE_KIND_WORDS).toContain(
			"interest for a result to look at or a thing they may try when they like;",
		);
		expect(
			/important[^;]*\btry\b/.test(NOTICE_KIND_WORDS),
			"a thing to try, taught as important",
		).toBe(false);
	});

	it("say a report of finished work is none", () => {
		expect(NOTICE_KIND_WORDS).toMatch(/none for a report of finished work$/);
	});
});
