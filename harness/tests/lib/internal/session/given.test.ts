/**
 * What comes for a want from away from its panel: an answer, or that
 * its person cleared it. A clearing is no answer, so no ask's `take`
 * is handed one: only an ask that says it clears takes it, by what
 * clears it, and its row says so.
 */

import { createEventBus } from "@earendil-works/pi-coding-agent";
import { describe, expect, it } from "vitest";
import { answerIn, givenFrom } from "../../../../lib/internal/session/given.ts";
import { GONE, UNREAD } from "../../../../lib/internal/session/took.ts";
import {
	type AskedWant,
	askFrom,
	createWants,
	type GivenAnswer,
	onWants,
	type WantEvent,
	wantId,
} from "../../../../lib/internal/session/wants.ts";

const AT = new Date("2026-12-18T08:00:00.000Z");
const ID = wantId("question", AT.toISOString());
const CLEARED = { cleared: true } as const;

/** A question raised with `more` beside its one choice: its wants, what they said and what its take was handed. */
function raised(more: Partial<AskedWant> = {}) {
	const heard: WantEvent[] = [];
	const taken: GivenAnswer[] = [];
	const wants = createWants(AT.getTime());
	const bus = createEventBus();
	onWants(bus, (want) => heard.push(want));
	wants.bind(bus);
	const lower = wants.raise("question", "Which scope?", AT, {
		choices: [{ value: "keep", label: "Keep" }],
		take: (given) => {
			taken.push(given);
		},
		...more,
	});
	/** The ask its row says now, or none where no row stands. */
	const asks = () => {
		const last = heard.at(-1);
		return last?.said === null ? undefined : last?.ask;
	};
	/** Give the want a clearing that names the raising its row says. */
	const clear = (raising = asks()?.raised) =>
		wants.answer?.(ID, CLEARED, raising);
	return { clear, asks, taken, lower, wants };
}

describe("what comes for a want from away, read from outside", () => {
	it("reads an answer given from outside, and nothing that is none", () => {
		expect(givenFrom({ value: "keep" }), "a choice").toEqual({
			value: "keep",
		});
		expect(givenFrom({ other: "Shorter" }), "words").toEqual({
			other: "Shorter",
		});
		expect(givenFrom({ value: 3 }), "not words").toBeUndefined();
		expect(givenFrom("keep"), "not an answer").toBeUndefined();
	});

	it("reads that it was cleared only where that is said as true", () => {
		expect(givenFrom({ cleared: true })).toEqual({ cleared: true });
		for (const none of [false, "true", 1, null]) {
			expect(givenFrom({ cleared: none }), String(none)).toBeUndefined();
		}
	});

	it("reads one that says a clearing beside a pick or words as neither, so it never grants", () => {
		const cleared = true;
		expect(givenFrom({ value: "keep", cleared })).toBeUndefined();
		expect(givenFrom({ other: "Shorter", cleared })).toBeUndefined();
	});

	it("reads a pick beside a clearing not said as true as the pick, and a clearing beside no answer as the clearing", () => {
		const keep = { value: "keep" };
		expect(givenFrom({ ...keep, cleared: false })).toEqual(keep);
		expect(givenFrom({ ...keep, cleared: null })).toEqual(keep);
		expect(givenFrom({ value: null, other: null, cleared: true })).toEqual({
			cleared: true,
		});
	});

	it("finds no answer in a clearing, nor in nothing", () => {
		expect(answerIn(CLEARED)).toBeUndefined();
		expect(answerIn(undefined)).toBeUndefined();
		expect(answerIn({ value: "keep" })).toEqual({ value: "keep" });
	});
});

describe("a clearing given to a want", () => {
	it("is taken by what clears the ask, and never handed to its take", () => {
		let cleared = 0;
		const { clear, taken } = raised({
			clear: () => {
				cleared += 1;
			},
		});

		expect(clear(), "taken").toBe(true);

		expect(cleared).toBe(1);
		expect(taken, "its take was handed nothing").toEqual([]);
	});

	it("says what became of it as the ask's clearing names it", () => {
		const { clear } = raised({ clear: () => GONE });

		expect(clear()).toBe(GONE);
	});

	it("is read as none of its own by an ask that names nothing to clear it", () => {
		const { clear, taken } = raised();

		expect(clear()).toBe(UNREAD);
		expect(taken).toEqual([]);
	});

	it("is read as none of its own by a want that says no ask, naming a raising or none", () => {
		const wants = createWants(AT.getTime());
		wants.raise("question", "Three questions", AT);

		expect(wants.answer?.(ID, CLEARED)).toBe(UNREAD);
		expect(wants.answer?.(ID, { value: "keep" }), "a pick").toBe(false);
	});

	it("is taken by nothing where it names no raising, one the want no longer says, or a want that ended", () => {
		let cleared = 0;
		const { clear, asks, lower, wants } = raised({
			clear: () => {
				cleared += 1;
			},
		});
		const said = asks()?.raised ?? 0;

		expect(wants.answer?.(ID, CLEARED), "no raising").toBe(false);
		expect(wants.answer?.(ID, { value: "keep" }), "a pick may").toBe(true);
		expect(clear(said + 1), "another raising").toBe(false);
		expect(cleared, "nothing cleared it").toBe(0);
		lower();
		expect(clear(said), "ended").toBe(false);
	});
});

describe("an ask's row", () => {
	it("says it clears where the ask names what clears it, and nothing where it names none", () => {
		const clears = raised({ clear: () => undefined });
		const plain = raised();

		expect(clears.asks()).toMatchObject({ clears: true });
		expect(plain.asks()).not.toHaveProperty("clears");
	});

	it("is read from outside with that it clears, said only as true", () => {
		const choices = [{ value: "keep", label: "Keep" }];

		expect(askFrom({ choices, clears: true })).toMatchObject({ clears: true });
		expect(askFrom({ choices, clears: "yes" })).not.toHaveProperty("clears");
		expect(askFrom({ choices })).not.toHaveProperty("clears");
	});
});
