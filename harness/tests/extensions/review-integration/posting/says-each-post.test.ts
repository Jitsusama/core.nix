/**
 * Every post a session makes in the person's name is said as a
 * landing, so they are shown it where they read what their sessions
 * landed.
 *
 * A session the person is behind posts with no word typed for it, and
 * what it posted was written only to the machine's own record, which
 * nothing shows them. So each post is said: one landing a change a
 * session, named by the change with «posts» after it, said again at
 * each post with how many it stands for, and kept in the session's
 * log so a later post counts on. It bears no `person` line and no
 * `url`, so nothing reads it as a merge or as something to try. An
 * approval past the list keeps its own landing beside it.
 */

import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { postedFile } from "../../../../lib/core/review/posting/posted.ts";
import { packageConfigPath } from "../../../../lib/internal/paths.ts";
import { isRecord } from "../../../../lib/internal/record.ts";
import { SESSION_LANDED } from "../../../../lib/internal/session/landings.ts";
import {
	drivenOver,
	link,
	REFUSED,
	useNodeThePersonAsked,
	windowHolding,
} from "../../support/asked-review.ts";

/**
 * A session over morgan's change `pull` in the window `ctx`, with what
 * it said of its posts and wrote of them for its own log.
 */
const over = (
	pull: number,
	ctx: ReturnType<typeof windowHolding>,
	more: object = {},
) => {
	const made = drivenOver(pull, ctx, more);
	/** Each post the session said on pi's bus, oldest first. */
	const said = () =>
		made.stub.emitted
			.filter((one) => one.event === SESSION_LANDED)
			.map((one) => one.data)
			.filter((one) => isRecord(one) && one.posted !== undefined);
	/** What the session wrote of its posts for its own log, oldest first. */
	const kept = () =>
		made.stub.entries.filter((one) => one.customType === "review-posted");
	// pi writes what an extension appends into the session's log; the
	// stand-in keeps it apart, so it is carried over as pi would write it.
	let carried = 0;
	const logs = () => {
		for (const one of kept().slice(carried)) {
			ctx.sessionManager.appendCustomEntry(one.customType, one.data);
		}
		carried = kept().length;
	};
	return { ...made, said, kept, logs };
};

/** Keep `posting` as the person's posting settings in the package config. */
const keeping = (posting: object) => {
	mkdirSync(dirname(packageConfigPath()), { recursive: true });
	writeFileSync(
		packageConfigPath(),
		JSON.stringify({ sections: { review: { posting } } }),
	);
};

/** Keep `authors` as the person's list in the package config. */
const listing = (authors: unknown) => keeping({ authors });

/** What the machine's record says the newest post went on. */
const recordedOn = () =>
	JSON.parse(
		readFileSync(postedFile(), "utf8").trimEnd().split("\n").at(-1) ?? "{}",
	).on;

afterEach(() => rmSync(packageConfigPath(), { force: true }));

/** The landing the posts on `pull` are said as, its `posted` as given. */
const postsOn = (
	pull: number,
	what: string,
	posted: Record<string, unknown>,
) => ({
	at: expect.any(String),
	ref: `Harbour/world#${pull} posts`,
	what: `${what} Harbour/world#${pull}`,
	posted: { change: link(pull), author: "morgan", ...posted },
});

