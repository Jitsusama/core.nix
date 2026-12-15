/**
 * Which of the person's kinds of notice a session says its own look
 * or landing is, and what a landing carries of it.
 *
 * Joel, 15 December, of the page that says only what waits on him
 * rings: "let's build it and iterate as we go along". The page: "A
 * session says which kind each of its things is, and your laptop
 * works out the kind of everything else." Its one unknown is whether
 * sessions will call too much of their own news important, so the
 * words that teach the kinds are held here on both sides.
 */
import { EventEmitter } from "node:events";
import { describe, expect, it } from "vitest";
import {
	isLanding,
	type Landing,
	onLanded,
	SESSION_LANDED,
	sayLanded,
} from "../../../../lib/internal/session/landings.ts";
import {
	isSaidNoticeKind,
	NOTICE_KIND_WORDS,
	SAID_NOTICE_KINDS,
} from "../../../../lib/internal/session/notice-kind.ts";

const noon = Date.parse("2026-12-15T12:00:00.000Z");

/** A bus as pi's: emit and on, with a disposer. */
function bus() {
	const emitter = new EventEmitter();
	return {
		emit: (channel: string, data: unknown) => emitter.emit(channel, data),
		on: (channel: string, handler: (data: unknown) => void) => {
			emitter.on(channel, handler);
			return () => emitter.off(channel, handler);
		},
	};
}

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

describe("a landing's kind of notice", () => {
	it("is carried as noticeKind when its session says one", () => {
		const events = bus();
		const heard: Landing[] = [];
		onLanded(events, (one) => heard.push(one));

		sayLanded(
			events,
			{
				ref: "core.nix#12316",
				what: "Raise no want for a closing question",
				person: "A reply that only ends on a question no longer rings.",
				noticeKind: "important",
			},
			noon,
		);

		expect(heard).toEqual([
			expect.objectContaining({
				ref: "core.nix#12316",
				noticeKind: "important",
			}),
		]);
	});

	// Unmarked writes nothing, so its reader works one out by what the
	// thing is, and a landing kept before landings said one reads the
	// same as one said today.
	it("is left out when its session says none", () => {
		const events = bus();
		const heard: Landing[] = [];
		onLanded(events, (one) => heard.push(one));

		sayLanded(events, { ref: "core.nix#1", what: "Tidy a test" }, noon);

		expect(heard).toHaveLength(1);
		expect(heard[0]).not.toHaveProperty("noticeKind");
	});

	// A landing is a fact and its mark is not: a record a later harness
	// wrote with a kind this one doesn't know is still something that
	// landed, and would otherwise fall out of every count of them.
	it("is still a landing with a kind this version doesn't know, heard as unmarked", () => {
		const landing = { at: new Date(noon).toISOString(), ref: "a#1", what: "x" };
		const events = bus();
		const heard: Landing[] = [];
		onLanded(events, (one) => heard.push(one));

		for (const noticeKind of SAID_NOTICE_KINDS)
			expect(isLanding({ ...landing, noticeKind }), noticeKind).toBe(true);
		expect(isLanding(landing), "unmarked").toBe(true);
		expect(isLanding({ ...landing, noticeKind: "urgent" }), "urgent").toBe(
			true,
		);

		events.emit(SESSION_LANDED, { ...landing, noticeKind: "urgent" });
		events.emit(SESSION_LANDED, { ...landing, noticeKind: "needs" });
		events.emit(SESSION_LANDED, { ...landing, noticeKind: "interest" });

		expect(heard).toEqual([
			landing,
			landing,
			{ ...landing, noticeKind: "interest" },
		]);
	});
});
