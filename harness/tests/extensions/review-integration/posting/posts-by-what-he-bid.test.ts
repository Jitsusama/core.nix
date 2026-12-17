/**
 * What the person bid of a post on a change, and what they arranged
 * with its author, are read from their machine's node and obeyed by
 * the tools that post, on a machine made for agents as at their desk.
 *
 * Joel, 14 December: "if i just say review it should auto post, if i
 * say it should give me an overview before posting, it should wait on
 * me". Until 16 December the node kept both says and nothing here
 * read either, so a press on a review's row opened no post, and a
 * review written on a worker machine could not know what he pressed.
 */

import { rmSync } from "node:fs";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { postedFile } from "../../../../lib/core/review/posting/posted.ts";
import { automatedText } from "../../../../lib/internal/automated.ts";
import { packageConfigPath } from "../../../../lib/internal/paths.ts";
import { isRecord } from "../../../../lib/internal/record.ts";
import { START_HANDED } from "../../../../lib/internal/session/person-behind.ts";
import { useStandInNode } from "../../../support/worker-node.ts";
import {
	drivenOver,
	link,
	REFUSED,
	windowHolding,
} from "../../support/asked-review.ts";
import {
	arranged,
	bid,
	cellsStart,
	listing,
	MINUTE,
	made,
	nodeHolding,
	over,
	personsStart,
	wentOn,
} from "../../support/bidden-node.ts";

const SHOWN_FIRST =
	/^⊘ The person bid at their launcher on \S+ that a review of this change is shown to them before it is posted/;
const DECLINED =
	/^⊘ The person declined a post in their name on this change at their launcher on /;
const ARRANGED_SHOWN =
	/^⊘ What the person arranged at their launcher on \S+ for Morgan's requests in harbour\/world is that each review is shown to them before it is posted/;

useStandInNode();
beforeEach(() => rmSync(postedFile(), { force: true }));
afterEach(() => rmSync(packageConfigPath(), { force: true }));

describe("a session nobody is behind, on a change the person bid on", () => {
	it("posts no review where they bid a post of a draft they were never shown", async () => {
		await nodeHolding({ bidding: [bid(4101, "post")] });
		const { reviews, posts } = over(4101);

		expect(await reviews()).toMatch(REFUSED);
		expect(posts()).toBe(0);
	});

	it("posts no answer in a thread there either", async () => {
		await nodeHolding({ bidding: [bid(4102, "post")] });
		const { says } = over(4102);

		expect(await says()).toMatch(REFUSED);
		expect(wentOn()).toEqual([]);
	});

	it("lets nothing go by their arrangement where the node lists no biddings, which may hide a decline", async () => {
		await nodeHolding({ arrangement: [arranged()] });
		const { reviews, posts, rows } = over(4104);

		expect(await reviews()).toMatch(
			/^⊘ morgan wrote this change.* tell the cell that asked for this work/,
		);
		expect(posts()).toBe(0);
		expect(rows, "no press could come back, so no row is laid").toEqual([]);
	});

	it("lets nothing go by their arrangement where the node's record of the change doesn't read whole", async () => {
		await nodeHolding({
			bidding: [{ ...bid(4106, "decline"), at: "this morning" }],
			arrangement: [arranged()],
		});
		const { reviews, posts } = over(4106);

		expect(await reviews()).toMatch(REFUSED);
		expect(posts()).toBe(0);
	});

	it("reads nothing in the strict sandbox, whose sessions a node lists neither to", async () => {
		const heard = await nodeHolding({
			bidding: [],
			arrangement: [arranged()],
		});
		vi.stubEnv("PI_SANDBOX", "strict");
		const { reviews, posts } = over(4105);

		expect(await reviews()).toMatch(REFUSED);
		expect(posts()).toBe(0);
		expect(
			heard.connections.flatMap((on) => on.said).filter(isRecord),
			"the node is asked for neither",
		).not.toContainEqual(expect.objectContaining({ ask: "list" }));
	});
});

