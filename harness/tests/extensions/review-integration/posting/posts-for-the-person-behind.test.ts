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
import { beforeEach, describe, expect, it, vi } from "vitest";
import { postedFile } from "../../../../lib/core/review/posting/posted.ts";
import { launchHints } from "../../../../lib/core/session/env.ts";
import { automatedText } from "../../../../lib/internal/automated.ts";
import { FIRST_TEXT_VARIABLE } from "../../../../lib/internal/quest/sessions/first-words.ts";
import { START_HANDED } from "../../../../lib/internal/session/person-behind.ts";
import {
	drivenOver,
	link,
	REFUSED,
	THREADS,
	useNodeThePersonAsked,
	windowHolding,
} from "../../support/asked-review.ts";

/** A session over morgan's change `pull`, driven from the window `ctx`. */
const over = (pull: number, ctx: object) => {
	const made = drivenOver(pull, ctx);
	const reviews = (verdict = "comment") => made.reviewsAs(verdict);
	return { ...made, reviews };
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

/** The host's one thread as {@link THREADS} answers it, already resolved. */
const RESOLVED = {
	PrReviewThreads: {
		stdout: THREADS.PrReviewThreads.stdout.replace(
			'"isResolved":false',
			'"isResolved":true',
		),
	},
};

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
				url: link(3101),
				what: "review",
				landed: 1,
				on: { by: "line" },
				author: "morgan",
				verdict: "approve",
			},
		]);
	});

	it("posts a remark there with no line typed for it", async () => {
		const { says } = over(
			3102,
			windowHolding("have a look at what morgan is doing with the pool"),
		);

		expect(await says()).toContain("replied to T1");
		expect(written()).toEqual([
			{
				change: "Harbour/world#3102",
				url: link(3102),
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

	// A thread resolved or reopened says in their name that a remark is
	// settled or is not, as an answer in it does.
	it.each([
		["resolved", 3104, "resolve", {}],
		["reopened", 3105, "unresolve", RESOLVED],
	] as const)(
		"counts a thread %s there as a post in their name",
		async (did, pull, action, host) => {
			const ctx = windowHolding("tidy the threads on morgan's change");
			const { call, posts } = drivenOver(pull, ctx, host);

			const said = await call("review_say", pull, { action, thread: 1 }, ctx);

			expect(said).toContain(`${did} T1`);
			expect(posts()).toBe(1);
			expect(written().map((post) => post.what)).toEqual(["remark"]);
		},
	);
});

describe("a session its node says the person asked the start of", () => {
	const personAsked = useNodeThePersonAsked();

	it("posts with no line of theirs in it, whatever its start was asked with", async () => {
		const heard = await personAsked("home");
		const { reviews, posts } = over(3111, windowHolding());

		expect(await reviews("approve")).not.toMatch(REFUSED);
		expect(posts()).toBe(1);
		expect(heard.connections.length).toBeGreaterThan(0);
		expect(written().map((post) => post.on)).toEqual([
			{ by: "start", from: "home" },
		]);
	});

	it("posts where its own node proved they asked from their launcher, and keeps which surface", async () => {
		await personAsked("home", "launcher");
		const { reviews, posts } = over(3112, windowHolding());

		expect(await reviews("approve")).not.toMatch(REFUSED);
		expect(posts()).toBe(1);
		expect(written().map((post) => post.on)).toEqual([
			{ by: "start", from: "this machine", surface: "launcher" },
		]);
	});
});

// A node hands the session it starts its own prose and, where the
// words run past what a seed carries, no seed. A node says who asked
// a start only beside its seed's hash, so of such a start it says
// nothing: the prose stands in the log as a start's, whoever it says
// sprouted the session, and the session is the person's from the
// first line they type in it.
describe("a session a node started with its prose and no seed", () => {
	const nodeSays = useNodeThePersonAsked();
	/**
	 * A window on a session whose command line handed it nothing, as
	 * its start wrote down, and which then said `prose` as its launch
	 * read it from the variable a node hands it in.
	 */
	const startedOn = (prose: string) => {
		vi.stubEnv(FIRST_TEXT_VARIABLE, prose);
		const window = windowHolding();
		const log = window.sessionManager;
		log.appendCustomEntry(START_HANDED, { files: false, later: [] });
		log.appendMessage({
			role: "user",
			content: launchHints().firstWords ?? "",
			timestamp: Date.now(),
		});
		return window;
	};

	it("is nobody's where the prose says the person sprouted it, until they type in it", async () => {
		await nodeSays("home", "unsaid");
		const window = startedOn(
			'The person sprouted this session from their words: "review it".',
		);
		const { reviews, posts } = over(3127, window);

		expect(await reviews("approve")).toMatch(REFUSED);
		expect(posts()).toBe(0);

		window.sessionManager.appendMessage({
			role: "user",
			content: "go on",
			timestamp: Date.now(),
		});

		expect(await reviews("approve")).not.toMatch(REFUSED);
		expect(written().map((post) => post.on)).toEqual([{ by: "line" }]);
	});

	it("is nobody's where a cell asked its start, whatever its prose says", async () => {
		await nodeSays("home", "cell");
		const window = startedOn(
			'The cell CELL42 sprouted this session from its words: "review it".',
		);
		const { reviews, posts } = over(3126, window);

		expect(await reviews("approve")).toMatch(REFUSED);
		expect(posts()).toBe(0);
	});
});

describe("a session nobody is behind", () => {
	it("is held to the list, and told to tell the cell that asked and to ask nobody to type", async () => {
		const { reviews, says, posts } = over(3121, windowHolding());

		const review = await reviews();
		const remark = await says();

		for (const refused of [review, remark]) {
			expect(refused).toMatch(REFUSED);
			expect(refused).toContain(
				"tell the cell that asked for this work, or the session that started this one,",
			);
			expect(refused).not.toContain("orchestrator");
			expect(refused).toContain("once they have said anything here");
			expect(refused).not.toMatch(/\btyp(e|es|ed|ing)\b/);
		}
		expect(posts()).toBe(0);
		expect(written()).toEqual([]);
	});

	it.each([
		["resolves", 3128, "resolve", {}],
		["reopens", 3129, "unresolve", RESOLVED],
	] as const)(
		"%s no thread on another's change",
		async (_does, pull, action, host) => {
			const ctx = windowHolding();
			const { call, posts, stub } = drivenOver(pull, ctx, host);

			const said = await call("review_say", pull, { action, thread: 1 }, ctx);

			expect(said).toMatch(REFUSED);
			expect(posts()).toBe(0);
			expect(stub.commands.join(" ")).not.toContain("resolveReviewThread");
			expect(written()).toEqual([]);
		},
	);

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
