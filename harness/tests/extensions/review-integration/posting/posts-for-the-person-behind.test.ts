/**
 * A session with the person behind it posts in their name, and none
 * is asked to have them type.
 *
 * Joel, 14 December: he asked at his own machine for a session to
 * "keep on approving" a colleague's change each time a push left it
 * unmergeable. The session's node said he had asked its start, and
 * the review was still held: his words asked for no review as the
 * gate read them. He then typed a line in its window, and it was held
 * again for another. Whether he asked is the session's to read, as it
 * reads everything else he says; the gate asks only whether he is
 * behind the session at all.
 */

import { existsSync, readFileSync, rmSync } from "node:fs";
import { SessionManager } from "@earendil-works/pi-coding-agent";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { postedFile } from "../../../../lib/core/review/posting/posted.ts";
import { automatedText } from "../../../../lib/internal/automated.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../../lib/mesh/worker-socket.ts";
import { dir, node, useStandInNode } from "../../../support/worker-node.ts";
import { link, REFUSED, session, WINDOW } from "../../support/asked-review.ts";

/** A window on a session of its own, whose log holds `lines` as said to it. */
const windowHolding = (...lines: string[]) => {
	const sessionManager = SessionManager.inMemory(process.cwd());
	for (const text of lines) {
		sessionManager.appendMessage({
			role: "user",
			content: text,
			timestamp: Date.now(),
		});
	}
	return { ...WINDOW, sessionManager };
};

/** A session over morgan's change `pull`, driven from the window `ctx`. */
const over = (pull: number, ctx: object) => {
	const made = session([pull]);
	/** Read the change, draft a review of it and publish that. */
	const reviews = async (verdict = "comment") => {
		await made.call("review_see", pull, { action: "diff" }, ctx);
		await made.call(
			"review_draft",
			pull,
			{ action: "verdict", verdict, body: "Looks fine in the shallow end." },
			ctx,
		);
		return made.call("review_draft", pull, { action: "publish" }, ctx);
	};
	const says = () =>
		made.call(
			"review_say",
			pull,
			{ action: "comment", body: "Rebased onto main." },
			ctx,
		);
	return { ...made, reviews, says };
};

/** What the record of posts holds, a line a post, less when and who. */
const written = () =>
	existsSync(postedFile())
		? readFileSync(postedFile(), "utf8")
				.trimEnd()
				.split("\n")
				.map((line) => {
					const { at, session, address, ...post } = JSON.parse(line);
					expect(Date.parse(at)).toBeGreaterThan(0);
					expect(typeof session).toBe("string");
					expect(address).toMatch(/^[A-Z0-9]{6,8}$/);
					return post;
				})
		: [];

beforeEach(() => rmSync(postedFile(), { force: true }));

describe("a session whose log holds a line of the person's", () => {
	it("posts a review whatever that line says", async () => {
		const { reviews, posts } = over(
			3101,
			windowHolding(
				`we need to keep on approving ${link(3101)} every time a push makes it unmergeable`,
			),
		);

		expect(await reviews("approve")).not.toMatch(REFUSED);
		expect(posts()).toBe(1);
		expect(written()).toEqual([
			{
				change: "Harbour/world#3101",
				what: "review",
				landed: 1,
				on: { by: "line" },
				author: "morgan",
				verdict: "approve",
			},
		]);
	});

	it("posts a remark there with no line typed for it", async () => {
		const { says, posts } = over(
			3102,
			windowHolding("have a look at what morgan is doing with the pool"),
		);

		expect(await says()).not.toMatch(REFUSED);
		expect(posts()).toBe(1);
		expect(written()).toEqual([
			{
				change: "Harbour/world#3102",
				what: "remark",
				landed: 1,
				on: { by: "line" },
				author: "morgan",
			},
		]);
	});

	it("posts again after a later line of theirs about other work", async () => {
		const { reviews, posts } = over(
			3103,
			windowHolding(
				`review ${link(3103)}`,
				"and then see why the build is slow",
			),
		);

		expect(await reviews()).not.toMatch(REFUSED);
		expect(await reviews()).not.toMatch(REFUSED);
		expect(posts()).toBe(2);
	});
});

describe("a session its node says the person asked the start of", () => {
	useStandInNode();

	/** The node's word of a start the person asked at `from`. */
	const askedAt = (from: string) =>
		JSON.stringify({
			Ok: {
				StartedOwn: {
					held: "hold-9",
					by: "unknown",
					at: Date.now() - 60_000,
					asked: {
						by: "person",
						at: Date.now() - 60_040,
						words: "c".repeat(64),
						from,
					},
				},
			},
		});

	it("posts with no line of theirs in it, whatever its start was asked with", async () => {
		const heard = await node(() => [askedAt("home")]);
		vi.stubEnv(WORKER_SOCKET_VARIABLE, `${dir}/worker.sock`);
		const { reviews, posts } = over(3111, windowHolding());

		expect(await reviews("approve")).not.toMatch(REFUSED);
		expect(posts()).toBe(1);
		expect(heard.connections.length).toBeGreaterThan(0);
		expect(written().map((post) => post.on)).toEqual([
			{ by: "start", from: "home" },
		]);
	});
});

describe("a session nobody is behind", () => {
	it("is held to the list, and told to tell its orchestrator and to ask nobody to type", async () => {
		const { reviews, says, posts } = over(3121, windowHolding());

		const review = await reviews();
		const remark = await says();

		for (const refused of [review, remark]) {
			expect(refused).toMatch(REFUSED);
			expect(refused).toContain("orchestrator");
			expect(refused).toContain("once they have said anything here");
			expect(refused).not.toMatch(/\btyp(e|es|ed|ing)\b/);
		}
		expect(posts()).toBe(0);
		expect(written()).toEqual([]);
	});

	it("takes what pi's command line handed it as no line of the person's", async () => {
		const words = `review ${link(3122)}`;
		const argv = process.argv;
		process.argv = [...argv.slice(0, 2), words];
		try {
			const { reviews, posts } = over(3122, windowHolding(words));

			expect(await reviews()).toMatch(REFUSED);
			expect(posts()).toBe(0);
		} finally {
			process.argv = argv;
		}
	});

	// A room that lays a harness starts its seat again as `pi --session`,
	// with the words that began it standing in its log as a user's.
	it("takes those words as no line of theirs once pi is started again without them", async () => {
		const words = `review ${link(3125)}`;
		const ctx = windowHolding(words);
		const { stub, reviews, posts } = over(3125, ctx);
		const argv = process.argv;
		process.argv = [...argv.slice(0, 2), words];
		try {
			await stub.lifecycle.get("session_start")?.(
				{ type: "session_start", reason: "startup" },
				ctx,
			);
		} finally {
			process.argv = argv;
		}
		// pi writes to the log what the session asked it to.
		for (const { customType, data } of stub.entries) {
			ctx.sessionManager.appendCustomEntry(customType, data);
		}

		expect(await reviews()).toMatch(REFUSED);
		expect(posts()).toBe(0);
	});

	it("takes a turn the harness began as no line of the person's", async () => {
		const { reviews, posts } = over(
			3123,
			windowHolding(
				automatedText("background work is reporting", "A council ended."),
			),
		);

		expect(await reviews()).toMatch(REFUSED);
		expect(posts()).toBe(0);
	});

	it("is a subagent's, whatever line its log holds", async () => {
		vi.stubEnv("SUBAGENT_RUN_ID", "run-1");
		const { reviews, posts } = over(
			3124,
			windowHolding(`review ${link(3124)}`),
		);

		expect(await reviews()).toMatch(REFUSED);
		expect(posts()).toBe(0);
	});
});
