/**
 * What the person said at their own machine's node of a post on a
 * pull another machine sent a review for. A press to post was made
 * on a draft a session there showed them, which no draft from
 * another machine is, so it lets nothing go by this road; what holds
 * a post holds it here too, and their arrangement with the author
 * lets one go.
 */

import { describe, expect, it } from "vitest";
import {
	type NodeReads,
	nodeSaid,
	type SaidOf,
	sayAsker,
} from "../../../../../lib/core/review/posting/home/node-said.ts";
import type {
	Arranged,
	Arrangement,
	Bidding,
} from "../../../../../lib/mesh/biddings.ts";

const PAGE = "https://github.com/harbour/quay/pull/7";
const AT = Date.parse("2026-12-17T10:00:00Z");

const OF: SaidOf = {
	page: PAGE,
	host: "github.com",
	repository: "harbour/quay",
	pull: {
		open: true,
		head: "0123456789abcdef0123456789abcdef01234567",
		author: "robin",
		signedIn: "ada",
		asked: false,
		repo: "github:harbour/quay",
		paths: async () => ["docs/guide.md"],
		account: "41",
	},
};

const bid = (mode: Bidding["mode"]): Bidding => ({
	change: PAGE,
	mode,
	by: "press",
	surface: "desk",
	at: AT,
});

const arrangement = (more: Partial<Arrangement> = {}): Arrangement => ({
	host: "github.com",
	author: "robin",
	repository: "harbour/quay",
	paths: [],
	mode: "post",
	by: "press",
	surface: "desk",
	at: AT,
	...more,
});

/** A node that holds `bidding` on the pull and `arranged` with its author. */
function node(bidding?: Bidding, arranged?: Arrangement) {
	const asked: Arranged[] = [];
	const reads: NodeReads = {
		bidding: async () => ({
			heard: true,
			...(bidding === undefined ? {} : { bidding }),
		}),
		arrangement: async (of) => {
			asked.push(of);
			return arranged;
		},
	};
	return { reads, asked };
}

describe("the person's say at their own machine's node", () => {
	it("is nothing where they bid and arranged nothing", async () => {
		expect(await nodeSaid(node().reads, OF)).toBeUndefined();
	});

	it("holds the post where they declined one on the pull", async () => {
		expect(await nodeSaid(node(bid("decline")).reads, OF)).toEqual({
			says: "hold",
			why: `the person declined a post in their name on ${PAGE}`,
		});
	});

	it("holds it where they bid to be shown the review first, whatever they arranged", async () => {
		expect(await nodeSaid(node(bid("show"), arrangement()).reads, OF)).toEqual({
			says: "hold",
			why: `the person bid that a review of ${PAGE} is shown to them before it is posted`,
		});
	});

	it("lets nothing go by a press to post, made on a draft shown at that machine", async () => {
		expect(await nodeSaid(node(bid("post")).reads, OF)).toBeUndefined();
	});

	it("lets it go where they arranged a post with the pull's author, asked by the account's number", async () => {
		const { reads, asked } = node(undefined, arrangement());

		expect(await nodeSaid(reads, OF)).toEqual({
			says: "post",
			on: {
				by: "arrangement",
				surface: "desk",
				at: expect.any(String),
			},
		});
		expect(asked).toEqual([
			{
				host: "github.com",
				author: "robin",
				repository: "harbour/quay",
				account: "41",
				numbered: true,
			},
		]);
	});

	it("holds it where what they arranged is to be shown each review first", async () => {
		expect(
			await nodeSaid(node(undefined, arrangement({ mode: "show" })).reads, OF),
		).toEqual({
			says: "hold",
			why: "the person arranged that each review of robin's requests in harbour/quay is shown to them before it is posted",
		});
	});

	it("reads no arrangement narrowed to paths the pull strays outside", async () => {
		expect(
			await nodeSaid(
				node(undefined, arrangement({ paths: ["app"] })).reads,
				OF,
			),
		).toBeUndefined();
	});

	it("reads nothing where no node lists their biddings, lest an unheard decline be passed, and says it was not heard", async () => {
		const reads: NodeReads = {
			bidding: async () => ({ heard: false }),
			arrangement: async () => arrangement(),
		};

		expect(await nodeSaid(reads, OF)).toEqual({ says: "unheard" });
	});

	it("is not heard where the program has neither files laid nor a socket to ask", async () => {
		expect(await sayAsker(undefined, undefined)(OF)).toEqual({
			says: "unheard",
		});
	});

	it("asks the socket's readers where no files are laid, and the files alone where they are", async () => {
		const declined = node(bid("decline")).reads;
		const laid = () => ({ reads: node().reads });

		expect(await sayAsker(undefined, declined)(OF)).toMatchObject({
			says: "hold",
		});
		expect(await sayAsker(laid, declined)(OF)).toBeUndefined();
	});

	it.each([
		[{ why: "a file did not read" }, "unread", "a file did not read"],
		[{ old: "read too long before" }, "old", "read too long before"],
	] as const)(
		"says so where the files laid say nothing to post by",
		async (read, says, why) => {
			expect(await sayAsker(() => read, undefined)(OF)).toEqual({ says, why });
		},
	);
});
