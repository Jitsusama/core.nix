/**
 * Which asking of a session's question or block an answer was written
 * to, once that asking has given way: the same ask said again, another
 * ask, or none. The person's words to an asking that gave way are
 * handed on by what this says, so "the same" must be shown and never
 * supposed.
 */

import { describe, expect, it } from "vitest";
import {
	askingsOf,
	createAskings,
	earlierIn,
	unshown,
} from "../../../../lib/internal/session/askings.ts";
import { LINE_ASK } from "../../../../lib/internal/session/line-ask.ts";
import {
	type WantEvent,
	type WantKind,
	wantId,
} from "../../../../lib/internal/session/wants.ts";

const SINCE = "2026-12-14T12:00:00.000Z";
const FIRST = "shall I merge the widgets change into main tonight?";
const OTHER = "which region should the new store open in first?";
const ID = wantId("question", SINCE);

/** A want as its session says it standing, asking for words under `raised`. */
function asks(said: string, raised: number, kind: WantKind = "question") {
	const { take: _take, ...ask } = LINE_ASK;
	return { kind, since: SINCE, said, ask: { ...ask, raised } } as WantEvent;
}

/** A memory that heard each of `events` in turn. */
function heard(...events: WantEvent[]) {
	const askings = createAskings();
	for (const event of events) askings.heard(event);
	return askings;
}

describe("the memory of askings an owner keeps", () => {
	it("is one for what hears its session's wants and what reads them", () => {
		const owner = {};

		askingsOf(owner).heard(asks(FIRST, 1));
		askingsOf(owner).heard(asks(OTHER, 4));

		expect(askingsOf(owner).of(ID, 1)).toMatchObject({ asking: "other" });
	});

	it("is no other owner's", () => {
		askingsOf({}).heard(asks(FIRST, 1));

		expect(askingsOf({}).of(ID, 1)).toEqual({
			asking: "none",
			kind: "question",
		});
	});
});

describe("the want of a kind a session says now", () => {
	const LATER = "2026-12-14T12:05:00.000Z";

	it("is named by its id, for a kind that asks by no line too", () => {
		const askings = heard(
			{ kind: "approval", since: SINCE, said: "Push to main?" },
			{ kind: "approval", since: LATER, said: "Rebase onto main?" },
		);

		expect(askings.standing("approval")).toBe(wantId("approval", LATER));
		expect(askings.standing("question")).toBeUndefined();
	});

	it("is none once the kind's want has ended", () => {
		const askings = heard(
			{ kind: "approval", since: SINCE, said: "Push to main?" },
			{ kind: "approval", said: null },
		);

		expect(askings.standing("approval")).toBeUndefined();
	});
});

describe("the asking an answer was written to, once it gave way", () => {
	it("is the same ask said again where the line it was shown under is one ask with the one standing", () => {
		const reworded = `${FIRST.slice(0, -1)}, or wait for the morning?`;
		const askings = heard(asks(FIRST, 1), asks(reworded, 4));

		expect(askings.of(ID, 1)).toEqual({ asking: "again", kind: "question" });
	});

	it("is another ask where the one standing asks something else, named by the line it was shown", () => {
		const askings = heard(asks(FIRST, 1), asks(OTHER, 4));

		expect(askings.of(ID, 1)).toEqual({
			asking: "other",
			kind: "question",
			was: FIRST,
		});
	});

	it("is none where nothing of its kind stands, named by the line it was shown", () => {
		const ended = { kind: "question", said: null } as const;
		const askings = heard(asks(FIRST, 1), ended);

		expect(askings.of(ID, 1)).toEqual({
			asking: "none",
			kind: "question",
			was: FIRST,
		});
	});

	// What can't be shown the same is another: their yes to one
	// question must never mark the next.
	it.each([
		["it names no count", undefined],
		["it names a count nothing was shown under", 9],
	])("is another ask, unnamed, where %s", (_where, raised) => {
		const askings = heard(asks(FIRST, 1), asks(FIRST, 4));

		expect(askings.of(ID, raised)).toEqual({
			asking: "other",
			kind: "question",
		});
	});

	it("is another ask where a want of another start stands, though it asks in the same words", () => {
		const later = { ...asks(FIRST, 4), since: "2026-12-14T13:00:00.000Z" };
		const askings = heard(asks(FIRST, 1), later as WantEvent);

		expect(askings.of(ID, 1)).toMatchObject({ asking: "other" });
	});

	// Each asks in the first's very words and under its want, so only
	// what it offers for an answer tells it from the same ask said again.
	it.each([
		["a reply kept to be read", { answer: true }],
		["choices to pick from", { ask: { choices: [{ value: "yes" }] } }],
		["a look's ask", { ask: { look: { kind: "page", target: "a" } } }],
		["an ask that takes no words", { ask: { allowOther: false } }],
	])(
		"is another ask where what stands takes no words of theirs alone: %s",
		(_what, over) => {
			const said = asks(FIRST, 4) as Extract<WantEvent, { since: string }>;
			const ask = { ...said.ask, ...("ask" in over ? over.ask : {}) };
			const now = { ...said, ...over, ask } as WantEvent;

			expect(heard(asks(FIRST, 1), now).of(ID, 1)).toMatchObject({
				asking: "other",
			});
			expect(
				heard(asks(FIRST, 1), said).of(ID, 1),
				"the same but for it",
			).toEqual({ asking: "again", kind: "question" });
		},
	);

	// A want's line is cut to a launcher's width, and two long asks can
	// share all of the cut: a yes to the first must never mark the second.
	it("is another ask where either line was cut short, though the cut lines read the same", () => {
		const cut = `${"Needs you: shall I merge the widgets change, ".repeat(3)}\u2026`;
		const askings = heard(asks(cut, 1), asks(cut, 4));

		expect(askings.of(ID, 1)).toMatchObject({ asking: "other" });
	});

	it("reads a run ended blocked as it reads a question, each by its own kind", () => {
		const blocked = wantId("blocked", SINCE);
		const askings = heard(asks(FIRST, 1, "blocked"), asks(FIRST, 4, "blocked"));

		expect(askings.of(blocked, 1)).toEqual({
			asking: "again",
			kind: "blocked",
		});
		expect(askings.of(ID, 1)).toEqual({ asking: "none", kind: "question" });
	});

	it("says nothing of a want that is no question or block, whose answers are a panel's", () => {
		const askings = heard(asks(FIRST, 1, "approval"));

		expect(askings.of(wantId("approval", SINCE), 1)).toBeUndefined();
		expect(askings.of("no such want", 1)).toBeUndefined();
	});

	it("keeps the newest askings only, and forgets the oldest past its bound", () => {
		const askings = createAskings();
		for (let raised = 1; raised <= 40; raised += 1) {
			askings.heard(asks(raised === 1 ? FIRST : OTHER, raised));
		}

		expect(askings.of(ID, 1), "forgotten").toEqual({
			asking: "other",
			kind: "question",
		});
		expect(askings.of(ID, 39), "kept").toEqual({
			asking: "again",
			kind: "question",
		});
	});
});

