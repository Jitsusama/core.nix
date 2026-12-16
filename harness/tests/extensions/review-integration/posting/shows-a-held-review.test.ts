/**
 * A review the posting gate holds for the person's say is shown to
 * them on a row, and goes by their press to post it there: the draft
 * they were shown, and no later one.
 *
 * Joel, 14 December, of a request he did not expect: "i will want for
 * us to internally review it but then i should be prompted before
 * posting". Until 16 December a session nobody was behind was told to
 * tell its orchestrator, and a press on a row let nothing go.
 */

import { existsSync, readFileSync, rmSync } from "node:fs";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { postedFile } from "../../../../lib/core/review/posting/posted.ts";
import { isRecord } from "../../../../lib/internal/record.ts";
import { useStandInNode } from "../../../support/worker-node.ts";
import { link, REFUSED, windowHolding } from "../../support/asked-review.ts";
import {
	arranged,
	bid,
	MINUTE,
	made,
	nodeHolding,
	over,
	wentOn,
} from "../../support/bidden-node.ts";

const ON_A_ROW =
	/The review is shown to them as it stands, on a row of their list with a press to post it and a press to decline\. It goes by this same call once they press to post it/;

/** A press made a minute from now: after everything the case shows. */
const pressed = (pull: number, mode: string) => bid(pull, mode, made(-MINUTE));

useStandInNode();
beforeEach(() => rmSync(postedFile(), { force: true }));

describe("a review nothing the person said or arranged lets go", () => {
	it("is shown to them on a row, as a document, with why it waits", async () => {
		await nodeHolding({ bidding: [] });
		const { reviews, rows, posts } = over(4201);

		const refused = await reviews("request-changes");

		expect(refused).toMatch(REFUSED);
		expect(refused).toMatch(ON_A_ROW);
		expect(refused).not.toMatch(/orchestrator/);
		expect(posts()).toBe(0);
		expect(rows).toEqual([
			{
				change: link(4201),
				label: "Harbour/world#4201",
				author: "morgan",
				file: expect.stringMatching(/^\/.*\.md$/),
				verdict: "request-changes",
				remarks: 0,
				held: "unexpected",
			},
		]);
		expect(readFileSync(rows[0]?.file ?? "", "utf8")).toContain(
			"Looks fine in the shallow end.",
		);
	});

	it("is said at the first read of its change to be shown by its publish, with no orchestrator to tell", async () => {
		await nodeHolding({ bidding: [] });
		const { call } = over(4210);

		const read = await call("review_see", 4210, { action: "change" });

		expect(read).toMatch(
			/Finish the review whole and publish it with review_draft: the publish posts nothing, and shows the review to them on a row/,
		);
		expect(read).not.toMatch(/orchestrator/);
	});

	it("goes once they press to post it, and says their bidding let it", async () => {
		const held: Record<string, object[]> = { bidding: [] };
		await nodeHolding(held);
		const { reviews, publishes, logs, posts, stub } = over(4202);
		await reviews();
		logs();
		const press = pressed(4202, "post");
		held.bidding = [press];

		expect(await publishes()).not.toMatch(/^⊘/);
		expect(posts()).toBe(1);
		expect(wentOn()).toEqual([
			{ by: "bidding", surface: "launcher", at: press.at },
		]);
		expect(
			stub.emitted
				.filter((one) => one.event === "session:landed:v1")
				.map((one) => (isRecord(one.data) ? one.data.posted : undefined)),
		).toEqual([expect.objectContaining({ on: "bidding", posts: 1 })]);
	});

	it("holds a draft that changed after they pressed, and shows it again", async () => {
		const held: Record<string, object[]> = { bidding: [] };
		await nodeHolding(held);
		const { reviews, drafts, publishes, logs, posts, rows } = over(4203);
		await reviews();
		logs();
		held.bidding = [pressed(4203, "post")];
		await drafts("approve", "On second thought, ship it.");

		expect(await publishes()).toMatch(ON_A_ROW);
		expect(posts()).toBe(0);
		expect(rows.map((row) => row.verdict)).toEqual(["comment", "approve"]);
	});

	it("lets no answer in a thread go by their press, which is for the review they were shown", async () => {
		const held: Record<string, object[]> = { bidding: [] };
		await nodeHolding(held);
		const { reviews, says, logs } = over(4204);
		await reviews();
		logs();
		held.bidding = [pressed(4204, "post")];

		expect(await says()).toMatch(REFUSED);
		expect(wentOn()).toEqual([]);
	});

	it("is shown once, however often its publish is tried", async () => {
		await nodeHolding({ bidding: [] });
		const { reviews, publishes, logs, rows } = over(4205);
		await reviews();
		logs();

		expect(await publishes()).toMatch(ON_A_ROW);
		expect(rows).toHaveLength(1);
	});

	it("is shown again where they pressed to post and it can't be read as what they pressed on", async () => {
		await nodeHolding({ bidding: [bid(4206, "post")] });
		const { reviews, publishes, logs, rows } = over(4206);
		await reviews();
		logs();

		expect(await publishes()).toMatch(ON_A_ROW);
		expect(rows).toHaveLength(2);
	});

	it("is shown on no row by a plan, which sends nothing", async () => {
		await nodeHolding({ bidding: [] });
		const { reviews, plans, rows } = over(4207);
		await reviews();
		rows.length = 0;

		expect(await plans()).toMatch(/tell your orchestrator/);
		expect(rows).toEqual([]);
	});

	it("is told to its orchestrator as before where no node can be asked, since no press could come back", async () => {
		const { reviews, rows } = over(4208);

		expect(await reviews()).toMatch(/tell your orchestrator/);
		expect(rows).toEqual([]);
	});

	it("keeps no showing where nothing lays the row, and says so as before", async () => {
		await nodeHolding({ bidding: [] });
		const { stub, reviews } = over(4209);
		stub.handlers.clear();

		expect(await reviews()).toMatch(/tell your orchestrator/);
		expect(
			stub.entries.map((one) => one.customType),
			"what was shown to nobody is kept as no showing",
		).not.toContain("review-shown");
	});
});