describe("a post a session makes in the person's name", () => {
	const personAsked = useNodeThePersonAsked();

	it("is said as a landing that names the change, and kept in its log", async () => {
		const { reviewsAs, said, kept } = over(
			3301,
			windowHolding(`review ${link(3301)}`),
		);

		expect(await reviewsAs("comment")).not.toMatch(REFUSED);

		expect(said()).toEqual([
			postsOn(3301, "Reviewed", {
				kind: "review",
				verdict: "comment",
				on: "line",
				posts: 1,
			}),
		]);
		expect(kept()).toEqual([{ customType: "review-posted", data: said()[0] }]);
	});

	it("is said again under the one name at each post, counting on", async () => {
		const ctx = windowHolding(`review ${link(3302)}`);
		const { reviewsAs, says, said, logs } = over(3302, ctx);

		await reviewsAs("request-changes");
		logs();
		await says();

		expect(said()).toEqual([
			postsOn(3302, "Asked for changes on", {
				kind: "review",
				verdict: "request-changes",
				on: "line",
				posts: 1,
			}),
			postsOn(3302, "Remarked on", { kind: "remark", on: "line", posts: 2 }),
		]);
	});

	it("says what let it go: their ask of the start", async () => {
		await personAsked("home");
		const { reviewsAs, said } = over(3303, windowHolding());

		await reviewsAs("comment");

		expect(said()).toEqual([
			postsOn(3303, "Reviewed", {
				kind: "review",
				verdict: "comment",
				on: "start",
				posts: 1,
			}),
		]);
	});

	it("says what let it go: their list of authors", async () => {
		listing([{ author: "morgan" }]);
		const { says, said } = over(3304, windowHolding());

		await says();

		expect(said()).toEqual([
			postsOn(3304, "Remarked on", { kind: "remark", on: "list", posts: 1 }),
		]);
	});

	it("says what let it go: the change being their own, as the record does", async () => {
		keeping({ own: ["morgan"] });
		const { says, said } = over(3309, windowHolding());

		await says();

		expect(said()).toEqual([
			postsOn(3309, "Remarked on", { kind: "remark", on: "own", posts: 1 }),
		]);
		expect(recordedOn()).toEqual({ by: "own" });
	});

	it("says a remark, and no verdict, where the review's host refused the review and took a remark sent beside it", async () => {
		const ctx = windowHolding(`review ${link(3310)}`);
		const { call, reviewsAs, said } = over(3310, ctx, {
			"--method POST repos/Harbour/world/pulls/3310/reviews": {
				code: 1,
				stderr: "HTTP 502: Bad Gateway",
			},
		});
		await call("review_see", 3310, { action: "diff" }, ctx);
		await call(
			"review_draft",
			3310,
			{
				action: "finding",
				path: "lib/pool.rb",
				body: "The whole file floats.",
			},
			ctx,
		);

		await reviewsAs("approve");

		expect(said()).toEqual([
			postsOn(3310, "Remarked on", { kind: "remark", on: "line", posts: 1 }),
		]);
	});

	it("says a comment that only queues a merge of their own change as theirs", async () => {
		keeping({ own: ["morgan"] });
		const ctx = windowHolding();
		const { call, said } = over(3311, ctx);

		await call("review_say", 3311, { action: "comment", body: "/merge" }, ctx);

		expect(said()).toEqual([
			postsOn(3311, "Remarked on", { kind: "remark", on: "own", posts: 1 }),
		]);
	});

	it("says an approval past the list beside the approval's own landing", async () => {
		const { reviewsAs, said, stub } = over(
			3305,
			windowHolding(`approve ${link(3305)}`),
		);

		await reviewsAs("approve");

		expect(said()).toEqual([
			postsOn(3305, "Approved", {
				kind: "review",
				verdict: "approve",
				on: "line",
				posts: 1,
			}),
		]);
		expect(
			stub.emitted
				.filter((one) => one.event === SESSION_LANDED)
				.map((one) => (isRecord(one.data) ? Object.keys(one.data) : [])),
			"the approval keeps a landing of its own",
		).toContainEqual(expect.arrayContaining(["approval"]));
	});

	it("bears no line for the person and no link a merge would", async () => {
		const { reviewsAs, said } = over(
			3306,
			windowHolding(`review ${link(3306)}`),
		);

		await reviewsAs("comment");

		const [post] = said();
		expect(Object.keys(isRecord(post) ? post : {}).sort()).toEqual([
			"at",
			"posted",
			"ref",
			"what",
		]);
	});

	it("says none where its host refused the post", async () => {
		const { reviewsAs, said, kept } = over(
			3307,
			windowHolding(`review ${link(3307)}`),
			{
				"--method POST repos/Harbour/world/pulls/3307/reviews": {
					code: 1,
					stderr: "HTTP 502: Bad Gateway",
				},
			},
		);

		await reviewsAs("comment");

		expect(said()).toEqual([]);
		expect(kept()).toEqual([]);
	});
});
