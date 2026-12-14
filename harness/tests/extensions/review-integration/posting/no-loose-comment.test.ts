/**
 * No top-level comment goes on a change the person did not write.
 *
 * Joel, 14 December, of a session that had posted its findings on a
 * colleague's two changes as comments under them, in his name: "we
 * never post loose comments". What a session of his says of
 * another's change goes as a review: its remarks on their lines, its
 * other words as the review's summary. An answer in a thread that is
 * already there is no review, and stays; so does a comment on his own
 * change.
 */

import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { packageConfigPath } from "../../../../lib/internal/paths.ts";
import {
	drivenOver,
	link,
	THREADS,
	windowHolding,
} from "../../support/asked-review.ts";

/** Keep `posting` as the person's posting settings in the package config. */
const keeping = (posting: object) => {
	mkdirSync(dirname(packageConfigPath()), { recursive: true });
	writeFileSync(
		packageConfigPath(),
		JSON.stringify({ sections: { review: { posting } } }),
	);
};

/** A window whose session the person asked to look at `pull`. */
const asked = (pull: number) => windowHolding(`review ${link(pull)}`);

/** A top-level comment, as `review_say` takes one. */
const COMMENT = { action: "comment", body: "Two things I would change." };

afterEach(() => rmSync(packageConfigPath(), { force: true }));

describe("a top-level comment on a change the person did not write", () => {
	it("is refused in a session they are behind, with the review named as the way", async () => {
		const ctx = asked(3401);
		const { call, posts } = drivenOver(3401, ctx);

		const said = await call("review_say", 3401, COMMENT, ctx);

		expect(said).toMatch(/^⊘ No top-level comment/);
		expect(said).toContain("review_draft");
		expect(posts()).toBe(0);
	});

	it("is refused where its author is on their list, with no line of theirs", async () => {
		keeping({ authors: [{ author: "morgan" }] });
		const ctx = windowHolding();
		const { call, posts } = drivenOver(3402, ctx);

		const said = await call("review_say", 3402, COMMENT, ctx);

		expect(said).toMatch(/^⊘ No top-level comment/);
		expect(posts()).toBe(0);
	});

	it("takes the whole call with it, so a reply batched beside it is not sent alone", async () => {
		const ctx = asked(3403);
		const { call, posts } = drivenOver(3403, ctx, THREADS);

		const said = await call(
			"review_say",
			3403,
			{
				items: [{ action: "reply", thread: 1, body: "It does." }, COMMENT],
			},
			ctx,
		);

		expect(said).toMatch(/^⊘ No top-level comment/);
		expect(posts()).toBe(0);
		expect(said).not.toContain("replied to T1");
	});

	it("is refused where the change can't be told from their own, which the refusal says", async () => {
		const ctx = asked(3404);
		const { call, posts } = drivenOver(3404, ctx, {
			"api user": { code: 1, stderr: "gh: Bad credentials (HTTP 401)" },
		});

		const said = await call("review_say", 3404, COMMENT, ctx);

		expect(said).toMatch(/^⊘ This change's host didn't say who is signed in/);
		expect(said).toContain("only on a change known to be theirs");
		expect(said).not.toContain("did not write");
		expect(posts()).toBe(0);
	});
});

describe("what still goes on a change the person did not write", () => {
	it("is an answer in a thread already there", async () => {
		const ctx = asked(3411);
		const { call } = drivenOver(3411, ctx, THREADS);

		const said = await call(
			"review_say",
			3411,
			{ action: "reply", thread: 1, body: "It does." },
			ctx,
		);

		expect(said).not.toMatch(/^⊘/);
		expect(said).toContain("replied to T1");
	});

	it("is the same words as a review's summary", async () => {
		const ctx = asked(3412);
		const { call, posts } = drivenOver(3412, ctx);

		await call(
			"review_draft",
			3412,
			{ action: "verdict", verdict: "comment", body: COMMENT.body },
			ctx,
		);
		const said = await call("review_draft", 3412, { action: "publish" }, ctx);

		expect(said).not.toMatch(/^⊘/);
		expect(posts()).toBe(1);
	});
});

describe("the command that queues a merge of a change the person did not write", () => {
	it("is no loose comment, and goes on the line they typed for the merge", async () => {
		const line = `merge ${link(3431)}`;
		const ctx = windowHolding(line);
		const { hears, call, posts } = drivenOver(3431, ctx);
		hears(line, "interactive", ctx);

		const said = await call(
			"review_say",
			3431,
			{ action: "comment", body: "/merge" },
			ctx,
		);

		expect(said).not.toMatch(/^⊘/);
		expect(posts()).toBe(1);
	});
});

describe("a top-level comment on the person's own change", () => {
	it("is posted, as an account they call their own wrote it", async () => {
		keeping({ own: ["morgan"] });
		const ctx = asked(3421);
		const { call, posts } = drivenOver(3421, ctx);

		const said = await call("review_say", 3421, COMMENT, ctx);

		expect(said).not.toMatch(/^⊘/);
		expect(posts()).toBe(1);
	});
});
