/**
 * A review posted from the person's own machine, asked of it by a
 * machine the pull's host refuses: what the machine asks its node,
 * what it takes back, and what it says where nothing was posted. On
 * 17 December two reviews the person asked for were written on such
 * a machine and posted by another session's hand; each refusal here
 * says the machine, the cause and a way on a session takes by itself.
 * On 18 December one such review was asked eighteen times of a node
 * that refused each alike, since its refusal held the words a busy
 * machine's does: only what a node says of a post under way is asked
 * again, and any other refusal ends at the first ask.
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
import type {
	AsksKept,
	HomeAsk,
} from "../../../../../lib/core/review/posting/home/asks-kept.ts";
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

/** A record of asks kept in memory, as the one on disk keeps them. */
function remembered(): AsksKept & { readonly asks: HomeAsk[] } {
	const asks: HomeAsk[] = [];
	return {
		asks,
		wrote: (ask) => {
			asks.push(ask);
		},
		ended: (page, draft) =>
			asks
				.filter((one) => one.page === page && one.draft === draft)
				.map((one) => one.ended),
	};
}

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
	return { road, asked, paused, kept: remembered() };
}

/**
 * What a node says of an act of that name under way, as its source
 * writes it and as it reaches a machine it made: once that machine's
 * node has said the act runs, so as `mycelium`'s line and not the
 * act's.
 */
const BUSY = ran(
	255,
	"",
	"mycelium: kestrel runs review-post now, asked by K3STR1: nothing is queued, so ask it again once that one ends, as `mycelium act review-post --on kestrel`",
);

/** What the node said each of the eighteen times, the machines' names apart. */
const FED = ran(
	255,
	"",
	"mycelium: kestrel feeds no run that a worker it dialled asks yet, so nothing was started: ask it again with no input, its command reading what it needs itself",
);

/** What the program at home says of a read of the person's say too old to post by. */
const OLD = ran(
	ENDS.old,
	"",
	"pi-review-at-home: PI_REVIEW_BIDDINGS holds what its reader read 14 s before this machine's clock now",
);

/** What an ask that posts nothing is refused with. */
async function refusal(...answers: Ran[]): Promise<HomePostRefused> {
	const { road, kept } = standIn(...answers);
	return await postingHome(road, kept)(PAGE, DRAFT).then(
		() => {
			throw new Error("a review was posted");
		},
		(error: HomePostRefused) => error,
	);
}

