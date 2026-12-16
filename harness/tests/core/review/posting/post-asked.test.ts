/**
 * Whether a line the person typed asks that a review held for their
 * say be posted: read narrower than a comment's line, since it lets a
 * whole review go that they said to hold.
 */

import { describe, expect, it } from "vitest";
import { postAskedFor } from "../../../../lib/core/review/posting/asked-acts.ts";

const LINK = "https://harbour.example/wren/oars/pull/12";
const CHANGE = { label: "wren/oars#12", url: LINK };

describe("a line that asks for a held review's post", () => {
	it.each([
		["post it"],
		["ok, post it"],
		["go ahead and post"],
		["post the review"],
		["post your review please"],
		["looks right. Post it now"],
	])("hears %j, which names no change", (line) => {
		expect(postAskedFor([line], CHANGE)).toBe("unnamed");
	});

	it.each([
		[`post your review of ${LINK}`],
		[`post ${LINK}`],
		["post the review of wren/oars#12"],
		[`review ${LINK} and post it`],
	])("hears %j, which names the change", (line) => {
		expect(postAskedFor([line], CHANGE)).toBe("named");
	});

	it.each([
		["a line that asks for the review", `review ${LINK}`],
		["the review asked for in a comment's words", `write a review of ${LINK}`],
		["a review asked to be sent to them", "send me a review of it first"],
		["a word asked for its author", "thank morgan for the fix"],
		["a question asked of someone", "ask Sam whether the pool is heated"],
		["a remark asked to be mended", "address the second remark"],
		["a thread asked to be answered", "reply to the thread"],
		["the review asked for again", "send it to me again"],
		["a post that waits on them", "post it after I have read it"],
		["a post that waits on a condition", "post it if the checks pass"],
		["a post said to come later", "show me first, then post it"],
		["a post they say not to make", "don't post it"],
		["a post told of, not asked", "you posted it already"],
		["a question that asks nothing done", "did you post it?"],
		["a line they quoted", "> post it"],
		[
			"a post of another change",
			"post your review of https://harbour.example/wren/oars/pull/13",
		],
		["nothing of a post", "how is the pool work going?"],
	])("hears nothing in %s", (_what, line) => {
		expect(postAskedFor([line], CHANGE)).toBeUndefined();
	});

	it("hears the newest line that asks, past a newer one that asks for a comment", () => {
		expect(
			postAskedFor(["post it", "and thank morgan for the fix"], CHANGE),
		).toBe("unnamed");
	});

	it("hears nothing once a newer line says not to", () => {
		expect(postAskedFor(["post it", "wait, don't post it"], CHANGE)).toBe(
			undefined,
		);
	});
});
