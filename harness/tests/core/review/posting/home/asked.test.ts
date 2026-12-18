/**
 * A review posted from the person's own machine, asked of it by a
 * machine the pull's host refuses: what the machine asks its node,
 * what it takes back, and what it says where nothing was posted. On
 * 17 December two reviews the person asked for were written on such
 * a machine and posted by another session's hand; each refusal here
 * says the machine, the cause and a way on a session takes by itself.
 */

import { describe, expect, it } from "vitest";
import type { BoundTarget } from "../../../../../lib/core/review/engine.ts";
import type { WireReview } from "../../../../../lib/core/review/index.ts";
import {
	draftOf,
	type HomePostRefused,
	postedFromHome,
	postingHome,
	strictRefusal,
} from "../../../../../lib/core/review/posting/home/asked.ts";
import {
	draftFrom,
	ENDS,
	type HomeDraft,
	type HomePosted,
	postedWritten,
} from "../../../../../lib/core/review/posting/home/wire.ts";
import type { HomeRoad, Ran } from "../../../../../lib/core/web/at-home.ts";

const PAGE = "https://github.com/harbour/quay/pull/7";
const HEAD = "0123456789abcdef0123456789abcdef01234567";

const DRAFT: HomeDraft = {
	head: HEAD,
	verdict: "approve",
	body: "Reads well.",
	remarks: [{ path: "app/shop.rb", line: 12, side: "new", body: "Nice." }],
};

const POSTED: HomePosted = {
	url: `${PAGE}#pullrequestreview-1`,
	author: "robin",
	on: { by: "list" },
	inBody: 0,
};

const ran = (code: number, stdout = "", stderr = ""): Ran => ({
	code,
	stdout,
	stderr,
});

/** A node standing in for the machine's own: it answers each ask in turn. */
function standIn(...answers: Ran[]) {
	const asked: { words: readonly string[]; input: unknown }[] = [];
	const paused: number[] = [];
	const road: HomeRoad = {
		home: async () => "kestrel",
		acts: async (words, _signal, input) => {
			asked.push({ words, input });
			const next = answers.shift();
			if (next === undefined) throw new Error("asked more than was answered");
			return next;
		},
		pause: async (ms) => {
			paused.push(ms);
		},
	};
	return { road, asked, paused };
}

const BUSY = ran(
	255,
	"",
	"mycelium act: review-post is running for another; ask it again",
);

/** What an ask that posts nothing is refused with. */
async function refusal(...answers: Ran[]): Promise<HomePostRefused> {
	const { road } = standIn(...answers);
	return await postingHome(road)(PAGE, DRAFT).then(
		() => {
			throw new Error("a review was posted");
		},
		(error: HomePostRefused) => error,
	);
}

