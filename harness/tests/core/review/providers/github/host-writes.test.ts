/**
 * How the GitHub provider's writes go to the host: each through the
 * exec its machine gives for the repository written to, a thread's
 * reply by REST, a thread resolved by the plain mutation, and the acts
 * only a mutation does refused where the machine says its host program
 * refuses mutations.
 */

import { describe, expect, it } from "vitest";
import type { Exec } from "../../../../../lib/core/exec/index.ts";
import {
	type ChangeRef,
	createGitHubProvider,
	type HostWrites,
	type RepoLocator,
	type Thread,
} from "../../../../../lib/core/review/index.ts";
import {
	fakeExec,
	type Invocation,
	type Reply,
} from "../../../../support/fake-exec.ts";

const repo: RepoLocator = { key: "github:Harbour/world" };
const ref: ChangeRef = {
	provider: "github",
	repo,
	id: "123",
	label: "Harbour/world#123",
};

const thread: Thread = {
	id: "PRRT_kwDO",
	resolved: false,
	comments: [{ id: "rc:555", author: { id: "someone" }, body: "why?" }],
};

const pull = JSON.stringify({
	number: 123,
	node_id: "PR_kw123",
	title: "Do the thing",
	state: "open",
	draft: false,
	base: { ref: "main" },
	head: { ref: "topic", sha: "abc123" },
});

/**
 * A provider whose reads go by one fake and whose writes go by the
 * exec its machine gives for a repository, each recorded apart.
 */
function provider(replies: Reply[], refusesMutations = false) {
	const reads = fakeExec(replies);
	const writes = fakeExec(replies);
	const askedFor: RepoLocator[] = [];
	const machine: HostWrites = {
		execFor: async (written): Promise<Exec> => {
			askedFor.push(written);
			return writes.exec;
		},
		refusesMutations: async () => refusesMutations,
	};
	return {
		gh: createGitHubProvider({ exec: reads.exec, writes: machine }),
		read: reads.calls,
		written: writes.calls,
		askedFor,
	};
}

const said = (calls: Invocation[]) => calls.map((call) => call.args.join(" "));

/** Whether a call asks the host to change something. */
const isWrite = (call: Invocation) =>
	/(?:--method|-X) (?:POST|PATCH|PUT|DELETE)\b|query=(?:#[^\n]*\n|\s)*mutation\b/.test(
		call.args.join(" "),
	);

describe("replying in a thread", () => {
	it("posts the reply by REST, under the comment the thread opens with", async () => {
		const { gh, written, read } = provider([
			{
				when: ["pulls/123/comments/555/replies"],
				stdout: '{"id":556,"html_url":"u"}',
			},
		]);

		const posted = await gh.conversation?.reply(ref, thread, "because");

		expect(posted).toEqual({ id: "556", url: "u" });
		expect(written).toHaveLength(1);
		expect(said(written)[0]).toContain(
			"--method POST repos/Harbour/world/pulls/123/comments/555/replies --input",
		);
		expect(JSON.parse(written[0]?.input ?? "{}")).toEqual({ body: "because" });
		expect(said([...read, ...written]).join(" ")).not.toContain("graphql");
	});

	it("refuses a thread whose opening comment REST can't name", async () => {
		const { gh, written } = provider([]);

		await expect(
			gh.conversation?.reply(
				ref,
				{ ...thread, comments: [{ ...at0(thread), id: "PRRC_kwDO" }] },
				"because",
			),
		).rejects.toThrow(
			/^Thread PRRT_kwDO\w* of Harbour\/world#123 opens with a comment GitHub gave no number, .* so no reply was posted\. Say it as a comment on the change instead, naming the thread: `review_say` with `comment`\.$/,
		);
		expect(written).toEqual([]);
	});
});

/** A thread's opening comment. */
function at0(of: Thread) {
	const [first] = of.comments;
	if (first === undefined) throw new Error("the thread holds no comment");
	return first;
}

describe("resolving a thread", () => {
	it("sends the plain mutation with the thread's id as its one variable", async () => {
		const { gh, written } = provider([
			{ when: ["resolveReviewThread"], stdout: "{}" },
		]);

		await gh.conversation?.resolve(ref, thread);

		expect(written).toHaveLength(1);
		const [api, graphql, flag, query, ...rest] = written[0]?.args ?? [];
		expect([api, graphql, flag]).toEqual(["api", "graphql", "-f"]);
		expect(rest).toEqual(["-f", "threadId=PRRT_kwDO"]);
		// No name and no comment line: only the operation, its one
		// variable and what it selects, however it is spaced.
		const spaced = / ?([(){}:]) ?/g;
		expect(query?.trim().replace(/\s+/g, " ").replace(spaced, "$1")).toBe(
			"query=mutation($threadId:ID!){resolveReviewThread(input:{threadId:$threadId}){thread{id isResolved}}}",
		);
	});
});

