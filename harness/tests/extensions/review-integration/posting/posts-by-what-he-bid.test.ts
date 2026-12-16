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

import {
	existsSync,
	mkdirSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { dirname } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { postedFile } from "../../../../lib/core/review/posting/posted.ts";
import { packageConfigPath } from "../../../../lib/internal/paths.ts";
import { isRecord } from "../../../../lib/internal/record.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../../lib/mesh/worker-socket.ts";
import { dir, node, useStandInNode } from "../../../support/worker-node.ts";
import {
	drivenOver,
	link,
	REFUSED,
	windowHolding,
} from "../../support/asked-review.ts";

/** The instant a say of his was made, `ago` milliseconds before now. */
const made = (ago: number) => new Date(Date.now() - ago).toISOString();

/** A minute, in milliseconds. */
const MINUTE = 60_000;

/** His bidding on morgan's change `pull`, as a node lists it. */
const bid = (pull: number, mode: string, at = made(MINUTE)) => ({
	key: `bidding:["${link(pull)}","person"]`,
	kind: "bidding",
	change: link(pull),
	person: "person",
	mode,
	by: "press",
	surface: "launcher",
	at,
});

/** His arrangement with morgan for the repository, as a node lists it. */
const arranged = (over: object = {}) => ({
	kind: "arrangement",
	person: "person",
	host: "github.com",
	author: "Morgan",
	repository: "harbour/world",
	paths: [],
	mode: "post",
	state: "stands",
	by: "press",
	surface: "launcher",
	at: made(MINUTE),
	...over,
});

/** What a node says of the session's start, `asked` laid beside its hold. */
const started = (asked: object = {}) =>
	JSON.stringify({
		Ok: {
			StartedOwn: {
				held: "hold-9",
				by: "unknown",
				at: Date.now() - MINUTE,
				...asked,
			},
		},
	});

/** What a node says of a start nobody it can name asked. */
const NOBODYS_START = started();

/** What a node says of a start the person asked at their desk, `ago` before now. */
const personsStart = (ago: number) =>
	started({
		asked: {
			by: "person",
			at: Date.now() - ago,
			words: "c".repeat(64),
			from: "kestrel",
		},
	});

/** What a node says of a start a cell asked, saying the person was behind it. */
const cellsStart = (ago: number) =>
	started({
		asked_of: {
			address: "CELL42",
			at: Date.now() - ago,
			words: "c".repeat(64),
			joined: 0,
		},
	});

/**
 * Stand a node in for the session's own, which lists `held` by kind
 * over the daemon interface, knows no kind it holds none of, and says
 * `start` of the session's start: that nobody asked it, where a case
 * says no other.
 */
const nodeHolding = async (
	held: Record<string, object[]>,
	start = NOBODYS_START,
) => {
	const heard = await node((asked) => {
		if (!isRecord(asked) || asked.ask === undefined) return [start];
		if (asked.ask === "hello") return ['{"id":1,"domain":"node"}'];
		const records = held[String(asked.kind)];
		return records === undefined
			? ['{"id":2,"error":{"code":"unknown-kind","message":"none such"}}']
			: [JSON.stringify({ id: 2, records })];
	});
	vi.stubEnv(WORKER_SOCKET_VARIABLE, `${dir}/worker.sock`);
	return heard;
};

/** A session over morgan's change `pull`, driven from the window `ctx`. */
const over = (pull: number, ctx: object = windowHolding()) => {
	const session = drivenOver(pull, ctx);
	return {
		...session,
		reviews: (verdict = "comment") => session.reviewsAs(verdict),
	};
};

/** What each post the record holds went on. */
const wentOn = () =>
	existsSync(postedFile())
		? readFileSync(postedFile(), "utf8")
				.trimEnd()
				.split("\n")
				.map((line) => JSON.parse(line).on)
		: [];

/** Keep `authors` as the person's list in the package config. */
const listing = (authors: unknown) => {
	mkdirSync(dirname(packageConfigPath()), { recursive: true });
	writeFileSync(
		packageConfigPath(),
		JSON.stringify({ sections: { review: { posting: { authors } } } }),
	);
};

const SHOWN_FIRST =
	/^⊘ The person bid at their launcher on \S+ that a review of this change is shown to them before it is posted/;
const DECLINED =
	/^⊘ The person declined a post in their name on this change at their launcher on /;

useStandInNode();
beforeEach(() => rmSync(postedFile(), { force: true }));
afterEach(() => rmSync(packageConfigPath(), { force: true }));

describe("a session nobody is behind, on a change the person bid on", () => {
	it("posts no review where they bid a post, which lets nothing go until a draft is shown to them", async () => {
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

	it("posts nothing on a change they bid nothing on, though they bid on another", async () => {
		await nodeHolding({ bidding: [bid(4199, "post")] });
		const { reviews, posts } = over(4103);

		expect(await reviews()).toMatch(REFUSED);
		expect(posts()).toBe(0);
	});

	it("posts nothing where the node knows no such kind, as one built before it", async () => {
		await nodeHolding({});
		const { reviews, posts } = over(4104);

		expect(await reviews()).toMatch(REFUSED);
		expect(posts()).toBe(0);
	});

	it("posts nothing in the strict sandbox, whatever they bid", async () => {
		const heard = await nodeHolding({ bidding: [bid(4105, "post")] });
		vi.stubEnv("PI_SANDBOX", "strict");
		const { reviews, posts } = over(4105);

		expect(await reviews()).toMatch(REFUSED);
		expect(posts()).toBe(0);
		expect(
			heard.connections.flatMap((on) => on.said).filter(isRecord),
			"the node is asked for no bidding",
		).not.toContainEqual(expect.objectContaining({ ask: "list" }));
	});
});

describe("a bidding that holds a post back", () => {
	it("holds a review they bid to be shown first, after their last line to the session", async () => {
		await nodeHolding({ bidding: [bid(4111, "show", made(-MINUTE))] });
		const { reviews, posts } = over(
			4111,
			windowHolding("look at morgan's pool work", `review ${link(4111)}`),
		);

		expect(await reviews()).toMatch(SHOWN_FIRST);
		expect(posts()).toBe(0);
	});

	it("says so where the change is first read, so the review is finished and shown", async () => {
		await nodeHolding({ bidding: [bid(4112, "show", made(-MINUTE))] });
		const { call } = over(4112, windowHolding(`review ${link(4112)}`));

		expect(await call("review_see", 4112, { action: "change" })).toMatch(
			/shown to them before it is posted.*Finish the review whole and show it to them/s,
		);
	});

	it("holds a review on a change they declined, though its author is on their list", async () => {
		listing([{ author: "morgan" }]);
		await nodeHolding({ bidding: [bid(4113, "decline")] });
		const { reviews, posts } = over(4113);

		expect(await reviews()).toMatch(DECLINED);
		expect(posts()).toBe(0);
	});

	it("gives way to a line they typed to the session after it", async () => {
		await nodeHolding({ bidding: [bid(4114, "decline", made(MINUTE))] });
		// Where a node can be asked of the start, a log's first line may be
		// the start's own words, so the line that counts is a later one.
		const { reviews, posts } = over(
			4114,
			windowHolding("look at morgan's pool work", `review ${link(4114)}`),
		);

		expect(await reviews()).not.toMatch(/^⊘/);
		expect(posts()).toBe(1);
		expect(wentOn()).toEqual([{ by: "line" }]);
	});

	it("gives way to their own ask of the session's start after it", async () => {
		await nodeHolding(
			{ bidding: [bid(4116, "decline", made(2 * MINUTE))] },
			personsStart(MINUTE),
		);
		const { reviews, posts } = over(4116);

		expect(await reviews()).not.toMatch(/^⊘/);
		expect(posts()).toBe(1);
		expect(wentOn()).toEqual([{ by: "start", from: "kestrel" }]);
	});

	it("holds through a start they asked before it", async () => {
		await nodeHolding(
			{ bidding: [bid(4117, "decline", made(MINUTE))] },
			personsStart(2 * MINUTE),
		);
		const { reviews, posts } = over(4117);

		expect(await reviews()).toMatch(DECLINED);
		expect(posts()).toBe(0);
	});

	it("holds through a later start a cell asked, whose word that they are behind it is the cell's", async () => {
		await nodeHolding(
			{ bidding: [bid(4118, "decline", made(2 * MINUTE))] },
			cellsStart(MINUTE),
		);
		const { reviews, posts } = over(4118);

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
		await nodeHolding({ arrangement: [arranged()] });
		const { reviews, stub } = over(4126);

		expect(await reviews()).not.toMatch(/^⊘/);
		expect(
			stub.emitted
				.filter((one) => one.event === "session:landed:v1")
				.map((one) => (isRecord(one.data) ? one.data.posted : undefined)),
		).toEqual([expect.objectContaining({ on: "arrangement", posts: 1 })]);
	});

	it("says an approval their arrangement lets go as a landing, since no line of theirs was typed for it", async () => {
		await nodeHolding({ arrangement: [arranged()] });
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

	it("goes by their arrangement where their bidding on the change says post, which lets nothing go by itself", async () => {
		await nodeHolding({
			bidding: [bid(4128, "post")],
			arrangement: [arranged({ mode: "show" })],
		});
		const { reviews, posts } = over(4128);

		expect(await reviews()).toMatch(/^⊘ What the person arranged /);
		expect(posts()).toBe(0);
	});

	it("holds a review where the arrangement says each is shown first", async () => {
		await nodeHolding({ arrangement: [arranged({ mode: "show" })] });
		const { reviews, posts } = over(4122);

		expect(await reviews()).toMatch(
			/^⊘ What the person arranged at their launcher on \S+ for Morgan's requests in harbour\/world is that each review is shown to them before it is posted/,
		);
		expect(posts()).toBe(0);
	});

	it("posts where the change stays inside the paths it is narrowed to", async () => {
		await nodeHolding({ arrangement: [arranged({ paths: ["lib"] })] });
		const { reviews, posts } = over(4123);

		expect(await reviews()).not.toMatch(/^⊘/);
		expect(posts()).toBe(1);
	});

	it.each([
		["narrowed to paths the change strays from", { paths: ["docs"] }],
		["ended", { state: "ended" }],
		["with another author", { author: "robin" }],
		["for another repository", { repository: "harbour/sails" }],
		["on another host", { host: "quay.example" }],
	])("posts nothing where the arrangement is %s", async (_what, other) => {
		await nodeHolding({ arrangement: [arranged(other)] });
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