// Words that name no asking, to a want that has said more than one
// ask: nothing shows which they read, whatever kind the want is of.
describe("what is said of words that named no asking", () => {
	it.each([
		["question", wantId("question", SINCE)],
		["blocked", wantId("blocked", SINCE)],
		["approval", wantId("approval", SINCE)],
		["question", "no-kind-at-all"],
	] as const)("is unshown, of the kind %s, for the want %s", (kind, id) => {
		expect(unshown(id)).toEqual({ asking: "unshown", kind });
	});

	it.each(["blocked", "approval"] as const)(
		"is read from a talk as it was said, of the kind %s",
		(kind) => {
			const earlier = unshown(wantId(kind, SINCE));

			expect(earlierIn({ at: SINCE, earlier })).toEqual(earlier);
		},
	);
});

// An ask said less than a minute before their words came can't be
// shown read (VV0WMB, 17 December 2026): a line that would answer the
// ask before it alike is then held to neither, once.
describe("the ask a want said before the one it says, where that one was said within the minute", () => {
	const MINUTE = 60_000;
	const AGAIN = `${OTHER.slice(0, -1)}, or shall it wait?`;
	const THIRD = "the merge, or the region?";

	/**
	 * A memory on a clock its case moves. `came` has words that name
	 * no ask come for a want and be handed on, and answers the ask
	 * before it where they are held; `peek` reads that and hands
	 * nothing on.
	 */
	function clocked() {
		let now = Date.parse(SINCE);
		const askings = createAskings(() => now);
		const pass = (ms: number) => {
			now += ms;
		};
		const peek = (id = ID, written?: number, page = false) =>
			askings.unread(
				id,
				written === undefined ? undefined : new Date(written).toISOString(),
				page,
			);
		const came = (id = ID, written?: number, page = false) => {
			const held = peek(id, written, page);
			expect(held?.handedOn() ?? "unshown-in-the-minute").toBe(
				"unshown-in-the-minute",
			);
			return held?.before;
		};
		return { askings, pass, peek, came, at: () => now };
	}

	it("is the line said before it, once, and never for the words that come next where it is asked again in place", () => {
		const { askings, pass, came } = clocked();
		askings.heard(asks(FIRST, 1));
		pass(5 * MINUTE);
		askings.heard(asks(OTHER, 4));
		pass(MINUTE - 1);

		expect(came()).toBe(FIRST);
		askings.heard(asks(AGAIN, 4));
		expect(came(), "the answer to the ask made anew").toBeUndefined();
		askings.heard(asks(THIRD, 6));
		expect(came(), "another ask, held to its newest line").toBe(AGAIN);
	});

	it("is never for the words that come next where it is asked anew under another count", () => {
		const { askings, came } = clocked();
		askings.heard(asks(FIRST, 1));
		askings.heard(asks(OTHER, 4));

		expect(came()).toBe(FIRST);
		askings.heard(asks(THIRD, 6));
		expect(came(), "the answer to the ask made anew").toBeUndefined();
		expect(came(), "the words after those").toBe(OTHER);
	});

	it("holds again words not handed on, as where the session took none", () => {
		const { askings, peek } = clocked();
		askings.heard(asks(FIRST, 1));
		askings.heard(asks(OTHER, 4));

		expect(peek()?.before).toBe(FIRST);
		expect(peek()?.before, "sent again").toBe(FIRST);
	});

	it("is nothing with no ask before it, for another want, or a minute on", () => {
		const { askings, pass, came } = clocked();
		const later = wantId("question", "2026-12-14T13:00:00.000Z");
		askings.heard(asks(OTHER, 4));

		expect(came(), "none before it").toBeUndefined();
		askings.heard(asks(FIRST, 6));
		expect(came(wantId("blocked", SINCE)), "another kind").toBeUndefined();
		expect(came(later), "another start").toBeUndefined();
		pass(MINUTE);
		expect(came(), "a minute on").toBeUndefined();
	});

	it("keeps an ask's time where it is said again, in place or from beneath another, and holds the next to the line it took the place of", () => {
		const { askings, pass, came } = clocked();
		askings.heard(asks(FIRST, 1));
		pass(5 * MINUTE);
		askings.heard(asks(OTHER, 4));
		pass(MINUTE);
		askings.heard(asks(AGAIN, 4));

		expect(came(), "said again in place").toBeUndefined();
		askings.heard(asks(FIRST, 1));
		expect(came(), "said again from beneath").toBeUndefined();
		askings.heard(asks(THIRD, 6));
		expect(came()).toBe(FIRST);
	});

	it("holds to the ask said last where the want ended, or said a line that asks nothing, between the two", () => {
		const { askings, came } = clocked();
		const said = "Three questions, in its window";
		askings.heard(asks(FIRST, 1));
		askings.heard({ kind: "question", said: null });

		expect(came(), "ended").toBeUndefined();
		askings.heard({ kind: "question", since: SINCE, said });
		expect(came(), "asking nothing").toBeUndefined();
		askings.heard(asks(OTHER, 6));
		expect(came()).toBe(FIRST);
	});

	it("reads words written before the ask was said as unread, however late they come", () => {
		const { askings, pass, came, at } = clocked();
		askings.heard(asks(FIRST, 1));
		pass(MINUTE);
		const written = at() - 1;
		askings.heard(asks(OTHER, 4));
		pass(5 * MINUTE);

		expect(came(ID, at() - MINUTE), "written a minute after").toBeUndefined();
		expect(came(ID, written)).toBe(FIRST);
	});

	it("tells a page's words the same, which neither spend the once nor are spared by it", () => {
		const { askings, came } = clocked();
		askings.heard(asks(FIRST, 1));
		askings.heard(asks(OTHER, 4));

		expect(came(ID, undefined, true), "a page's").toBe(FIRST);
		expect(came(), "their own, after it").toBe(FIRST);
		expect(came(ID, undefined, true), "spared by no once").toBe(FIRST);
		expect(came(), "the answer to the ask made anew").toBeUndefined();
		expect(came()).toBe(FIRST);
	});
});

