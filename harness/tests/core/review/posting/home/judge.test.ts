/**
 * Whether the person's own machine posts a review another machine
 * sent it. The asker has read a stranger's text and stands where the
 * person does not sit, so the rule reads only what the host says of
 * the pull and what the machine keeps: the list, the person's say at
 * its node, and what this road posted before. The person's steward
 * ruled it so on 17 December 2026; and of approvals, the person on 16
 * December: "once we approve, it stays approved, unless they
 * explicitly ask for us to review again."
 */

import { describe, expect, it } from "vitest";
import {
	type HomeKeeps,
	judged,
	type PullSaid,
} from "../../../../../lib/core/review/posting/home/judge.ts";
import {
	ENDS,
	type HomeDraft,
} from "../../../../../lib/core/review/posting/home/wire.ts";

const PAGE = "https://github.com/harbour/world/pull/7";
const HEAD = "0123456789abcdef0123456789abcdef01234567";
const MOVED = "89abcdef0123456789abcdef0123456789abcdef";

const draft = (more: Partial<HomeDraft> = {}): HomeDraft => ({
	head: HEAD,
	verdict: "approve",
	body: "Reads well.",
	remarks: [],
	...more,
});

/** What the host says of robin's open pull, the person signed in as ada. */
const pull = (more: Partial<PullSaid> = {}): PullSaid => ({
	open: true,
	head: HEAD,
	author: "robin",
	signedIn: "ada",
	asked: false,
	repo: "github:harbour/world",
	paths: async () => ["app/shop.rb"],
	...more,
});

const keeps = (more: Partial<HomeKeeps> = {}): HomeKeeps => ({
	listed: [{ author: "robin" }],
	own: [],
	kept: [],
	...more,
});

const BY_LIST = { posts: true, on: { by: "list" } };

describe("a review another machine sent, judged at the person's own", () => {
	it("is posted on an open pull at the head it read, by a listed author", async () => {
		expect(await judged(draft(), PAGE, pull(), keeps())).toEqual(BY_LIST);
	});

	it("is not posted on a pull that is closed", async () => {
		expect(await judged(draft(), PAGE, pull({ open: false }), keeps())).toEqual(
			{
				posts: false,
				ends: ENDS.moved,
				why: `the host says ${PAGE} is not open`,
			},
		);
	});

	it("is not posted on a pull that moved on from the commit it read", async () => {
		expect(await judged(draft(), PAGE, pull({ head: MOVED }), keeps())).toEqual(
			{
				posts: false,
				ends: ENDS.moved,
				why: `the host says ${PAGE} stands at 89abcdef0123, and the review read 0123456789ab`,
			},
		);
	});

	it("is held on a pull whose author is on no list", async () => {
		const verdict = await judged(draft(), PAGE, pull(), keeps({ listed: [] }));

		expect(verdict).toMatchObject({ posts: false, ends: ENDS.held });
		expect(verdict).toMatchObject({
			why: expect.stringContaining("robin wrote this change"),
		});
	});

	it("is held on an unlisted author's pull though the host says the person is asked", async () => {
		expect(
			await judged(draft(), PAGE, pull({ asked: true }), keeps({ listed: [] })),
		).toMatchObject({ posts: false, ends: ENDS.held });
	});

	it("is held on a listed author's pull that strays outside the entry's paths", async () => {
		const listed = [{ author: "robin", paths: ["docs"] }];

		expect(
			await judged(draft(), PAGE, pull(), keeps({ listed })),
		).toMatchObject({ posts: false, ends: ENDS.held });
	});

	it("is held on the person's own pull, which no other machine reviews for them", async () => {
		expect(
			await judged(draft(), PAGE, pull({ author: "ada" }), keeps()),
		).toMatchObject({ posts: false, ends: ENDS.held });
		expect(
			await judged(
				draft(),
				PAGE,
				pull({ author: "ada-agent" }),
				keeps({ own: ["ada-agent"] }),
			),
		).toMatchObject({ posts: false, ends: ENDS.held });
	});
});

describe("an entry that holds only when the person is asked", () => {
	const listed = [{ author: "robin", whenAsked: true as const }];

	it("lets a review go where the host says they are asked to review it now", async () => {
		expect(
			await judged(draft(), PAGE, pull({ asked: true }), keeps({ listed })),
		).toEqual(BY_LIST);
	});

	it("holds one where the host says no such thing", async () => {
		const verdict = await judged(draft(), PAGE, pull(), keeps({ listed }));

		expect(verdict).toMatchObject({ posts: false, ends: ENDS.held });
		expect(verdict).toMatchObject({
			why: expect.stringContaining(
				"holds only where the change's host says the person is asked to review it",
			),
		});
	});
});

describe("what the person said at their own machine's node", () => {
	const arranged = {
		by: "arrangement",
		surface: "desk",
		at: "2026-12-17T10:00:00.000Z",
	} as const;

	it("lets a review go on an unlisted author's pull where they arranged it", async () => {
		expect(
			await judged(
				draft(),
				PAGE,
				pull(),
				keeps({ listed: [], node: { says: "post", on: arranged } }),
			),
		).toEqual({ posts: true, on: arranged });
	});

	it("holds one on a listed author's pull where they asked to be shown first", async () => {
		const why = "the person bid that a review is shown to them first";

		expect(
			await judged(
				draft(),
				PAGE,
				pull(),
				keeps({ node: { says: "hold", why } }),
			),
		).toEqual({ posts: false, ends: ENDS.held, why });
	});
});

describe("what this road posted before", () => {
	const approved = { pull: PAGE, head: HEAD, verdict: "approve" } as const;

	it("posts no second review of a pull at the same head", async () => {
		expect(
			await judged(
				draft({ verdict: "comment" }),
				PAGE,
				pull({ asked: true }),
				keeps({ kept: [{ ...approved, verdict: "comment" }] }),
			),
		).toMatchObject({ posts: false, ends: ENDS.again });
	});

	it("posts one of another pull at that head", async () => {
		expect(
			await judged(
				draft(),
				PAGE,
				pull(),
				keeps({ kept: [{ ...approved, pull: `${PAGE}1` }] }),
			),
		).toEqual(BY_LIST);
	});

	it.each(["approve", "request-changes"] as const)(
		"leaves its approval standing against a later %s the person was not asked for",
		async (verdict) => {
			expect(
				await judged(
					draft({ head: MOVED, verdict }),
					PAGE,
					pull({ head: MOVED }),
					keeps({ kept: [approved] }),
				),
			).toMatchObject({ posts: false, ends: ENDS.approved });
		},
	);

	it("posts a verdict past its approval where the host says they are asked again", async () => {
		expect(
			await judged(
				draft({ head: MOVED, verdict: "request-changes" }),
				PAGE,
				pull({ head: MOVED, asked: true }),
				keeps({ kept: [approved] }),
			),
		).toEqual(BY_LIST);
	});

	it("posts a comment past its approval, which takes nothing back", async () => {
		expect(
			await judged(
				draft({ head: MOVED, verdict: "comment" }),
				PAGE,
				pull({ head: MOVED }),
				keeps({ kept: [approved] }),
			),
		).toEqual(BY_LIST);
	});
});
