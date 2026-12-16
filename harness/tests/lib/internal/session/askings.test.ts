/**
 * Which asking of a session's question or block an answer was written
 * to, once that asking has given way: the same ask said again, another
 * ask, or none. The person's words to an asking that gave way are
 * handed on by what this says, so "the same" must be shown and never
 * supposed.
 */

import { describe, expect, it } from "vitest";
import {
	createAskings,
	earlierIn,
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

	it("is another ask where what stands takes no words of theirs: a reply kept to be read, or a look's choices", () => {
		const read = { kind: "question", since: SINCE, said: FIRST, answer: true };
		const picks = { ...asks(FIRST, 4), ask: { choices: [], raised: 4 } };

		for (const now of [read, picks] as WantEvent[]) {
			const askings = heard(asks(FIRST, 1), now);
			expect(askings.of(ID, 1)).toMatchObject({ asking: "other" });
		}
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
		[
			"names an asking nobody says",
			{ earlier: { asking: "same", kind: "question" } },
		],
		[
			"names a kind that asks by no line",
			{ earlier: { asking: "none", kind: "approval" } },
		],
	])("reads none where it %s", (_where, said) => {
		expect(earlierIn(said)).toBeUndefined();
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