describe("what a talk says of the asking its words were written to", () => {
	it("reads the asking, its kind and the line where each is one this harness says", () => {
		const earlier = { asking: "other", kind: "question", was: FIRST };

		expect(earlierIn({ at: SINCE, earlier })).toEqual(earlier);
		expect(
			earlierIn({ earlier: { asking: "again", kind: "blocked" } }),
		).toEqual({ asking: "again", kind: "blocked" });
	});

	it.each([
		["says none", { at: SINCE }],
		["is no talk", "words"],
	])("reads none where it %s", (_where, said) => {
		expect(earlierIn(said)).toBeUndefined();
	});

	// Words that say they were written to an earlier asking must never
	// pass for a line written to what stands, however badly they say it.
	it.each([
		["names an asking nobody says", { asking: "same", kind: "question" }],
		["names a kind that asks by no line", { asking: "none", kind: "approval" }],
		["says words written to an approval that waits", { asking: "approval" }],
		[
			"says words written to an approval that was over",
			{ asking: "approval-over" },
		],
		[
			"says words written to an approval that was over while another waits",
			{ asking: "approval-other", over: "approval@a", stands: "approval@b" },
		],
		["says it in no shape this reads", "again"],
		["says it as nothing", null],
	])("reads another ask, unnamed, where it %s", (_where, earlier) => {
		expect(earlierIn({ at: SINCE, earlier })).toEqual({
			asking: "other",
			kind: "question",
		});
	});

	it("keeps of the line no more than a want's line holds, and none that is no words", () => {
		const long = { asking: "none", kind: "question", was: "w".repeat(500) };
		const none = { asking: "none", kind: "question", was: 7 };

		expect(earlierIn({ earlier: long })?.was).toHaveLength(120);
		expect(earlierIn({ earlier: none })).toEqual({
			asking: "none",
			kind: "question",
		});
	});
});
