/**
 * The parts of an ask as a want says them: read from outside one
 * line each and held, said with the raising they belong to, and kept
 * in a session's file and through a carry.
 */

import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, describe, expect, it } from "vitest";
import {
	carriedWants,
	keptIn,
} from "../../../../lib/internal/session/kept-wants.ts";
import {
	OPTIONS_CHARS,
	PART_CHARS,
	partsOf,
	sameParts,
} from "../../../../lib/internal/session/want-parts.ts";
import {
	createOwnWants,
	createWants,
	forgetWants,
	onWants,
	type WantEvent,
} from "../../../../lib/internal/session/wants.ts";

const AT = new Date("2026-12-16T08:00:00.000Z");
const LATER = new Date("2026-12-16T08:05:00.000Z");
const PARTS = {
	ledTo: "the two can't both ship this week.",
	options: "the first, which ships Friday; the second, which waits.",
	recommended: "the first.",
	holdsUp: "the release notes.",
};

afterEach(() => {
	forgetWants();
});

describe("the parts read from outside", () => {
	it("are the four it knows, each a string, and nothing else", () => {
		expect(
			partsOf({ ...PARTS, urgency: "high", holdsUp: 4, options: null }),
		).toEqual({ ledTo: PARTS.ledTo, recommended: PARTS.recommended });
	});

	it("are none where nothing is said, so a want says no parts at all", () => {
		for (const none of [undefined, null, "parts", 4, [], {}, { ledTo: "" }]) {
			expect(partsOf(none), JSON.stringify(none)).toBeUndefined();
		}
		expect(partsOf({ ledTo: " \n ", holdsUp: "\u200b" })).toBeUndefined();
	});

	it("are one line each, a break made a space", () => {
		expect(partsOf({ ledTo: "the gate\nfailed\r\ntwice" })).toEqual({
			ledTo: "the gate failed twice",
		});
	});

	it("are held to their length, the cut showing and splitting no character", () => {
		const long = `${"a".repeat(PART_CHARS - 2)}\u{1F600}${"b".repeat(40)}`;

		const cut = partsOf({ ledTo: long })?.ledTo ?? "";

		expect(cut.length).toBeLessThanOrEqual(PART_CHARS);
		expect(cut).toBe(`${"a".repeat(PART_CHARS - 2)}\u2026`);
		expect(partsOf({ holdsUp: "b".repeat(PART_CHARS) })?.holdsUp).toBe(
			"b".repeat(PART_CHARS),
		);
	});

	// Three options, each with where it leads, ran to 309 letters in a
	// trial of ten asks, where no other part passed 194.
	it("give the options twice the room of the other parts", () => {
		const full = "o".repeat(OPTIONS_CHARS);

		const parts = partsOf({
			ledTo: full,
			options: full,
			recommended: full,
			holdsUp: full,
		});

		expect(parts?.options, "six hundred letters of options, whole").toBe(full);
		expect(
			[parts?.ledTo, parts?.recommended, parts?.holdsUp].map(
				(part) => part?.length,
			),
			"the others at three hundred",
		).toEqual([PART_CHARS, PART_CHARS, PART_CHARS]);
	});

	it("cut the options at their own length, the cut showing and splitting no character", () => {
		const over = `${"o".repeat(OPTIONS_CHARS)}!`;
		const pair = `${"a".repeat(OPTIONS_CHARS - 2)}\u{1F600}${"b".repeat(40)}`;

		expect(partsOf({ options: over })?.options, "one letter past").toBe(
			`${"o".repeat(OPTIONS_CHARS - 1)}\u2026`,
		);
		expect(partsOf({ options: pair })?.options, "a pair at the cut").toBe(
			`${"a".repeat(OPTIONS_CHARS - 2)}\u2026`,
		);
	});

	it("are the same where each part is, and where both say none", () => {
		expect(sameParts(PARTS, { ...PARTS }), "each part alike").toBe(true);
		expect(sameParts(undefined, undefined), "both none").toBe(true);
		expect(
			sameParts(PARTS, { ...PARTS, holdsUp: "the tag." }),
			"one part differs",
		).toBe(false);
		expect(sameParts(PARTS, undefined), "one says none").toBe(false);
	});
});

