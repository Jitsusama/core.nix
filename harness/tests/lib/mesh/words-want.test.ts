/**
 * An ask a session put by the line its reply closed on offered the
 * person no answer where they stood: the want said no choices, so a
 * launcher could only point them at the session's window. The want
 * now says it takes their own words, and only their own words, given
 * to the ask the session still says, are read as an answer to it.
 */
import { describe, expect, it } from "vitest";
import type { Want } from "../../../lib/mesh/want.ts";
import {
	ownWordsTo,
	sayingItTakesWords,
	takesWordsAlone,
} from "../../../lib/mesh/words-want.ts";

const SINCE = "2026-12-16T12:00:00.000Z";

/** A want a session says, `over` it. */
function want(over: Partial<Want> = {}): Want {
	const kind = over.kind ?? "question";
	return {
		id: `${kind}@${SINCE}`,
		kind,
		since: SINCE,
		said: "Needs you: which of the two?",
		...over,
	};
}

/** An answer from away to the want `id` names. */
function answer(
	id: string,
	given: { value: string } | { other: string },
	from: string | null = "joel",
) {
	return { want: id, given, ...(from === null ? {} : { from }) };
}

describe("a want that offers no answer", () => {
	it("says it takes the person's own words, for a question and for a run ended blocked", () => {
		for (const kind of ["question", "blocked"] as const) {
			const said = sayingItTakesWords(want({ kind }));
			expect(said.ask, kind).toEqual({ choices: [], allowOther: true });
			expect(takesWordsAlone(said.ask), kind).toBe(true);
		}
	});

	it("keeps the ask it already says, choices and all", () => {
		const ask = {
			choices: [{ value: "a", label: "A" }],
			allowOther: true,
		};
		const said = sayingItTakesWords(want({ ask }));
		expect(said.ask).toEqual(ask);
		expect(takesWordsAlone(said.ask), "it offers a choice").toBe(false);
	});

	it("says nothing of words for an answer to be read, a held call, an approval or a secret ask", () => {
		const none: Want[] = [
			want({ answer: true }),
			want({ kind: "approval", held: true }),
			want({ kind: "approval" }),
			want({ kind: "secret-ask" }),
		];
		for (const one of none) {
			expect(sayingItTakesWords(one), one.kind).toBe(one);
		}
	});

	it("reads no ask, one with a choice and one that takes no words as not taking words alone", () => {
		expect(takesWordsAlone(undefined), "no ask").toBe(false);
		expect(takesWordsAlone({ choices: [] }), "no words taken").toBe(false);
		expect(
			takesWordsAlone({ choices: [], allowOther: false }),
			"words refused",
		).toBe(false);
	});
});

describe("the person's own words, answered to such a want", () => {
	const asked = sayingItTakesWords(want());
	const standing = new Map([[asked.kind, asked]]);
	const { id } = asked;

	it("are read as their answer to it", () => {
		const given = { other: "Yes, go with your choice: the first." };
		expect(ownWordsTo(answer(id, given), standing)).toBe(given.other);
	});

	it("are nothing where they are blank, or a pick", () => {
		expect(ownWordsTo(answer(id, { other: "  " }), standing)).toBeUndefined();
		expect(ownWordsTo(answer(id, { value: "a" }), standing)).toBeUndefined();
	});

	it("are nothing from a peer, the machine or nobody named", () => {
		const given = { other: "Go ahead." };
		for (const from of ["A1B2C3", "machine", null]) {
			expect(
				ownWordsTo(answer(id, given, from), standing),
				String(from),
			).toBeUndefined();
		}
	});

	it("are nothing where a program wrote them under the person's name", () => {
		const given = {
			other: "[Automated message, no human input: a restart.] Carry on.",
		};
		expect(ownWordsTo(answer(id, given), standing)).toBeUndefined();
	});

	it("are nothing for a want the session no longer says, or one that offers answers", () => {
		const given = { other: "Go ahead." };
		const gone = "question@2026-12-16T11:00:00.000Z";
		expect(ownWordsTo(answer(gone, given), standing), "gone").toBeUndefined();
		expect(
			ownWordsTo(answer(id, given), new Map()),
			"none stands",
		).toBeUndefined();
		const open = want({
			ask: { choices: [{ value: "a", label: "A" }], allowOther: true },
		});
		const offering = new Map([[open.kind, open]]);
		expect(
			ownWordsTo(answer(id, given), offering),
			"an open ask takes its own answer",
		).toBeUndefined();
	});
});