describe("asking the person's own machine to post a review", () => {
	it("asks its node for the act on the machine that made it, the draft as input", async () => {
		const { road, asked } = standIn(ran(0, postedWritten(POSTED)));

		expect(await postingHome(road)(PAGE, DRAFT)).toEqual(POSTED);
		expect(asked.map((one) => one.words)).toEqual([
			["act", "review-post", "--on", "kestrel", "--input", "--", PAGE],
		]);
		expect(draftFrom(String(asked[0]?.input))).toEqual(DRAFT);
	});

	it("asks again where that machine was posting for another, and says how long it waited", async () => {
		const { road, asked, paused } = standIn(
			BUSY,
			ran(0, postedWritten(POSTED)),
		);

		expect(await postingHome(road)(PAGE, DRAFT)).toEqual(POSTED);
		expect(asked).toHaveLength(2);
		expect(paused).toEqual([20_000]);
	});

	const OLD = ran(
		ENDS.old,
		"",
		"pi-review-at-home: PI_REVIEW_BIDDINGS holds what its reader read 14 s before this machine's clock now",
	);

	it("asks once more at once where what that machine read of the person's say was too old to post by", async () => {
		const { road, asked, paused } = standIn(OLD, ran(0, postedWritten(POSTED)));

		expect(await postingHome(road)(PAGE, DRAFT)).toEqual(POSTED);
		expect(asked).toHaveLength(2);
		expect(paused).toEqual([]);
	});

	it("says so where it was too old the second time too, and asks no third", async () => {
		const refused = await refusal(OLD, OLD);

		expect(refused.kind).toBe("old");
		expect(refused.message).toContain("person's own machine");
		expect(refused.message).toContain("read 14 s before");
		expect(refused.message).toContain("Nothing was posted.");
		expect(refused.message).toContain(
			"Publish again: each ask has that machine read the person's say anew",
		);
		expect(refused.message).toContain(
			"Where it ends so again, that machine reads the host slower than it lets a read stand: Send the person's steward",
		);
	});

	it("counts the ask made again for an old read among none of its asks of a busy machine", async () => {
		const { road, asked, paused } = standIn(
			OLD,
			...[1, 2, 3, 4, 5, 6].map(() => BUSY),
		);

		const refused = await postingHome(road)(PAGE, DRAFT).catch(
			(error: HomePostRefused) => error,
		);

		expect(refused).toMatchObject({ kind: "busy" });
		expect(String(refused)).toContain("each of the 6 times");
		expect(asked).toHaveLength(7);
		expect(paused).toHaveLength(5);
	});

	it("says so where it was posting for others every time", async () => {
		const refused = await refusal(BUSY, BUSY, BUSY, BUSY, BUSY, BUSY);

		expect(refused.kind).toBe("busy");
		expect(refused.message).toContain("each of the 6 times");
		expect(refused.message).toContain("Publish again in a few minutes");
	});

	it("has no road on a machine no machine made, and says where it posts from", async () => {
		const road: HomeRoad = {
			home: async () => undefined,
			acts: async () => {
				throw new Error("asked a node with no home");
			},
		};

		const refused = await postingHome(road)(PAGE, DRAFT).catch(
			(error: HomePostRefused) => error,
		);

		expect(refused).toMatchObject({ kind: "no-road" });
	});
});

describe("what a session is told where nothing was posted", () => {
	it.each([
		[
			"the pull moved on",
			ran(ENDS.moved, "", "pi-review-at-home: the host says it stands at 89ab"),
			"moved",
			"publish with head set to that commit",
		],
		[
			"nothing lets a post go there",
			ran(ENDS.held, "", "pi-review-at-home: robin wrote this change"),
			"held",
			"Send the person's steward the pull, the verdict and the review word for word (mesh_send to: person",
		],
		[
			"a body no post in the person's name carries",
			ran(ENDS.gate, "", "pi-review-at-home: a body bears a cell's address"),
			"gate",
			"Write the part it names again",
		],
		[
			"a review of that head was posted already",
			ran(ENDS.again, "", "pi-review-at-home: posted by this road already"),
			"again",
			"One review goes on a pull at a head by this road",
		],
		[
			"this road's approval stands",
			ran(ENDS.approved, "", "pi-review-at-home: this road approved it"),
			"approved",
			"set the verdict to comment and publish",
		],
		[
			"the draft was in no shape",
			ran(ENDS.shape, "", "pi-review-at-home: the draft's head is no commit"),
			"shape",
			"say that part again and publish",
		],
		[
			"the host took no review",
			ran(ENDS.failed, "", "pi-review-at-home: gh: Validation Failed"),
			"failed",
			"Publish again",
		],
		[
			"the node took no such act",
			ran(255, "", "mycelium act: kestrel declares no act review-post"),
			"node",
			"this road is not laid yet",
		],
		[
			"a node from before an act took a word",
			ran(255, "", "mycelium: kestrel's node is from before an act's word"),
			"node",
			"Send the person's steward",
		],
	])(
		"says the machine, the cause and a way where %s",
		async (_what, answer, kind, way) => {
			const refused = await refusal(answer);

			expect(refused.kind).toBe(kind);
			expect(refused.message).toContain("person's own machine");
			expect(refused.message).toContain(
				answer.stderr.replace(/^(mycelium(?: act)?|pi-review-at-home): /, ""),
			);
			expect(refused.message).toContain(way);
		},
	);

	it("hands the person no word to give where a post is held", async () => {
		const refused = await refusal(
			ran(ENDS.held, "", "pi-review-at-home: held"),
		);

		expect(refused.message).toContain(
			"Ask the person for no word and lay no row for it.",
		);
	});

	it.each([
		["an answer that ended well and held nothing", ran(0, "")],
		["an answer cut short on its way", ran(75, '{"author":"ro')],
		["an act stopped at the seconds its row gives", ran(124)],
		[
			"an ask this machine stopped waiting on",
			{ code: null, stdout: "", stderr: "timed out" },
		],
	])(
		"says the review may stand on the pull already, for %s",
		async (_what, answer) => {
			const refused = await refusal(answer);

			expect(refused.kind).toBe("cut");
			expect(refused.message).toContain("whether it posted is not known");
			expect(refused.message).toContain("Do not publish again");
		},
	);

	it("quotes no more of another machine's line than a refusal can carry", async () => {
		const refused = await refusal(
			ran(ENDS.held, "", `pi-review-at-home: ${"a".repeat(5000)}`),
		);

		expect(refused.message.length).toBeLessThan(1200);
	});

	it("tells a strict session to hand its review on, since it asks no act", () => {
		const refused = strictRefusal(PAGE);

		expect(refused.kind).toBe("strict");
		expect(refused.message).toContain("fenced strict");
		expect(refused.message).toContain("review_draft render");
	});
});