describe("where a write runs", () => {
	const answers: Reply[] = [
		{ when: ["--jq", ".node_id"], stdout: "PR_kw123\n" },
		{ when: ["--jq", ".headRefOid"], stdout: "abc123\n" },
		{ when: ["actions/runs?head_sha"], stdout: "9\tci\n" },
		{
			when: ["requested_reviewers"],
			stdout: '{"requested_reviewers":[{"login":"wren"}],"requested_teams":[]}',
		},
		{ when: ["graphql"], stdout: "{}" },
		{ when: ["repos/Harbour/world"], stdout: pull },
	];

	const acts: [string, (gh: ReturnType<typeof provider>["gh"]) => unknown][] = [
		[
			"a review",
			(gh) =>
				gh.conversation?.postReview(ref, {
					verdict: "comment",
					body: "read",
					comments: [],
				}),
		],
		[
			"a review dismissed",
			(gh) => gh.conversation?.dismissReview?.(ref, "4", "stale"),
		],
		[
			"a remark on a file",
			(gh) =>
				gh.conversation?.commentOn?.(
					ref,
					{ subject: "file", path: "a.ts" },
					"here",
				),
		],
		["a reply", (gh) => gh.conversation?.reply(ref, thread, "because")],
		["a thread resolved", (gh) => gh.conversation?.resolve(ref, thread)],
		["a thread reopened", (gh) => gh.conversation?.unresolve?.(ref, thread)],
		["a comment", (gh) => gh.conversation?.comment(ref, "a remark")],
		[
			"a reaction",
			(gh) => gh.conversation?.react?.(ref, at0(thread), "rocket"),
		],
		[
			"a proposal with a label",
			(gh) =>
				gh.authoring?.propose({
					repo,
					base: "main",
					head: "topic",
					title: "Do the thing",
					body: "because",
					draft: true,
					labels: ["ready"],
				}),
		],
		[
			"an edit",
			(gh) =>
				gh.authoring?.edit(ref, {
					title: { action: "set", value: "New" },
					labels: { action: "remove", value: ["old"] },
					assignees: { action: "remove", value: ["wren"] },
				}),
		],
		["a move to ready", (gh) => gh.authoring?.setDraft?.(ref, false)],
		["a close with its reason", (gh) => gh.authoring?.close?.(ref, "done")],
		["a reopening", (gh) => gh.authoring?.reopen?.(ref)],
		["a merge", (gh) => gh.authoring?.merge?.(ref, { method: "squash" })],
		["a rerun", (gh) => gh.authoring?.rerun?.(ref)],
		[
			"reviewers asked",
			(gh) => gh.authoring?.requestReviewers?.(ref, ["wren"]),
		],
	];

	it.each(acts)(
		"sends %s through the exec the machine gives for its repository",
		async (_what, act) => {
			const { gh, read, written, askedFor } = provider(answers);

			await act(gh);

			expect(written.filter(isWrite)).not.toEqual([]);
			expect(read.filter(isWrite)).toEqual([]);
			expect(new Set(askedFor)).toEqual(new Set([repo]));
		},
	);

	it("joins a merge queue through it too", async () => {
		const { gh, read, written } = provider([
			{
				when: ["pulls/123/merge"],
				code: 1,
				stderr: "gh: Changes must be made through the merge queue (HTTP 405)",
			},
			...answers,
		]);

		const outcome = await gh.authoring?.merge?.(ref, { method: "squash" });

		expect(outcome?.kind).toBe("enqueued");
		expect(said(written).join(" ")).toContain("enqueuePullRequest");
		expect(read.filter(isWrite)).toEqual([]);
	});

	it("runs a provider given no such exec through its one exec, as before", async () => {
		const { exec, calls } = fakeExec(answers);

		await createGitHubProvider({ exec }).conversation?.resolve(ref, thread);

		expect(calls.filter(isWrite)).toHaveLength(1);
	});
});

describe("a machine whose host program refuses mutations", () => {
	const answers: Reply[] = [
		{
			when: ["pulls/123/merge"],
			code: 1,
			stderr: "gh: Changes must be made through the merge queue (HTTP 405)",
		},
		{ when: ["--jq", ".node_id"], stdout: "PR_kw123\n" },
		{ when: ["repos/Harbour/world"], stdout: pull },
	];

	const refused: [
		string,
		(gh: ReturnType<typeof provider>["gh"]) => unknown,
	][] = [
		["marking it ready", (gh) => gh.authoring?.setDraft?.(ref, false)],
		["returning it to draft", (gh) => gh.authoring?.setDraft?.(ref, true)],
		["reopening a thread", (gh) => gh.conversation?.unresolve?.(ref, thread)],
		[
			"joining a merge queue",
			(gh) => gh.authoring?.merge?.(ref, { method: "squash" }),
		],
	];

	it.each(refused)(
		"refuses %s itself, in words that end on a way, and sends no mutation",
		async (_what, act) => {
			const { gh, read, written } = provider(answers, true);

			await expect(act(gh)).rejects.toThrow(
				/^This machine's settings say its host program refuses mutations \(review\.hostMutations\), and GitHub .* only by one, so .*Harbour\/world#123 .*\. Ask the network for a session on a machine whose settings don't say so: `mesh_send` to `need`, `about` the repository, saying the change, the act and that this machine's host program refuses it\.$/,
			);
			expect(said([...read, ...written]).join(" ")).not.toContain("graphql");
		},
	);

	it("says ahead that a move between draft and ready is refused, and nothing where it is taken", async () => {
		const kept = provider(answers, true).gh.authoring;
		const free = provider(answers).gh.authoring;

		expect(await kept?.setDraftRefused?.(ref, false)).toMatch(
			/Harbour\/world#123 was not marked ready\. Ask the network/,
		);
		expect(await kept?.setDraftRefused?.(ref, true)).toMatch(
			/Harbour\/world#123 was not returned to draft\. Ask the network/,
		);
		expect(await free?.setDraftRefused?.(ref, false)).toBeUndefined();
	});

	it("still resolves a thread and replies to one", async () => {
		const { gh, written } = provider(
			[
				{ when: ["replies"], stdout: "{}" },
				{ when: ["resolveReviewThread"], stdout: "{}" },
			],
			true,
		);

		await gh.conversation?.reply(ref, thread, "because");
		await gh.conversation?.resolve(ref, thread);

		expect(written).toHaveLength(2);
	});
});
