/**
 * A press on a held review's row says which showing it was made on,
 * and the posting gate lets go the draft of that showing and no other.
 *
 * Until a press named its showing the gate took the newest one shown
 * before the bidding's time, which is two machines' clocks: a press
 * made on a laptop, read against a row laid on a cloud machine. Our
 * security desk and the posting rule's owner, 16 December, of a
 * press read by its change and time alone.
 *
 * One press posts one review from one session. A press that names
 * its showing lets go the draft of that mark in whichever session's
 * log holds a showing of it, and what a publish left is kept in the
 * publishing session's log alone; so two sessions that each showed
 * the same review of one change would each have posted it on the one
 * press. Where this machine's record of posts says another session
 * already posted a review of the change by that very press, a
 * session that showed the same review holds its own.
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

describe("a press that names the showing it was made on", () => {
	it("is offered by the row, which carries one mark of what it shows", async () => {
		await nodeHolding({ bidding: [] });
		const { reviews, drafts, publishes, logs, rows } = over(4231);
		await reviews();
		logs();
		await drafts("approve", "On second thought, ship it.");
		await publishes();

		const [first, second] = rows.map((row) => row.showing);
		expect(first).toMatch(/^[0-9a-f]{64}$/);
		expect(second).toMatch(/^[0-9a-f]{64}$/);
		expect(second, "another draft shows under another mark").not.toBe(first);
	});

	it("lets the draft of that showing go, though its clock reads before the row was laid", async () => {
		const held: Record<string, object[]> = { bidding: [] };
		await nodeHolding(held);
		const { reviews, publishes, logs, posts, rows } = over(4232);
		await reviews();
		logs();
		const early = bid(4232, "post", made(10 * MINUTE));
		held.bidding = [{ ...early, showing: rows[0]?.showing }];

		expect(await publishes()).not.toMatch(/^⊘/);
		expect(posts()).toBe(1);
	});

	it("is read by its time where it names none, so the same early press lets nothing go", async () => {
		const held: Record<string, object[]> = { bidding: [] };
		await nodeHolding(held);
		const { reviews, publishes, logs, posts } = over(4233);
		await reviews();
		logs();
		held.bidding = [bid(4233, "post", made(10 * MINUTE))];

		expect(await publishes()).toMatch(REFUSED);
		expect(posts()).toBe(0);
	});

	it("holds a draft shown since, though the press was made after that showing too", async () => {
		const held: Record<string, object[]> = { bidding: [] };
		await nodeHolding(held);
		const { reviews, drafts, publishes, logs, posts, rows } = over(4234);
		await reviews();
		logs();
		await drafts("approve", "On second thought, ship it.");
		await publishes();
		logs();
		const late = bid(4234, "post", made(-MINUTE));
		held.bidding = [{ ...late, showing: rows[0]?.showing }];

		expect(await publishes()).toMatch(REFUSED);
		expect(posts(), "the approval they were not pressing on").toBe(0);
	});

	it("holds every post where the mark is none a node keeps, since what they pressed on can't be told", async () => {
		const held: Record<string, object[]> = { bidding: [] };
		await nodeHolding(held);
		const { reviews, publishes, logs, posts } = over(4235);
		await reviews();
		logs();
		held.bidding = [
			{ ...bid(4235, "post", made(-MINUTE)), showing: "not a mark" },
		];

		expect(await publishes()).toMatch(REFUSED);
		expect(posts()).toBe(0);
	});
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
