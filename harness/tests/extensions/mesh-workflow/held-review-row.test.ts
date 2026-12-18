/**
 * The row a held review is shown to the person on: its words are the
 * harness's own, they pass what every look is held to, and each of
 * its two choices carries what a press on it bids of the change,
 * through the look's file and through the want a cloud machine raises.
 */

import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
	createEventBus,
	type ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	forgetLookEnder,
	forgetLookTeller,
	raiseLook,
} from "../../../extensions/mesh-workflow/look-want.ts";
import {
	heldReviewLook,
	showHeldReviews,
} from "../../../extensions/mesh-workflow/tools/held-review.ts";
import type { Local } from "../../../extensions/mesh-workflow/tools/local.ts";
import {
	askShown,
	type HeldReview,
} from "../../../lib/internal/session/held-review.ts";
import {
	forgetNoPerson,
	learnNoPerson,
	NO_PERSON,
} from "../../../lib/internal/session/no-person.ts";
import {
	forgetRehearsal,
	learnRehearsal,
	REHEARSAL,
} from "../../../lib/internal/session/rehearsal.ts";
import { askFrom } from "../../../lib/internal/session/wants.ts";
import { looksIn, pointAt, refusalOf } from "../../../lib/mesh/looks/looks.ts";
import { bound } from "./support/looks.ts";

const CHANGE = "https://harbour.example/wren/oars/pull/12";

/** The mark of what the row shows, which each press on it carries. */
const SHOWING = "5".repeat(64);

const review = (over: Partial<HeldReview> = {}): HeldReview => ({
	change: CHANGE,
	label: "wren/oars#12",
	author: "morgan",
	file: "/tmp/review-shown/draft-1.md",
	verdict: "request-changes",
	remarks: 2,
	held: "unexpected",
	showing: SHOWING,
	...over,
});

const BIDS = [
	{ change: CHANGE, mode: "post", showing: SHOWING },
	{ change: CHANGE, mode: "decline", showing: SHOWING },
];

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "held-review-"));
});
afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
	forgetLookTeller();
	forgetLookEnder();
	forgetNoPerson();
	forgetRehearsal();
});

describe("what answers an ask to show a held review", () => {
	const ctx = {} as ExtensionContext;
	const asked = (local: () => Local | undefined, one = review()) => {
		const bus = createEventBus();
		showHeldReviews(bus, local, () => {});
		return askShown(bus, one, ctx);
	};
	/** A mesh that keeps a look list in `dir`, as far as a refusal reads it. */
	const keeping = () =>
		({ looks: dir, peer: { refresh: () => {}, session: "s1" } }) as Local;

	it("lays no row in a session started with no person", async () => {
		await learnNoPerson(
			{ MYCELIUM_WORKER_SOCKET: "/run/mycelium/worker.sock" },
			async () => true,
		);

		expect(await asked(keeping)).toEqual({ laid: false, why: NO_PERSON });
	});

	it("lays no row in a session started as a rehearsal", async () => {
		await learnRehearsal(
			{ MYCELIUM_WORKER_SOCKET: "/run/mycelium/worker.sock" },
			async () => true,
		);

		expect(await asked(keeping)).toEqual({ laid: false, why: REHEARSAL });
	});

	it("lays no row where this pi keeps no look list", async () => {
		expect(await asked(() => undefined)).toEqual({
			laid: false,
			why: "this pi keeps no look list",
		});
	});

	it("lays no row whose words a look may not say, and says which", async () => {
		const shown = await asked(keeping, review({ label: "SKIFFS/oars#12" }));

		expect(shown).toMatchObject({ laid: false });
		expect(shown.laid === false && shown.why).toMatch(/can't place/);
	});

	/** The same review asked to be shown again, its row a day and more old. */
	const unanswered = () => ({ ...review(), again: "unanswered" }) as HeldReview;

	it("lays no row again for the same review while its row still stands on their list, and tells nobody", async () => {
		const first = pointAt(
			dir,
			heldReviewLook(review()),
			{ session: "s1" },
			new Date(Date.now() - 25 * 60 * 60 * 1000),
		);

		const shown = await asked(keeping, unanswered());

		expect(shown).toEqual({
			laid: false,
			stands: true,
			why: "Its row still stands on their list, so it is not laid again.",
		});
		expect(
			looksIn(dir),
			"the row as it was first laid: one, unopened, its words unchanged",
		).toEqual([first]);
	});

	it("lays none either where their list can't be read, since the row may stand, and says so", async () => {
		const file = join(dir, "not-a-folder");
		writeFileSync(file, "");
		const at = () => ({ ...keeping(), looks: file }) as Local;

		expect(await asked(at, unanswered())).toEqual({
			laid: false,
			stands: true,
			why: "Their list couldn't be read here, so its row, which may still stand, is not laid again.",
		});
	});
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

	/** `review()` shown again for `again`, as the review tools would ask it. */
	const shownAgain = (again: string, over: Partial<HeldReview> = {}) =>
		heldReviewLook({ ...review(over), again } as HeldReview);

	it("says their press could not be matched, where it is shown again for one, and not that nothing they said lets it go", () => {
		expect(shownAgain("pressed").matters).toBe(
			"Your press to post it could not be matched to this review, so nothing was posted. It asks for changes with 2 remarks.",
		);
	});

	it("says the review changed, where it is shown again for that", () => {
		expect(shownAgain("changed").matters).toBe(
			"It changed since it was shown to you. Nothing you said or arranged lets it be posted in your name. It asks for changes with 2 remarks.",
		);
	});

	it("says it went unanswered, where it is shown again once its row has left their list", () => {
		expect(shownAgain("unanswered", { held: "asked" }).matters).toBe(
			"It was shown to you before and went unanswered. You asked to see it before it is posted. It asks for changes with 2 remarks.",
		);
	});

	it.each([["pressed"], ["changed"], ["unanswered"]])(
		"passes what every look is held to, shown again as %s",
		(again) => {
			expect(
				refusalOf(
					shownAgain(again, {
						author: "a-very-long-name-of-an-account-that-goes-on-and-on",
						verdict: "request-changes",
						remarks: 120,
					}),
				),
			).toBeUndefined();
		},
	);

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
