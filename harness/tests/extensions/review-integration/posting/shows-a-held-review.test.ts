/**
 * A review the posting gate holds for the person's say is shown to
 * them on a row, and goes by their press to post it there: the draft
 * they were shown, once, and no other.
 *
 * Joel, 14 December, of a request he did not expect: "i will want for
 * us to internally review it but then i should be prompted before
 * posting". Until 16 December a session nobody was behind was told to
 * tell the cell that asked for its work, and a press on a row let
 * nothing go.
 */

import { existsSync, readFileSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { shownFolder } from "../../../../extensions/review-integration/tools/draft-shown.ts";
import { postedFile } from "../../../../lib/core/review/posting/posted.ts";
import { stateDir } from "../../../../lib/internal/paths.ts";
import { isRecord } from "../../../../lib/internal/record.ts";
import type { Shown } from "../../../../lib/internal/session/held-review.ts";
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

/** What a session nobody is behind is told to do where no row is laid. */
const TELL_ABOVE = /tell the cell that asked for this work/;

const ON_A_ROW =
	/The review is shown to them as it stands, on a row of their list with a press to post it and a press to decline\. It goes by this same call once they press to post it/;

/** Why a row says it is shown again, where it says so. */
const again = (row: object | undefined): unknown =>
	row !== undefined && "again" in row ? row.again : undefined;

/** A press made a minute from now: after everything the case shows. */
const pressed = (pull: number, mode: string) => bid(pull, mode, made(-MINUTE));

useStandInNode();
beforeEach(() => rmSync(postedFile(), { force: true }));
afterEach(() => vi.useRealTimers());

/** Hold the clock, and answer a call that moves it on a minute. */
const clock = () => {
	let now = Date.now();
	vi.useFakeTimers({ toFake: ["Date"] });
	vi.setSystemTime(now);
	return () => {
		now += MINUTE;
		vi.setSystemTime(now);
	};
};

describe("a review nothing the person said or arranged lets go", () => {
	it("is shown to them on a row, as a document, with why it waits", async () => {
		await nodeHolding({ bidding: [] });
		const { reviews, rows, posts } = over(4201);

		const refused = await reviews("request-changes");

		expect(refused).toMatch(REFUSED);
		expect(refused).toMatch(ON_A_ROW);
		expect(refused).not.toMatch(TELL_ABOVE);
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
				showing: expect.stringMatching(/^[0-9a-f]{64}$/),
			},
		]);
		expect(readFileSync(rows[0]?.file ?? "", "utf8")).toContain(
			"Looks fine in the shallow end.",
		);
	});

	it("says in the document all a press would send, a thread it resolves with it", async () => {
		await nodeHolding({ bidding: [] });
		const { call, resolves, publishes, rows } = over(4215);
		await call("review_see", 4215, { action: "diff" });
		await call("review_see", 4215, { action: "threads" });
		await resolves();

		expect(await publishes()).toMatch(ON_A_ROW);
		const document = readFileSync(rows[0]?.file ?? "", "utf8");
		expect(document).toMatch(/^## What Posting This Sends/);
		expect(document).toMatch(/- Resolves /);
	});

	it("writes the document where a fenced session's commands can't, not in the temporary folder", async () => {
		await nodeHolding({ bidding: [] });
		const { reviews, rows } = over(4216);
		await reviews();

		expect(dirname(rows[0]?.file ?? "")).toBe(shownFolder());
		expect(shownFolder()).toBe(join(stateDir("review-integration"), "shown"));
	});

	it("is said at the first read of its change to be shown by its publish, with no cell to tell", async () => {
		await nodeHolding({ bidding: [] });
		const { call } = over(4210);

		const read = await call("review_see", 4210, { action: "change" });

		expect(read).toMatch(
			/Finish the review whole and publish it with review_draft: while it waits on them the publish posts nothing, and shows the review to them on a row/,
		);
		expect(read).not.toMatch(/tell the cell that asked|orchestrator/);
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

	it("is spent by the post it let go: the same words drafted again are held", async () => {
		const held: Record<string, object[]> = { bidding: [] };
		await nodeHolding(held);
		const { reviews, drafts, publishes, logs, posts } = over(4217);
		await reviews();
		logs();
		held.bidding = [pressed(4217, "post")];
		await publishes();
		logs();
		await drafts("comment");

		expect(await publishes()).toMatch(REFUSED);
		expect(posts(), "the one their press let go, and no second").toBe(1);
	});

	it("holds a draft cut down after they pressed, though all of it was shown", async () => {
		const held: Record<string, object[]> = { bidding: [] };
		await nodeHolding(held);
		const { call, resolves, drafts, publishes, logs, posts } = over(4218);
		await call("review_see", 4218, { action: "diff" });
		await call("review_see", 4218, { action: "threads" });
		const [, item] = /#(\S+) queued/.exec(await resolves()) ?? [];
		await drafts("request-changes");
		await publishes();
		logs();
		held.bidding = [pressed(4218, "post")];
		await call("review_draft", 4218, { action: "drop", item });

		expect(await publishes()).toMatch(ON_A_ROW);
		expect(posts()).toBe(0);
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
		expect(
			rows.map(again),
			"the second row says their press could not be matched",
		).toEqual([undefined, "pressed"]);
	});

	it("says so on the row where it is shown again for a draft that changed, with no press of theirs", async () => {
		await nodeHolding({ bidding: [] });
		const { reviews, drafts, publishes, logs, rows } = over(4222);
		await reviews();
		logs();
		await drafts("approve", "On second thought, ship it.");

		expect(await publishes()).toMatch(ON_A_ROW);
		expect(rows.map(again)).toEqual([undefined, "changed"]);
	});

	it("keeps a line of its own, once, where it was told they pressed to post and their node holds no such press", async () => {
		const tick = clock();
		await nodeHolding({ bidding: [] });
		const { reviews, publishes, logs, rows, told, unkept } = over(4223);
		await reviews();
		logs();
		tick();
		told("Post It", rows[0]?.file ?? "");

		expect(await publishes()).toMatch(ON_A_ROW);
		expect(unkept()).toEqual([
			{ change: link(4223), told: expect.any(Number) },
		]);
		logs();
		await publishes();
		expect(unkept(), "one line for one press told").toHaveLength(1);
		expect(rows, "and no second row for it").toHaveLength(1);
	});

	it("keeps no such line for a press told of another row, or for a press to decline", async () => {
		const tick = clock();
		await nodeHolding({ bidding: [] });
		const { reviews, publishes, logs, rows, told, unkept } = over(4224);
		await reviews();
		logs();
		tick();
		told("Post It", "/elsewhere/another-review.md");
		told("Don't Post It", rows[0]?.file ?? "");

		await publishes();
		expect(unkept()).toEqual([]);
	});

	it("keeps no such line where their node holds the press and the review goes by it", async () => {
		const held: Record<string, object[]> = { bidding: [] };
		await nodeHolding(held);
		const { reviews, publishes, logs, rows, told, unkept, posts } = over(4225);
		await reviews();
		logs();
		held.bidding = [pressed(4225, "post")];
		told("Post It", rows[0]?.file ?? "");

		await publishes();
		expect(posts()).toBe(1);
		expect(unkept()).toEqual([]);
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

	it("is shown again, once, where they pressed to post and it can't be read as what they pressed on", async () => {
		const held: Record<string, object[]> = { bidding: [] };
		await nodeHolding(held);
		const { reviews, publishes, logs, rows, posts } = over(4206);
		await reviews();
		logs();
		// Their machine's clock reads the press as made before the showing.
		held.bidding = [bid(4206, "post", made(MINUTE))];

		expect(await publishes()).toMatch(ON_A_ROW);
		expect(rows).toHaveLength(2);
		expect(again(rows[1]), "and says why it is back").toBe("pressed");
		logs();
		expect(await publishes()).toMatch(ON_A_ROW);
		expect(rows, "not at every try, while that press stands").toHaveLength(2);
		expect(posts()).toBe(0);
	});

	it("is shown again once a day has passed, when its row has left their list", async () => {
		await nodeHolding({ bidding: [] });
		const { reviews, publishes, logs, rows } = over(4219);
		await reviews();
		logs();
		vi.useFakeTimers({ toFake: ["Date"] });
		vi.setSystemTime(Date.now() + 25 * 60 * MINUTE);

		expect(await publishes()).toMatch(ON_A_ROW);
		expect(rows).toHaveLength(2);
		expect(again(rows[1]), "and says it went unanswered").toBe("unanswered");
	});

	it("comes back, a day on from a press to post their node holds none of, saying the press was not matched and never that it went unanswered", async () => {
		const tick = clock();
		await nodeHolding({ bidding: [] });
		const { reviews, publishes, logs, rows, told } = over(4227);
		await reviews();
		logs();
		tick();
		told("Post It", rows[0]?.file ?? "");
		vi.setSystemTime(Date.now() + 25 * 60 * MINUTE);

		expect(await publishes()).toMatch(ON_A_ROW);
		expect(rows).toHaveLength(2);
		expect(again(rows[1]), "a row they answered").toBe("pressed");
	});

	it("is laid no row again, a day on from a press not to post it their node holds none of, and says they pressed so", async () => {
		const tick = clock();
		await nodeHolding({ bidding: [] });
		const { reviews, publishes, logs, rows, told } = over(4228);
		await reviews();
		logs();
		tick();
		told("Don't Post It", rows[0]?.file ?? "");
		vi.setSystemTime(Date.now() + 25 * 60 * MINUTE);

		expect(await publishes()).toMatch(
			/The person pressed not to post it on its row, so it is not shown to them again: leave it a draft, and say so in your reply\.$/,
		);
		expect(rows, "the row they answered, and no second").toHaveLength(1);
	});

	it("is laid no row for a draft that changed after such a press not to post, as none is on a change they declined", async () => {
		const tick = clock();
		await nodeHolding({ bidding: [] });
		const { reviews, drafts, publishes, logs, rows, told } = over(4229);
		await reviews();
		logs();
		tick();
		told("Don't Post It", rows[0]?.file ?? "");
		await drafts("approve", "On second thought, ship it.");

		expect(await publishes()).toMatch(/leave it a draft/);
		expect(rows, "the row they answered, and no second").toHaveLength(1);
	});

	it("is laid no second row, a day and more on, while the first still stands on their list, and keeps no second showing", async () => {
		await nodeHolding({ bidding: [] });
		const { reviews, publishes, logs, mesh, stub } = over(4226);
		await reviews();
		logs();
		vi.useFakeTimers({ toFake: ["Date"] });
		vi.setSystemTime(Date.now() + 25 * 60 * MINUTE);
		mesh.answers = {
			laid: false,
			stands: true,
			why: "Its row still stands on their list, so it is not laid again.",
		} as Shown;

		const refused = await publishes();

		expect(refused).toMatch(ON_A_ROW);
		expect(refused).toMatch(
			/Its row still stands on their list, so it is not laid again\.$/,
		);
		expect(
			stub.entries.filter((one) => one.customType === "review-shown"),
			"the first showing, and no second",
		).toHaveLength(1);
	});

	it("is shown on no row by a plan, which sends nothing", async () => {
		await nodeHolding({ bidding: [] });
		const { reviews, plans, rows } = over(4207);
		await reviews();
		rows.length = 0;

		expect(await plans()).toMatch(TELL_ABOVE);
		expect(rows).toEqual([]);
	});

	it("is told to the cell that asked as before where no node can be asked, since no press could come back", async () => {
		const { reviews, rows } = over(4208);

		expect(await reviews()).toMatch(TELL_ABOVE);
		expect(rows).toEqual([]);
	});

	it("keeps no showing where nothing lays the row, and says so as before", async () => {
		await nodeHolding({ bidding: [] });
		const { stub, reviews } = over(4209);
		stub.handlers.clear();

		expect(await reviews()).toMatch(TELL_ABOVE);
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

	it("goes once they type to the session, after it was shown, that it be posted", async () => {
		const tick = clock();
		await nodeHolding({
			bidding: [],
			arrangement: [arranged({ mode: "show" })],
		});
		const { reviews, publishes, logs, types, posts } = over(
			4220,
			windowHolding("look at morgan's pool work", `review ${link(4220)}`),
		);
		tick();
		expect(await reviews()).toMatch(ON_A_ROW);
		logs();
		tick();
		types("post it");

		expect(await publishes()).not.toMatch(/^⊘/);
		expect(posts()).toBe(1);
		expect(wentOn()).toEqual([{ by: "line" }]);
	});

	it("holds through a line that asked for a post before it was shown, of whatever the session was then at", async () => {
		const tick = clock();
		await nodeHolding({
			bidding: [],
			arrangement: [arranged({ mode: "show" })],
		});
		const { reviews, publishes, logs, posts } = over(
			4221,
			windowHolding("look at morgan's pool work", "post it"),
		);
		tick();
		expect(await reviews()).toMatch(ON_A_ROW);
		logs();

		expect(await publishes()).toMatch(ON_A_ROW);
		expect(posts()).toBe(0);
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

		expect(await reviews()).toMatch(TELL_ABOVE);
		expect(rows).toEqual([]);
		expect(existsSync(postedFile()), "nothing is recorded as posted").toBe(
			false,
		);
	});
});
