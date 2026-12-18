/**
 * A review written on a machine the change's host refuses is sent to
 * the person's own machine to post, rather than refused with the
 * host's "HTTP 403".
 *
 * On 17 December two reviews the person had asked for by hand were
 * written on such a machine, could not be posted from it, and came
 * home to be posted by another session's hand. The host answers such
 * a machine nothing of the change, so the plan is made here without
 * its diff and whether it is posted is judged at home; what a session
 * is told on the way says the machine, the cause and a way on.
 */

import { afterEach, describe, expect, it, vi } from "vitest";
import {
	boundHome,
	GOES_HOME,
} from "../../../../extensions/review-integration/tools/draft-at-home.ts";
import type { BoundTarget } from "../../../../lib/core/review/engine.ts";
import type { HomeDraft } from "../../../../lib/core/review/posting/home/wire.ts";
import {
	activate,
	HEADLESS,
	toolNamed,
} from "../../support/review-extension.ts";

const PAGE = "https://github.com/harbour/wharf/pull/9";
const HEAD = "0123456789abcdef0123456789abcdef01234567";

/** What `gh` says of any read of a change whose owner lists addresses. */
const REFUSED = {
	"harbour/wharf/pulls/9": {
		code: 1,
		stderr:
			"gh: Although you appear to have the correct authorization credentials, the `harbour` organization has an IP allow list enabled, and your IP address is not permitted to access this resource. (HTTP 403)",
	},
	"api user": { stdout: JSON.stringify({ login: "ada" }) },
};

afterEach(() => vi.unstubAllEnvs());

/** The text a tool answered with. */
function said(answer: unknown): string {
	const { content } = answer as { content: { text?: string }[] };
	return content.map((part) => part.text ?? "").join("\n");
}

/** A session with one remark and a verdict drafted on the refused change. */
async function drafted() {
	// No worker socket: a case that sends would otherwise ask this
	// machine's real node.
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", "");
	const stub = activate(REFUSED);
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
	return { run, stub };
}

describe("a review of a change whose host refuses this machine", () => {
	it("is planned without the change's diff, and says how it would be posted", async () => {
		const { run } = await drafted();

		const plan = await run({ action: "plan" });

		expect(plan).toContain("one review, comment, carrying 1 anchored remark");
		expect(plan).toContain(GOES_HOME);
	});

	it("is not sent with no commit named as the head it read", async () => {
		const { run } = await drafted();

		const answer = await run({ action: "publish" });

		expect(answer).toContain("refuses this machine by its address");
		expect(answer).toContain("Publish again with head set to that commit");
		expect(await run({ action: "show" })).toContain("This drops the lock.");
	});

	it("is not sent from a strict session, which is told whom to hand it to", async () => {
		const { run } = await drafted();
		vi.stubEnv("PI_SANDBOX", "strict");

		const answer = await run({ action: "publish", head: HEAD });

		expect(answer).toContain("this session is fenced strict");
		expect(answer).toContain("Hand the review to the session that asked");
		expect(await run({ action: "show" })).toContain("This drops the lock.");
	});

	it("says so on a machine no machine made, and keeps the draft", async () => {
		const { run } = await drafted();

		const answer = await run({ action: "publish", head: HEAD });

		expect(answer).toContain("no machine made this one");
		expect(await run({ action: "show" })).toContain("This drops the lock.");
	});

	it("says what the refusal means and the way on, on a read of the change", async () => {
		const stub = activate(REFUSED);

		const answer = said(
			await toolNamed(stub, "review_see").execute(
				"x",
				{ action: "change", change: PAGE },
				undefined,
				undefined,
				HEADLESS,
			),
		);

		expect(answer).toContain("the host refusing this machine by its address");
		expect(answer).toContain(
			"A review of the change is still posted from here",
		);
	});
});

describe("binding such a change to the person's own machine", () => {
	const conversation = {
		postReview: async () => {
			throw new Error("asked the host from here");
		},
	};
	const bound = {
		target: {
			kind: "change",
			change: {
				provider: "github",
				repo: { key: "github:harbour/wharf" },
				id: "9",
				label: "harbour/wharf#9",
			},
		},
		capabilities: { conversation: { fileLevelComments: "standalone" } },
		provider: { id: "github", conversation },
		conversation,
	} as unknown as BoundTarget;

	it("sends the review with the pull's page and the head it read, and keeps what came back", async () => {
		const sent: { page: string; draft: HomeDraft }[] = [];
		const home = boundHome(
			bound,
			HEAD,
			true,
			undefined,
			{},
			() => async (page, draft) => {
				sent.push({ page, draft });
				return {
					url: `${PAGE}#pullrequestreview-1`,
					author: "robin",
					on: { by: "list" },
					inBody: 0,
				};
			},
		);
		if ("refusal" in home) throw new Error(home.refusal);

		expect(home.posted()).toBeUndefined();
		const posted = await home.bound.provider.conversation?.postReview(
			{ provider: "github", repo: { key: "x" }, id: "9", label: "x" },
			{ verdict: "approve", body: "Fine.", comments: [] },
		);

		expect(posted).toEqual({ url: `${PAGE}#pullrequestreview-1` });
		expect(sent).toEqual([
			{
				page: PAGE,
				draft: { head: HEAD, verdict: "approve", body: "Fine.", remarks: [] },
			},
		]);
		expect(home.posted()?.author).toBe("robin");
	});

	it.each([
		["a branch's name", "main"],
		["a commit's short name", HEAD.slice(0, 12)],
	])(
		"refuses %s as the head, which that machine holds to a whole commit",
		(_what, head) => {
			expect(boundHome(bound, head, true, undefined, {})).toEqual({
				refusal: expect.stringContaining("all forty letters"),
			});
		},
	);

	it("refuses a change of a host whose page this road does not know", () => {
		const elsewhere = {
			...bound,
			target: {
				kind: "change",
				change: { provider: "plain-vcs", repo: { key: "x" }, id: "9" },
			},
		} as unknown as BoundTarget;

		expect(boundHome(elsewhere, HEAD, true, undefined, {})).toEqual({
			refusal: expect.stringContaining("mesh_send to: person"),
		});
	});
});