describe("a bidding that holds a post back", () => {
	it("holds a review they bid to be shown first through the line that asks for the review", async () => {
		await nodeHolding({ bidding: [bid(4111, "show")] });
		const { reviews, posts } = over(
			4111,
			windowHolding("look at morgan's pool work", `review ${link(4111)}`),
		);

		expect(await reviews()).toMatch(SHOWN_FIRST);
		expect(posts()).toBe(0);
	});

	it("says so where the change is first read, and that publishing the review is what shows it", async () => {
		await nodeHolding({ bidding: [bid(4112, "show", made(-MINUTE))] });
		const { call, rows } = over(4112, windowHolding(`review ${link(4112)}`));

		expect(await call("review_see", 4112, { action: "change" })).toMatch(
			/shown to them before it is posted.*Finish the review whole and publish it with review_draft: while it waits on them the publish posts nothing, and shows the review to them on a row/s,
		);
		expect(rows, "a read lays no row").toEqual([]);
	});

	it("holds a review on a change they declined, though its author is on their list", async () => {
		listing([{ author: "morgan" }]);
		await nodeHolding({ bidding: [bid(4113, "decline")] });
		const { reviews, posts } = over(4113);

		expect(await reviews()).toMatch(DECLINED);
		expect(posts()).toBe(0);
	});

	it("holds nothing on a change they bid nothing on, though they declined another", async () => {
		await nodeHolding({ bidding: [bid(4199, "decline")] });
		const { reviews, posts } = over(
			4103,
			windowHolding("look at morgan's pool work", `review ${link(4103)}`),
		);

		expect(await reviews()).not.toMatch(/^⊘/);
		expect(posts()).toBe(1);
	});

	it("gives way to a line they typed to the session after it that asks for the post by the change's name", async () => {
		await nodeHolding({ bidding: [bid(4114, "decline")] });
		// Where a node can be asked of the start, a log's first line may be
		// the start's own words, so the line that counts is a later one.
		const { reviews, posts } = over(
			4114,
			windowHolding(
				"look at morgan's pool work",
				`post your review of ${link(4114)}`,
			),
		);

		expect(await reviews()).not.toMatch(/^⊘/);
		expect(posts()).toBe(1);
		expect(wentOn()).toEqual([{ by: "line" }]);
	});

	it.each([
		["says not to post", `don't post your review of ${link(4119)}`],
		["speaks of something else", "how is the pool work going?"],
		[
			"the harness wrote",
			automatedText("a peer's word", `post your review of ${link(4119)}`),
		],
		["asks for a post and names no change", "post it"],
		["asks for the review", `write a review of ${link(4119)}`],
		["asks to be sent the review", `send me a review of ${link(4119)} first`],
		["asks for a word to its author", "thank morgan for the fix"],
		["asks someone a question", "ask Sam whether the pool is heated"],
		["asks for a remark mended", "address the second remark"],
		["asks for the review once more", "send it to me again"],
		[
			"asks for the post once something else is done",
			`post your review of ${link(4119)} after I have read it`,
		],
		[
			"asks for the post of another change",
			`post your review of ${link(4198)}`,
		],
	])("holds through a later line that %s", async (_what, line) => {
		await nodeHolding({ bidding: [bid(4119, "decline")] });
		const { reviews, posts } = over(
			4119,
			windowHolding("look at morgan's pool work", line),
		);

		expect(await reviews()).toMatch(DECLINED);
		expect(posts()).toBe(0);
	});

	it("holds through a fleet run's log, whose lines are its asker's, though they arranged a post with its author", async () => {
		vi.stubEnv("SUBAGENT_RUN_ID", "run-1");
		await nodeHolding({
			bidding: [bid(4132, "decline")],
			arrangement: [arranged()],
		});
		const { reviews, posts } = over(
			4132,
			windowHolding(
				"look at morgan's pool work",
				`post your review of ${link(4132)}`,
			),
		);

		expect(await reviews()).toMatch(DECLINED);
		expect(posts()).toBe(0);
	});

	it("holds through a line that asked for the post before it", async () => {
		await nodeHolding({ bidding: [bid(4120, "decline", made(-MINUTE))] });
		const { reviews, posts } = over(
			4120,
			windowHolding("look at morgan's pool work", "post it"),
		);

		expect(await reviews()).toMatch(DECLINED);
		expect(posts()).toBe(0);
	});

	it("gives way to their own ask of the session's start after it, whose words ask for the post", async () => {
		await nodeHolding(
			{ bidding: [bid(4116, "decline", made(2 * MINUTE))] },
			personsStart(MINUTE),
		);
		const { reviews, posts } = over(
			4116,
			windowHolding(`review ${link(4116)} and post it`),
		);

		expect(await reviews()).not.toMatch(/^⊘/);
		expect(posts()).toBe(1);
		expect(wentOn()).toEqual([{ by: "start", from: "kestrel" }]);
	});

	it("holds through their own later start whose words ask only for the review", async () => {
		await nodeHolding(
			{ bidding: [bid(4110, "decline", made(2 * MINUTE))] },
			personsStart(MINUTE),
		);
		const { reviews, posts } = over(
			4110,
			windowHolding(`review ${link(4110)}`),
		);

		expect(await reviews()).toMatch(DECLINED);
		expect(posts()).toBe(0);
	});

	it("gives way to a start they asked after it, though the log holds older lines of theirs", async () => {
		const now = Date.now();
		vi.useFakeTimers({ toFake: ["Date"] });
		vi.setSystemTime(now - 10 * MINUTE);
		const ctx = windowHolding("look at morgan's pool work", "and the tides");
		vi.setSystemTime(now);
		ctx.sessionManager.appendCustomEntry(START_HANDED, {
			first: `post your review of ${link(4109)}`,
			files: false,
			later: [],
		});
		await nodeHolding(
			{ bidding: [bid(4109, "decline", made(5 * MINUTE))] },
			personsStart(MINUTE),
		);
		const { reviews, posts } = over(4109, ctx);

		expect(await reviews()).not.toMatch(/^⊘/);
		expect(posts()).toBe(1);
	});

	it("holds through a start they asked before it", async () => {
		await nodeHolding(
			{ bidding: [bid(4117, "decline", made(MINUTE))] },
			personsStart(2 * MINUTE),
		);
		const { reviews, posts } = over(4117, windowHolding("post it"));

		expect(await reviews()).toMatch(DECLINED);
		expect(posts()).toBe(0);
	});

	it("holds through a later start a cell asked, whose word that they are behind it is the cell's", async () => {
		await nodeHolding(
			{ bidding: [bid(4118, "decline", made(2 * MINUTE))] },
			cellsStart(MINUTE),
		);
		const { reviews, posts } = over(4118, windowHolding("post it"));

		expect(await reviews()).toMatch(DECLINED);
		expect(posts()).toBe(0);
	});

	it("holds nothing on the person's own change", async () => {
		await nodeHolding({ bidding: [bid(4115, "decline")] });
		const { reviews, posts } = drivenOverOwn(4115);

		expect(await reviews()).not.toMatch(/^⊘/);
		expect(posts()).toBe(1);
		expect(wentOn()).toEqual([{ by: "own" }]);
	});
});