describe("a review as a plan sends it, as the draft that crosses", () => {
	const review: WireReview = {
		verdict: "request-changes",
		body: "Two things.",
		comments: [
			{
				anchor: {
					subject: "line",
					path: "app/shop.rb",
					blob: "new",
					line: 12,
					startLine: 9,
				},
				body: "This drops the lock.",
			},
			{
				anchor: { subject: "line", path: "app/cart.rb", blob: "old", line: 3 },
				body: "Why?",
			},
		],
	};

	it("carries its verdict, its summary and each line remark at the head it read", () => {
		expect(draftOf(review, HEAD)).toEqual({
			head: HEAD,
			verdict: "request-changes",
			body: "Two things.",
			remarks: [
				{
					path: "app/shop.rb",
					line: 12,
					startLine: 9,
					side: "new",
					body: "This drops the lock.",
				},
				{ path: "app/cart.rb", line: 3, side: "old", body: "Why?" },
			],
		});
	});

	it("carries no remark on a whole file, which a plan for home never holds", () => {
		expect(() =>
			draftOf(
				{
					...review,
					comments: [
						{ anchor: { subject: "file", path: "app/shop.rb" }, body: "x" },
					],
				},
				HEAD,
			),
		).toThrow(/remarks on lines alone/);
	});
});

describe("a change bound to the person's own machine", () => {
	const conversation = {
		postReview: async () => {
			throw new Error("asked the host from here");
		},
		reply: async () => ({ id: "from here" }),
	};
	const bound = {
		capabilities: {
			conversation: {
				anchoredBatchReview: true,
				fileLevelComments: "standalone",
			},
		},
		provider: { id: "github", conversation },
		conversation,
	} as unknown as BoundTarget;

	it("sends its review home, and plans for a host that takes line remarks alone", async () => {
		const sent: WireReview[] = [];
		const home = postedFromHome(bound, async (review) => {
			sent.push(review);
			return { url: POSTED.url ?? "" };
		});
		const review: WireReview = {
			verdict: "approve",
			body: "Fine.",
			comments: [],
		};
		const change = {
			provider: "github",
			repo: { key: "github:harbour/quay" },
			id: "7",
			label: "harbour/quay#7",
		};

		expect(home.capabilities.conversation?.fileLevelComments).toBe("never");
		expect(
			await home.provider.conversation?.postReview(change, review),
		).toEqual({ url: POSTED.url });
		expect(await home.conversation?.postReview(change, review)).toEqual({
			url: POSTED.url,
		});
		expect(sent).toEqual([review, review]);
	});

	it("reads no diff here, where one could only be of another head", async () => {
		const home = postedFromHome(bound, async () => ({}));

		await expect(home.diffModel()).rejects.toThrow(/its diff is not read here/);
		await expect(home.diff()).rejects.toThrow(/its diff is not read here/);
	});

	it("leaves every other act on the change to ask the host from here", () => {
		const home = postedFromHome(bound, async () => ({}));

		expect(home.provider.conversation?.reply).toBe(conversation.reply);
	});
});