/** A bus with wants bound to it, and everything said on it. */
function bound() {
	const bus = createEventBus();
	const heard: WantEvent[] = [];
	onWants(bus, (want) => heard.push(want));
	const wants = createWants(0);
	wants.bind(bus);
	return { heard, wants };
}

describe("the parts a want says", () => {
	it("are said with the want, beside its line", () => {
		const { heard, wants } = bound();

		wants.raise("question", "Which?", AT, undefined, undefined, false, false, {
			parts: PARTS,
		});

		expect(heard).toEqual([
			{
				kind: "question",
				since: AT.toISOString(),
				said: "Which?",
				parts: PARTS,
			},
		]);
	});

	it("are left out where a raising says none", () => {
		const { heard, wants } = bound();

		wants.raise("question", "Which?", AT, undefined, undefined, false, false, {
			parts: { ledTo: "" },
		});

		expect(heard[0]).not.toHaveProperty("parts");
	});

	it("carry no credential a reply quoted", () => {
		const { heard, wants } = bound();
		const key = `ghp_${"a1B2".repeat(9)}`;

		wants.raise("question", "Which?", AT, undefined, undefined, false, false, {
			parts: { ledTo: `the token ${key} ran out` },
		});

		expect(JSON.stringify(heard)).not.toContain(key);
		expect(heard[0]).toHaveProperty("parts.ledTo");
	});

	it("are the raising's: a raising over it says its own, and lowered gives them back", () => {
		const { heard, wants } = bound();

		wants.raise("question", "Which?", AT, undefined, undefined, false, false, {
			parts: PARTS,
		});
		const over = wants.raise("question", "Look at this", LATER);
		over();

		expect(heard.map((one) => "parts" in one)).toEqual([true, false, true]);
	});

	it("change in place with an owner's say, the want keeping its start", () => {
		const { heard, wants } = bound();
		const own = createOwnWants(wants);

		own.say("question", "Which?", AT, undefined, false, false, {
			parts: PARTS,
		});
		own.say("question", "Which?", LATER, undefined, false, false, {
			parts: { ...PARTS, holdsUp: "the tag." },
		});
		own.say("question", "Which?", LATER, undefined, false, false, {
			parts: { ...PARTS, holdsUp: "the tag." },
		});
		own.say("question", "Which?", LATER);

		expect(heard).toEqual([
			{
				kind: "question",
				since: AT.toISOString(),
				said: "Which?",
				parts: PARTS,
			},
			{
				kind: "question",
				since: AT.toISOString(),
				said: "Which?",
				parts: { ...PARTS, holdsUp: "the tag." },
			},
			{ kind: "question", since: AT.toISOString(), said: "Which?" },
		]);
	});
});

describe("the parts a kept want holds", () => {
	const kept = {
		kind: "question",
		said: "Which of the two?",
		since: AT.toISOString(),
		parts: PARTS,
	};

	it("are read from its file, on a question alone", () => {
		expect(keptIn([kept])).toEqual([kept]);
		expect(
			keptIn([{ ...kept, kind: "blocked" }])[0],
			"a block says what it is in its line",
		).not.toHaveProperty("parts");
	});

	it("are read no wider than a want says them", () => {
		const read = keptIn([
			{ ...kept, parts: { ledTo: "a\nb", options: 4, other: "x" } },
		]);

		expect(read[0]?.parts).toEqual({ ledTo: "a b" });
	});

	it("go with a carry, held and with no credential, and are left out where none is left", () => {
		const key = `ghp_${"a1B2".repeat(9)}`;
		const now = AT.getTime() + 60_000;

		const [carried] = carriedWants(
			[{ ...kept, parts: { ...PARTS, ledTo: `the token ${key} ran out` } }],
			now,
		);
		const [bare] = carriedWants([{ ...kept, parts: { ledTo: "" } }], now);

		expect(carried?.parts).toMatchObject({
			options: PARTS.options,
			recommended: PARTS.recommended,
			holdsUp: PARTS.holdsUp,
		});
		expect(JSON.stringify(carried)).not.toContain(key);
		expect(bare).not.toHaveProperty("parts");
	});
});
