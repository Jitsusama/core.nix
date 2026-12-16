/**
 * One press posts one review from one session. Where this machine's
 * record of posts says another session already posted a review of the
 * change by that very press, a session that showed the same review
 * holds its own.
 *
 * A press that names its showing lets go the draft of that mark in
 * whichever session's log holds a showing of it, and what a publish
 * left is kept in the publishing session's log alone. So two sessions
 * that each showed the same review of one change would each have
 * posted it on the one press.
 */

import { rmSync } from "node:fs";
import { beforeEach, describe, expect, it } from "vitest";
import {
	keepPosted,
	postedFile,
} from "../../../../lib/core/review/posting/posted.ts";
import { useStandInNode } from "../../../support/worker-node.ts";
import { link, REFUSED, windowHolding } from "../../support/asked-review.ts";
import {
	bid,
	MINUTE,
	made,
	nodeHolding,
	over,
} from "../../support/bidden-node.ts";

useStandInNode();
beforeEach(() => rmSync(postedFile(), { force: true }));

/** A review of `pull` that the session `id` posted by the press made at `at`. */
const postedBy = (id: string, pull: number, at: string) =>
	keepPosted(id, {
		change: `wren/oars#${pull}`,
		url: link(pull),
		what: "review",
		landed: 1,
		on: { by: "bidding", surface: "launcher", at },
	});

describe("a press another session already posted a review by", () => {
	it("lets no second session post the same review on it", async () => {
		const held: Record<string, object[]> = { bidding: [] };
		await nodeHolding(held);
		const { reviews, publishes, logs, posts, rows } = over(4241);
		await reviews();
		logs();
		const press = bid(4241, "post", made(-MINUTE));
		held.bidding = [{ ...press, showing: rows[0]?.showing }];
		postedBy("another-session", 4241, press.at);

		expect(await publishes()).toMatch(REFUSED);
		expect(posts(), "the review the other session posted").toBe(0);
	});

	it("lets the session that posted by it go on, as its own record is no other's", async () => {
		const held: Record<string, object[]> = { bidding: [] };
		await nodeHolding(held);
		const ctx = windowHolding();
		const { reviews, publishes, logs, posts, rows } = over(4242, ctx);
		await reviews();
		logs();
		const press = bid(4242, "post", made(-MINUTE));
		held.bidding = [{ ...press, showing: rows[0]?.showing }];
		postedBy(ctx.sessionManager.getSessionId(), 4242, press.at);

		expect(await publishes()).not.toMatch(/^⊘/);
		expect(posts()).toBe(1);
	});

	it("is another press where its time is another, so that one posts", async () => {
		const held: Record<string, object[]> = { bidding: [] };
		await nodeHolding(held);
		const { reviews, publishes, logs, posts, rows } = over(4243);
		await reviews();
		logs();
		const press = bid(4243, "post", made(-MINUTE));
		held.bidding = [{ ...press, showing: rows[0]?.showing }];
		postedBy("another-session", 4243, made(5 * MINUTE));

		expect(await publishes()).not.toMatch(/^⊘/);
		expect(posts()).toBe(1);
	});
});