describe("a review the person asked to see first", () => {
	it("is shown on a row that says they asked, where they bid so on the change", async () => {
		await nodeHolding({ bidding: [bid(4211, "show")] });
		const { reviews, rows } = over(
			4211,
			windowHolding("look at morgan's pool work", `review ${link(4211)}`),
		);

		expect(await reviews()).toMatch(ON_A_ROW);
		expect(rows).toMatchObject([{ change: link(4211), held: "asked" }]);
	});

	it("goes by their press to post over their arrangement that each is shown first", async () => {
		const held: Record<string, object[]> = {
			bidding: [],
			arrangement: [arranged({ mode: "show" })],
		};
		await nodeHolding(held);
		const { reviews, publishes, logs, posts, rows } = over(4212);

		expect(await reviews()).toMatch(ON_A_ROW);
		expect(rows).toMatchObject([{ held: "asked" }]);
		logs();
		held.bidding = [pressed(4212, "post")];

		expect(await publishes()).not.toMatch(/^⊘/);
		expect(posts()).toBe(1);
		expect(wentOn()).toMatchObject([{ by: "bidding" }]);
	});

	it("is shown no more on a change they declined", async () => {
		const held: Record<string, object[]> = { bidding: [] };
		await nodeHolding(held);
		const { reviews, publishes, logs, posts, rows } = over(4213);
		await reviews();
		logs();
		held.bidding = [pressed(4213, "decline")];

		expect(await publishes()).toMatch(/^⊘ The person declined a post/);
		expect(posts()).toBe(0);
		expect(rows).toHaveLength(1);
	});

	it("is shown on no row in the strict sandbox, which reads nothing they bid", async () => {
		await nodeHolding({ bidding: [bid(4214, "show")] });
		vi.stubEnv("PI_SANDBOX", "strict");
		const { reviews, rows } = over(4214);

		expect(await reviews()).toMatch(/tell your orchestrator/);
		expect(rows).toEqual([]);
		expect(existsSync(postedFile())).toBe(false);
	});
});
