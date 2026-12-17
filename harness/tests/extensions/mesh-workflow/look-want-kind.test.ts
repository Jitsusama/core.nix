/**
 * The kind of notice a look's want carries: which of the person's
 * kinds its session said it is (notice-kind.ts), said and read only
 * where the look asks nothing back.
 */

import { afterEach, describe, expect, it } from "vitest";
import {
	forgetLookEnder,
	forgetLookTeller,
	raiseLook,
} from "../../../extensions/mesh-workflow/look-want.ts";
import {
	askFrom,
	lookFrom,
	SEEN,
} from "../../../lib/internal/session/wants.ts";
import { wantFrom } from "../../../lib/mesh/want.ts";
import { bound, lookAt } from "./support/looks.ts";

afterEach(() => {
	forgetLookTeller();
	forgetLookEnder();
});

// A look from a machine no launcher reads reaches the person by its
// session's presence alone, and its want carried no kind: every such
// look reached the launcher unmarked, whatever its session said of it
// (Y2YBTS, 16 December).
describe("the kind of notice a look's want says", () => {
	it("is the one its session said of a look that asks nothing back", () => {
		const { heard, wants, tell } = bound();
		raiseLook(
			lookAt("https://example.test/k", { noticeKind: "important" }),
			tell,
			wants,
		);

		expect(heard.at(-1), "the bus said no kind").toMatchObject({
			ask: { look: { noticeKind: "important" } },
		});
		expect(
			wantFrom(heard.at(-1))?.ask?.look?.noticeKind,
			"presence lost the kind",
		).toBe("important");
	});

	// A list of no choices offers none, as no list does.
	it("is said of a look whose choices are an empty list", () => {
		const { heard, wants, tell } = bound();
		raiseLook(
			lookAt("https://example.test/o", { noticeKind: "none", choices: [] }),
			tell,
			wants,
		);

		expect(
			wantFrom(heard.at(-1))?.ask?.look?.noticeKind,
			"a look offering nothing lost its kind for its empty list",
		).toBe("none");
	});

	// One with choices needs the person by what it is: a kind beside a
	// choice would let a reader file an ask as something only to read.
	it("is left off a look that offers a choice, which says the rest", () => {
		const { heard, wants, tell } = bound();
		raiseLook(
			lookAt("https://example.test/l", {
				noticeKind: "none",
				choices: [{ value: "keep", label: "Keep It", follows: "It stays." }],
			}),
			tell,
			wants,
		);

		const said = heard.at(-1);
		expect(
			said && "ask" in said ? said.ask?.look : undefined,
			"a look with a choice said a kind",
		).toEqual({
			kind: "page",
			target: "https://example.test/l",
			title: "The room's page",
		});
	});

	const keep = { value: "keep", label: "Keep It", follows: "It stays." };
	const back = { value: "back", label: "Roll It Back" };

	// A look that takes their own words asks as much as one with choices
	// (PPXNM0's round on the first cut, 16 December).
	it.each([
		["offers two choices", { choices: [keep, back] }],
		["takes the person's own words", { wants: { words: true } }],
	] as const)("is left off a look that %s", (_, asks) => {
		const { heard, wants, tell } = bound();
		raiseLook(
			lookAt("https://example.test/p", { noticeKind: "important", ...asks }),
			tell,
			wants,
		);

		const said = heard.at(-1);
		expect(
			said && "ask" in said ? said.ask?.look : undefined,
			"a look that asks said a kind",
		).not.toHaveProperty("noticeKind");
	});
});

describe("the kind of notice a look read from outside says", () => {
	it.each(["needs", "urgent", "", 7])(
		"is left out where it is none a session may say: %j",
		(word) => {
			const look = {
				kind: "page",
				target: "https://example.test/m",
				title: "T",
			};

			expect(
				lookFrom({ ...look, noticeKind: word }),
				"a kind no session may say was read, or the look was lost with it",
			).toEqual(look);
		},
	);

	it.each(["important", "interest", "none"] as const)(
		"is read where it is %s",
		(word) => {
			const look = {
				kind: "page",
				target: "https://example.test/n",
				title: "T",
				noticeKind: word,
			};

			expect(lookFrom(look), "a kind a session may say was dropped").toEqual(
				look,
			);
		},
	);

	// The writer holds a kind to a look that asks nothing; a record is
	// whatever its machine wrote, so the reader holds it too (PPXNM0's
	// round on the first cut, 16 December).
	it.each([
		["a choice", { choices: [{ value: "keep", label: "Keep It" }] }],
		[
			"two choices",
			{
				choices: [
					{ value: SEEN, label: "Seen" },
					{ value: "keep", label: "Keep It" },
				],
			},
		],
		["no choice", { choices: [] }],
		[
			"words of the person's",
			{ choices: [{ value: SEEN, label: "Seen" }], allowOther: true },
		],
	])("is left out of an ask that says it beside %s", (_, ask) => {
		const look = {
			kind: "page",
			target: "https://example.test/q",
			title: "T",
		};

		expect(
			askFrom({ ...ask, look: { ...look, noticeKind: "important" } })?.look,
			"an ask was read with a kind of notice, or lost its look with it",
		).toEqual(look);
	});

	it("is read in an ask that says it beside its being seen alone", () => {
		const look = {
			kind: "page",
			target: "https://example.test/r2",
			title: "T",
			noticeKind: "interest",
		};

		expect(
			askFrom({ choices: [{ value: SEEN, label: "Seen" }], look })?.look,
			"a look that only shows lost the kind its session said",
		).toEqual(look);
	});
});
