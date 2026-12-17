/**
 * A merge its host refuses because the base moved as it merged is
 * asked again, a bounded number of times, and only once its head has
 * been held to its gate again.
 *
 * What the whole merge then says, with a real gate and a checkout
 * under it, is in gate-yes-stands.test.ts. These are the edges that
 * suite's host can't be made to show: a head that can't be held again
 * at all, and the bound itself.
 */

import { describe, expect, it } from "vitest";
import {
	askedAsBaseStands,
	type Held,
	MERGE_ASKED_AT_MOST,
} from "../../../../extensions/review-integration/tools/offer-merge-again.ts";

/** What GitHub says of a merge whose base took another merge as it merged. */
const BASE_MOVED =
	"merging pull request 7 failed: gh: Base branch was modified. Review and try the merge again. (HTTP 405)";

/** A head its gate passed, bound for a main that stands at `at`. */
const heldAt = (at: string): Held => ({
	passed: "4dca0632e1f0",
	base: { name: "main", at },
});

/** A merge the host refuses for a moved base every time, counting its askings and its holds. */
function alwaysMoved(heldAgain: () => Promise<Held | { refused: string }>) {
	const told = { asked: 0, held: 0 };
	return {
		told,
		asking: {
			label: "acme/widgets#7",
			ask: async () => {
				told.asked++;
				throw new Error(BASE_MOVED);
			},
			heldAgain: async () => {
				told.held++;
				return await heldAgain();
			},
		},
	};
}

describe("a merge its host refuses because the base moved as it merged", () => {
	it("is asked a bounded number of times, the head held again between askings and not after the last", async () => {
		const { told, asking } = alwaysMoved(async () => heldAt("b"));

		const asked = await askedAsBaseStands(heldAt("a"), asking);

		expect(told).toEqual({
			asked: MERGE_ASKED_AT_MOST,
			held: MERGE_ASKED_AT_MOST - 1,
		});
		expect(asked).toMatchObject({ held: heldAt("b") });
		expect("failed" in asked && String(asked.failed)).toContain(
			`The host said so each of the ${MERGE_ASKED_AT_MOST} times the merge was asked here`,
		);
	});

	it("is not asked again of a head that can't be held to its gate again, and says what failed", async () => {
		const { told, asking } = alwaysMoved(async () => {
			throw new Error("reading pull request 7 failed: gh: HTTP 502.");
		});

		const asked = await askedAsBaseStands(heldAt("a"), asking);

		expect(told, "asked once, and held once").toEqual({ asked: 1, held: 1 });
		expect(asked).toEqual({
			refused:
				"The host of acme/widgets#7 refused the merge because main moved as it merged, and the merge was not asked again:\nHolding the head to its merge gate again failed: reading pull request 7 failed: gh: HTTP 502. Not merged; merge again as it stands.",
		});
	});
});

describe("a merge its host fails any other way", () => {
	it("is handed back as it came, asked once and its head not held again", async () => {
		const failure = new Error(
			"merging pull request 7 failed: gh: Server Error (HTTP 502)",
		);
		let held = 0;

		const asked = await askedAsBaseStands(heldAt("a"), {
			label: "acme/widgets#7",
			ask: async () => {
				throw failure;
			},
			heldAgain: async () => {
				held++;
				return heldAt("b");
			},
		});

		expect(asked).toEqual({ failed: failure, held: heldAt("a") });
		expect(held, "the head was not held again").toBe(0);
	});
});
