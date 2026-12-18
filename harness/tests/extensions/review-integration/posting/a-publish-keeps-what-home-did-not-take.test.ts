/**
 * A publish whose review the person's own machine did not take says
 * the review is kept, never that it posted, and the session's next
 * start asks for it again.
 *
 * `kept-for-home.test.ts` holds the keeper to what it does with each
 * ending. This holds the publish itself, through the tool a session
 * calls: what it answers, what is left in the draft, what is written
 * down as posted and when, over a road to that machine that answers
 * as each case says.
 */

import type { EventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, describe, expect, it, vi } from "vitest";
import { POSTED_ENTRY } from "../../../../extensions/review-integration/tools/posted-said.ts";
import { keptBook } from "../../../../lib/core/review/posting/home/kept.ts";
import {
	announceJobHost,
	type Job,
	type JobSpec,
	jobStopReason,
} from "../../../../lib/jobs/index.ts";
import { type FakeJob, fakeJobs } from "../../../support/fake-job.ts";
import { until } from "../../../support/until.ts";
import {
	activate,
	HEADLESS,
	toolNamed,
} from "../../support/review-extension.ts";

const PAGE = "https://github.com/harbour/wharf/pull/9";
const HEAD = "0123456789abcdef0123456789abcdef01234567";

/** How the node's program ends when the person's own machine posts. */
const POSTS = {
	code: 0,
	stdout: JSON.stringify({
		url: `${PAGE}#pullrequestreview-1`,
		author: "robin",
		on: { by: "list" },
		inBody: 0,
	}),
	stderr: "",
};

/** How it ends where that machine's node begins no post. */
const BEGINS_NONE = {
	code: 255,
	stdout: "",
	stderr: "mycelium: skiff feeds no run that a worker asks yet",
};

/** What the road to the person's own machine answers, an ask each. */
const road = vi.hoisted(() => ({
	answers: [] as { code: number; stdout: string; stderr: string }[],
	asked: 0,
}));

vi.mock("../../../../lib/internal/web/home.ts", async (original) => ({
	...(await original<typeof import("../../../../lib/internal/web/home.ts")>()),
	homeRoad: () => ({
		home: async () => "skiff",
		acts: async () => {
			road.asked += 1;
			const next = road.answers.shift();
			if (next === undefined) throw new Error("asked more than was answered");
			return next;
		},
	}),
}));

/** What `gh` says of any read of a change whose owner lists addresses. */
const REFUSED = {
	"harbour/wharf/pulls/9": {
		code: 1,
		stderr:
			"gh: Although you appear to have the correct authorization credentials, the `harbour` organization has an IP allow list enabled, and your IP address is not permitted to access this resource. (HTTP 403)",
	},
	"api user": { stdout: JSON.stringify({ login: "ada" }) },
};

const { fakeJob, disposers } = fakeJobs();

afterEach(() => {
	road.answers = [];
	road.asked = 0;
	for (const post of keptBook().held()) keptBook().drop(post.id);
});

/** The text a tool answered with. */
function said(answer: unknown): string {
	const { content } = answer as { content: { text?: string }[] };
	return content.map((part) => part.text ?? "").join("\n");
}

/**
 * A session with a job host, one remark and a verdict drafted on the
 * refused change, whose road answers `answers` in turn.
 */
async function drafted(answers: (typeof road)["answers"]) {
	road.answers = answers;
	const stub = activate(REFUSED);
	const specs: JobSpec[] = [];
	const jobs: FakeJob[] = [];
	disposers.push(
		announceJobHost(stub.pi.events as unknown as EventBus, {
			start(spec): Job {
				specs.push(spec);
				const made = fakeJob(`j${jobs.length + 1}`);
				jobs.push(made);
				return made.job;
			},
		}),
	);
	const draft = toolNamed(stub, "review_draft");
	const run = async (params: object) =>
		said(
			await draft.execute(
				"x",
				{ change: PAGE, ...params },
				undefined,
				undefined,
				HEADLESS,
			),
		);
	await run({
		action: "finding",
		path: "a.ts",
		line: 3,
		body: "This drops the lock.",
	});
	await run({ action: "verdict", verdict: "comment", body: "One thing." });
	const posted = () =>
		stub.entries.filter((entry) => entry.customType === POSTED_ENTRY);
	return { run, stub, specs, jobs, posted };
}

describe("a publish of a review the person's own machine did not take", () => {
	it("says the review is kept and not posted, and leaves none of it to publish again", async () => {
		const { run, jobs, posted } = await drafted([BEGINS_NONE]);

		const answer = await run({ action: "publish", head: HEAD });

		expect(answer).toContain("is kept, not yet posted");
		expect(answer).toContain("skiff feeds no run that a worker asks yet");
		expect(answer).toContain("Do not publish it again");
		expect(answer).not.toContain("landed");
		expect(posted()).toEqual([]);
		expect(jobs).toHaveLength(1);
		expect(
			keptBook()
				.held()
				.map((post) => post.draft),
		).toEqual([
			{
				head: HEAD,
				verdict: "comment",
				body: "One thing.",
				remarks: [
					{ path: "a.ts", line: 3, side: "new", body: "This drops the lock." },
				],
			},
		]);
		expect(await run({ action: "show" })).not.toContain("This drops the lock.");
	});

	it("says it posted, as before, where that machine takes it at once", async () => {
		const { run, jobs, posted } = await drafted([POSTS]);

		const answer = await run({ action: "publish", head: HEAD });

		expect(answer).toContain("1 operation landed");
		expect(answer).toContain(`${PAGE}#pullrequestreview-1`);
		expect(posted()).toHaveLength(1);
		expect(jobs).toHaveLength(0);
		expect(keptBook().held()).toEqual([]);
	});

	it("is asked for again as its session starts again, and said as posted once that machine takes it", async () => {
		const { run, stub, jobs, posted } = await drafted([BEGINS_NONE, POSTS]);
		await run({ action: "publish", head: HEAD });
		jobs[0]?.controller.abort(jobStopReason("session"));
		// pi writes to the log what the session asked it to.
		for (const { customType, data } of stub.entries) {
			HEADLESS.sessionManager.appendCustomEntry(customType, data);
		}

		await stub.lifecycle.get("session_start")?.(
			{ type: "session_start", reason: "startup" },
			HEADLESS,
		);
		await until("the review is asked for again", () => jobs.length === 2);
		await until("its job ends", () => (jobs[1]?.outcomes.length ?? 0) > 0);

		expect(jobs[1]?.outcomes[0]?.summary).toContain(
			"posted the review of harbour/wharf#9 that was kept",
		);
		expect(posted()).toHaveLength(1);
		expect(keptBook().held()).toEqual([]);
		expect(road.asked).toBe(2);
	});

	it("is asked for by no start of a session whose log does not say it kept it", async () => {
		const { run, stub, jobs } = await drafted([BEGINS_NONE]);
		await run({ action: "publish", head: HEAD });
		jobs[0]?.controller.abort(jobStopReason("session"));

		// Nothing the session asked pi to write is in its log: the file
		// in the book is then as one another laid under its name.
		await stub.lifecycle.get("session_start")?.(
			{ type: "session_start", reason: "startup" },
			HEADLESS,
		);

		expect(jobs).toHaveLength(1);
		expect(road.asked).toBe(1);
	});
});
