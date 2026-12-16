/**
 * The row a held review is shown to the person on: its words are the
 * harness's own, they pass what every look is held to, and each of
 * its two choices carries what a press on it bids of the change,
 * through the look's file and through the want a cloud machine raises.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	forgetLookEnder,
	forgetLookTeller,
	raiseLook,
} from "../../../extensions/mesh-workflow/look-want.ts";
import { heldReviewLook } from "../../../extensions/mesh-workflow/tools/held-review.ts";
import type { HeldReview } from "../../../lib/internal/session/held-review.ts";
import { askFrom } from "../../../lib/internal/session/wants.ts";
import { pointAt, refusalOf } from "../../../lib/mesh/looks/looks.ts";
import { bound } from "./support/looks.ts";

const CHANGE = "https://harbour.example/wren/oars/pull/12";

const review = (over: Partial<HeldReview> = {}): HeldReview => ({
	change: CHANGE,
	label: "wren/oars#12",
	author: "morgan",
	file: "/tmp/review-shown/draft-1.md",
	verdict: "request-changes",
	remarks: 2,
	held: "unexpected",
	...over,
});

const BIDS = [
	{ change: CHANGE, mode: "post" },
	{ change: CHANGE, mode: "decline" },
];

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "held-review-"));
});
afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
	forgetLookTeller();
	forgetLookEnder();
});

describe("the row a held review is shown on", () => {
	it("says whose change it reviews, what the review does and why it waits", () => {
		expect(heldReviewLook(review())).toMatchObject({
			kind: "file",
			target: "/tmp/review-shown/draft-1.md",
			title: "Review of wren/oars#12",
			happened:
				"A review of morgan's change is written and waits on you before it is posted.",
			matters:
				"Nothing you said or arranged lets it be posted in your name. It asks for changes with 2 remarks.",
			act: "Read the Review",
			choices: ["Post It", "Don't Post It"],
			follows: [
				"It is posted in your name as it stands.",
				"Nothing is posted, and it stays a draft for you alone.",
			],
			bids: BIDS,
		});
	});

	it.each([
		[{ held: "asked" as const, verdict: "approve" as const, remarks: 1 }],
		[{ verdict: undefined, remarks: 0 }],
		[{ author: "a-very-long-name-of-an-account-that-goes-on-and-on" }],
		[{ label: "wren/a-repository-with-quite-a-long-name-indeed#12345" }],
	])("passes what every look is held to, said of %o", (over) => {
		expect(refusalOf(heldReviewLook(review(over)))).toBeUndefined();
	});

	it("says they asked to see it, where they did", () => {
		expect(
			heldReviewLook(review({ held: "asked", verdict: "approve", remarks: 1 }))
				.matters,
		).toBe(
			"You asked to see it before it is posted. It approves the change with 1 remark.",
		);
	});

	it("takes the place of the row shown before for the same change", () => {
		const who = { session: "S1", address: "85PKB2" };
		const first = pointAt(dir, heldReviewLook(review()), who, new Date());
		const again = pointAt(
			dir,
			heldReviewLook(review({ file: "/tmp/review-shown/draft-2.md" })),
			who,
			new Date(),
		);

		expect(again.id).toBe(first.id);
		expect(again.target).toBe("/tmp/review-shown/draft-2.md");
	});
});

describe("what a press on its choices bids", () => {
	it("is kept on each choice of the look's file, for the launcher to ask of the node", () => {
		const look = pointAt(
			dir,
			heldReviewLook(review()),
			{ session: "S1", address: "85PKB2" },
			new Date(),
		);

		expect(look.choices).toEqual([
			expect.objectContaining({ label: "Post It", bid: BIDS[0] }),
			expect.objectContaining({ label: "Don't Post It", bid: BIDS[1] }),
		]);
	});

	it("rides on each choice of the want a machine with no launcher raises", () => {
		const { heard, wants, tell } = bound();
		const look = pointAt(
			dir,
			heldReviewLook(review()),
			{ session: "S1", address: "85PKB2" },
			new Date(),
		);

		raiseLook(look, tell, wants);

		expect(heard.at(-1)).toMatchObject({
			kind: "approval",
			ask: {
				choices: [
					{ value: "Post It", bid: BIDS[0] },
					{ value: "Don't Post It", bid: BIDS[1] },
				],
			},
		});
	});

	it("is read whole from an ask brought from outside, and dropped where it is not", () => {
		const choice = { value: "Post It", label: "Post It" };
		const read = askFrom({
			choices: [
				{ ...choice, bid: BIDS[0] },
				{ ...choice, bid: { change: CHANGE, mode: "show" } },
				{ ...choice, bid: { ...BIDS[0], by: "a session" } },
			],
		});

		expect(read?.choices).toEqual([
			{ ...choice, bid: BIDS[0] },
			choice,
			choice,
		]);
	});
});