describe("asking the person's own machine to post a review", () => {
	it("asks its node for the act on the machine that made it, the draft as input", async () => {
		const { road, asked, kept } = standIn(ran(0, postedWritten(POSTED)));

		expect(await postingHome(road, kept)(PAGE, DRAFT)).toEqual(POSTED);
		expect(asked.map((one) => one.words)).toEqual([
			["act", "review-post", "--on", "kestrel", "--input", "--", PAGE],
		]);
		expect(draftFrom(String(asked[0]?.input))).toEqual(DRAFT);
	});

	it("asks again where that machine was posting for another, and says how long it waited", async () => {
		const { road, asked, paused, kept } = standIn(
			BUSY,
			ran(0, postedWritten(POSTED)),
		);

		expect(await postingHome(road, kept)(PAGE, DRAFT)).toEqual(POSTED);
		expect(asked).toHaveLength(2);
		expect(paused).toEqual([20_000]);
	});

	it.each([
		["the person", "the person"],
		[
			"an agent no session was proved for",
			"an agent no session was proved for",
		],
	])("reads a post under way whoever asked it, as %s", async (_who, asker) => {
		const { road, asked, kept } = standIn(
			ran(255, "", BUSY.stderr.replace("K3STR1", asker)),
			ran(0, postedWritten(POSTED)),
		);

		expect(await postingHome(road, kept)(PAGE, DRAFT)).toEqual(POSTED);
		expect(asked).toHaveLength(2);
	});

	it("asks once more at once where what that machine read of the person's say was too old to post by", async () => {
		const { road, asked, paused, kept } = standIn(
			OLD,
			ran(0, postedWritten(POSTED)),
		);

		expect(await postingHome(road, kept)(PAGE, DRAFT)).toEqual(POSTED);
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
		const { road, asked, paused, kept } = standIn(
			OLD,
			...[1, 2, 3, 4, 5, 6].map(() => BUSY),
		);

		const refused = await postingHome(road, kept)(PAGE, DRAFT).catch(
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
		expect(refused.message).toContain("asked by K3STR1");
		expect(refused.message).toMatch(
			/Publish again in a few minutes; the draft is kept\.$/,
		);
	});

	it("has no road on a machine no machine made, and says where it posts from", async () => {
		const road: HomeRoad = {
			home: async () => undefined,
			acts: async () => {
				throw new Error("asked a node with no home");
			},
		};

		const refused = await postingHome(road, remembered())(PAGE, DRAFT).catch(
			(error: HomePostRefused) => error,
		);

		expect(refused).toMatchObject({ kind: "no-road" });
	});
});

describe("a refusal by the node that names any reason but a post under way", () => {
	it("ends at the first ask, as the refusal of 18 December would have", async () => {
		const { road, asked, paused, kept } = standIn(FED);

		const refused = await postingHome(road, kept)(PAGE, DRAFT).catch(
			(error: HomePostRefused) => error,
		);

		expect(refused).toMatchObject({ kind: "node" });
		expect(asked).toHaveLength(1);
		expect(paused).toEqual([]);
	});

	it.each([
		[
			"a run naming a folder",
			"kestrel runs what a worker it dialled asks only where its own node puts it, and this names a folder: ask it again naming none, and it begins in a scratch kestrel keeps for its hypha or for skiff",
		],
		[
			"an act held apart from its last run",
			"kestrel runs review-post no sooner than 600 s after its last run there ended, and its node, which has run none since it started at 14:00:00Z, counts from that start: nothing is queued, so ask it again at 14:10:00Z, as `mycelium act review-post --on kestrel`",
		],
		[
			"an act held apart whose run is under way",
			"kestrel runs review-post now, asked by K3STR1: nothing is queued, and that run may mend what this ask is for, so look again once it ends; where it still stands it runs no sooner than 600 s after that end, and an ask before then is told the second, as `mycelium act review-post --on kestrel`",
		],
		[
			"an act of another name under way",
			"kestrel runs pull-update now, asked by K3STR1: nothing is queued, so ask it again once that one ends, as `mycelium act pull-update --on kestrel`",
		],
		[
			"a machine at the most it runs for others",
			'a run "skiff" asked of kestrel, which dialled it, isn\'t taken: kestrel runs 8 already for other machines, the most it runs at once for them all: ask it again once one of them ends',
		],
		[
			"words that only hold a busy machine's",
			"review-post is refused for skiff; ask it again",
		],
	])(
		"asks no second time for %s, though its words say to ask again",
		async (_what, line) => {
			const { road, asked, paused, kept } = standIn(
				ran(255, "", `mycelium: ${line}`),
			);

			const refused = await postingHome(road, kept)(PAGE, DRAFT).catch(
				(error: HomePostRefused) => error,
			);

			expect(refused).toMatchObject({ kind: "node" });
			expect(String(refused)).toContain(line);
			expect(asked).toHaveLength(1);
			expect(paused).toEqual([]);
		},
	);

	it("says the reason in the node's words, that nothing was posted and the draft is kept", async () => {
		const refused = await refusal(FED);

		expect(refused.message).toContain(
			'"kestrel feeds no run that a worker it dialled asks yet, so nothing was started: ask it again with no input, its command reading what it needs itself"',
		);
		expect(refused.message).toContain(
			"Nothing was posted, and the draft is kept.",
		);
	});

	it("says to publish no more for it, and to put it to the steward by question", async () => {
		const refused = await refusal(FED);

		expect(refused.message).toContain("Publish no more for this cause");
		expect(refused.message).not.toMatch(/publish again/i);
		expect(refused.message).toContain(
			`put the act, the pull, its head ${HEAD} and the time of the person's line to the person's steward as a question (mesh_send to person)`,
		);
	});

	it("has no row laid and nothing rung for it", async () => {
		const refused = await refusal(FED);

		expect(refused.message).toMatch(
			/Ask the person for no word, lay no row and ring nothing for it\.$/,
		);
	});
});

describe("a second publish of a draft the node refused for a reason", () => {
	/** The asks of a second publish of `draft`, answered by `answers`. */
	async function second(draft: HomeDraft, ...answers: Ran[]) {
		const first = standIn(FED);
		await expect(
			postingHome(first.road, first.kept)(PAGE, DRAFT),
		).rejects.toMatchObject({ kind: "node" });
		const again = standIn(...answers);
		const ended = await postingHome(again.road, first.kept)(PAGE, draft).then(
			(posted) => posted,
			(error: HomePostRefused) => error,
		);
		return { ended, asked: again.asked, paused: again.paused };
	}

	it("asks the node once where it refuses the same way", async () => {
		const { ended, asked } = await second(DRAFT, FED);

		expect(ended).toMatchObject({ kind: "node" });
		expect(asked).toHaveLength(1);
	});

	it("asks once where that machine is posting for another, and says it asked once", async () => {
		const { ended, asked, paused } = await second(DRAFT, BUSY);

		expect(ended).toMatchObject({ kind: "busy" });
		expect(String(ended)).toContain("the one time this machine asked");
		expect(asked).toHaveLength(1);
		expect(paused).toEqual([]);
	});

	it("asks once where what that machine read was too old to post by", async () => {
		const { ended, asked } = await second(DRAFT, OLD);

		expect(ended).toMatchObject({ kind: "old" });
		expect(asked).toHaveLength(1);
	});

	it("posts where the one ask is taken, as once the node is mended", async () => {
		const { ended, asked } = await second(DRAFT, ran(0, postedWritten(POSTED)));

		expect(ended).toEqual(POSTED);
		expect(asked).toHaveLength(1);
	});

	it("asks a busy machine again for a draft that was changed since", async () => {
		const { ended, asked } = await second(
			{ ...DRAFT, body: "Reads well now." },
			BUSY,
			ran(0, postedWritten(POSTED)),
		);

		expect(ended).toEqual(POSTED);
		expect(asked).toHaveLength(2);
	});
});

describe("what is kept of each ask", () => {
	it("keeps one entry an ask, with how it ended, so the asks of a review can be counted", async () => {
		const { road, kept } = standIn(OLD, BUSY, ran(0, postedWritten(POSTED)));

		await postingHome(road, kept)(PAGE, DRAFT);

		expect(kept.asks.map((one) => [one.ask, one.code, one.ended])).toEqual([
			[1, ENDS.old, "old"],
			[2, 255, "busy"],
			[3, 0, "posted"],
		]);
		expect(new Set(kept.asks.map((one) => one.page))).toEqual(new Set([PAGE]));
		expect(new Set(kept.asks.map((one) => one.head))).toEqual(new Set([HEAD]));
	});

	it("keeps the one ask a refusal for a reason ends at", async () => {
		const { road, kept } = standIn(FED);

		await expect(postingHome(road, kept)(PAGE, DRAFT)).rejects.toMatchObject({
			kind: "node",
		});

		expect(kept.asks).toMatchObject([{ ask: 1, code: 255, ended: "node" }]);
	});

	it("keeps an ask that was stopped before it ended", async () => {
		const kept = remembered();
		const road: HomeRoad = {
			home: async () => "kestrel",
			acts: async () => {
				throw new Error("stopped");
			},
		};

		await expect(postingHome(road, kept)(PAGE, DRAFT)).rejects.toThrow(
			"stopped",
		);
		expect(kept.asks).toMatchObject([{ ask: 1, code: null, ended: "stopped" }]);
	});

	it("keeps the draft by a digest, and none of its words", async () => {
		const { road, kept } = standIn(FED);

		await expect(postingHome(road, kept)(PAGE, DRAFT)).rejects.toMatchObject({
			kind: "node",
		});

		const written = JSON.stringify(kept.asks);
		expect(kept.asks[0]?.draft).toMatch(/^[0-9a-f]{64}$/);
		expect(written).not.toContain(DRAFT.body);
		expect(written).not.toContain("Nice.");
		expect(written).not.toContain("app/shop.rb");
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
			"Publish no more for this cause",
		],
		[
			"a node from before an act took a word",
			ran(255, "", "mycelium: kestrel's node is from before an act's word"),
			"node",
			"to the person's steward as a question",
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
		[
			"a node that hung up before the act ended",
			ran(255, "", "mycelium: the node hung up before the run ended"),
		],
		[
			"a node whose answer was lost once it was asked",
			ran(
				255,
				"",
				"mycelium act: the node was asked, and its answer was lost, so the act may have run: broken pipe",
			),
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