/** A session over change `pull` whose host says morgan, its author, is signed in. */
const drivenOverOwn = (pull: number) => {
	const session = drivenOver(pull, windowHolding(), {
		"api user": { stdout: JSON.stringify({ login: "morgan", name: "Morgan" }) },
	});
	return { ...session, reviews: () => session.reviewsAs("comment") };
};

/** A diff of two files, one of which shows no path: git quoted its name. */
const QUOTED = [
	"diff --git a/lib/pool.rb b/lib/pool.rb",
	"index 1111111..2222222 100644",
	"--- a/lib/pool.rb",
	"+++ b/lib/pool.rb",
	"@@ -1 +1 @@",
	"-sinks",
	"+floats",
	'diff --git "a/docs/caf\\303\\251.bin" "b/docs/caf\\303\\251.bin"',
	"old mode 100644",
	"new mode 100755",
	"",
].join("\n");

describe("a session nobody is behind, on a change whose author the person arranged with", () => {
	it("posts where the arrangement says post, its names read in any case", async () => {
		const at = made(MINUTE);
		await nodeHolding({ bidding: [], arrangement: [arranged({ at })] });
		const { reviews, posts } = over(4121);

		expect(await reviews()).not.toMatch(/^⊘/);
		expect(posts()).toBe(1);
		expect(wentOn()).toEqual([{ by: "arrangement", surface: "launcher", at }]);
	});

	it("says the post as a landing that names their arrangement", async () => {
		await nodeHolding({ bidding: [], arrangement: [arranged()] });
		const { reviews, stub } = over(4126);

		expect(await reviews()).not.toMatch(/^⊘/);
		expect(
			stub.emitted
				.filter((one) => one.event === "session:landed:v1")
				.map((one) => (isRecord(one.data) ? one.data.posted : undefined)),
		).toEqual([expect.objectContaining({ on: "arrangement", posts: 1 })]);
	});

	it("says an approval their arrangement lets go as a landing, since no line of theirs was typed for it", async () => {
		await nodeHolding({ bidding: [], arrangement: [arranged()] });
		const { reviews, stub } = over(4127);

		expect(await reviews("approve")).not.toMatch(/^⊘/);
		expect(
			stub.emitted
				.filter((one) => one.event === "session:landed:v1")
				.map((one) => one.data)
				.filter((one) => isRecord(one) && one.approval !== undefined),
		).toEqual([
			expect.objectContaining({
				what: "Approved Harbour/world#4127",
				approval: { change: link(4127), author: "morgan" },
			}),
		]);
	});

	it("goes by their arrangement where their bidding on the change says post of a draft never shown", async () => {
		await nodeHolding({
			bidding: [bid(4128, "post")],
			arrangement: [arranged({ mode: "show" })],
		});
		const { reviews, posts } = over(4128);

		expect(await reviews()).toMatch(ARRANGED_SHOWN);
		expect(posts()).toBe(0);
	});

	it("holds a review where the arrangement says each is shown first", async () => {
		await nodeHolding({
			bidding: [],
			arrangement: [arranged({ mode: "show" })],
		});
		const { reviews, posts } = over(4122);

		expect(await reviews()).toMatch(ARRANGED_SHOWN);
		expect(posts()).toBe(0);
	});

	it("holds it in a session they asked for the review in, whose line is no say to post", async () => {
		await nodeHolding({
			bidding: [],
			arrangement: [arranged({ mode: "show" })],
		});
		const { reviews, posts } = over(
			4130,
			windowHolding("look at morgan's pool work", `review ${link(4130)}`),
		);

		expect(await reviews()).toMatch(ARRANGED_SHOWN);
		expect(posts()).toBe(0);
	});

	it("is held by what they arranged since, once they spoke past their bidding on the change", async () => {
		await nodeHolding({
			bidding: [bid(4131, "decline", made(2 * MINUTE))],
			arrangement: [arranged({ mode: "show", at: made(-MINUTE) })],
		});
		const { reviews, posts } = over(
			4131,
			windowHolding(
				"look at morgan's pool work",
				`post your review of ${link(4131)}`,
			),
		);

		expect(await reviews()).toMatch(ARRANGED_SHOWN);
		expect(posts()).toBe(0);
	});

	it("posts where the change stays inside the paths it is narrowed to", async () => {
		await nodeHolding({
			bidding: [],
			arrangement: [arranged({ paths: ["lib"] })],
		});
		const { reviews, posts } = over(4123);

		expect(await reviews()).not.toMatch(/^⊘/);
		expect(posts()).toBe(1);
	});

	it("posts nothing by a narrowed one where a file of the change shows no path to judge it by", async () => {
		await nodeHolding({
			bidding: [],
			arrangement: [arranged({ paths: ["lib"] })],
		});
		const { reviews, posts } = over(4129, windowHolding(), {
			"diff 4129": { stdout: QUOTED },
		});

		expect(await reviews()).toMatch(REFUSED);
		expect(posts()).toBe(0);
	});

	it.each([
		["narrowed to paths the change strays from", { paths: ["docs"] }],
		["ended", { state: "ended" }],
		["with another author", { author: "robin" }],
		["for another repository", { repository: "harbour/sails" }],
		["on another host", { host: "quay.example" }],
	])("posts nothing where the arrangement is %s", async (_what, other) => {
		await nodeHolding({ bidding: [], arrangement: [arranged(other)] });
		const { reviews, posts } = over(4124);

		expect(await reviews()).toMatch(REFUSED);
		expect(posts()).toBe(0);
	});

	it("obeys their bidding on the change over their arrangement with its author", async () => {
		await nodeHolding({
			bidding: [bid(4125, "decline")],
			arrangement: [arranged()],
		});
		const { reviews, posts } = over(4125);

		expect(await reviews()).toMatch(DECLINED);
		expect(posts()).toBe(0);
	});
});
