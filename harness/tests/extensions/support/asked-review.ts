/**
 * A session over a colleague's changes, as the cases on a review the
 * person asked for drive one: what it hears typed, what it reads,
 * drafts and publishes, and what its person is told. Each case starts
 * as a pi just started, with nothing heard.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";
import { SessionManager } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, vi } from "vitest";
import { setGuardReportSink } from "../../../lib/guardian/report.ts";
import { packageConfigPath } from "../../../lib/internal/paths.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../lib/mesh/worker-socket.ts";
import { dir, node, useStandInNode } from "../../support/worker-node.ts";
import { activate, HEADLESS, toolNamed } from "./review-extension.ts";

export const link = (pull: number) =>
	`https://github.com/Harbour/wharf/pull/${pull}`;

/**
 * Keep `posting` as the person's posting settings in the package
 * config. The suite that keeps one removes the file after each case.
 */
export const keeping = (posting: object) => {
	mkdirSync(dirname(packageConfigPath()), { recursive: true });
	writeFileSync(
		packageConfigPath(),
		JSON.stringify({ sections: { review: { posting } } }),
	);
};

/** One open change by morgan, as its host answers it, its head at `sha`. */
export const answered = (pull: number, sha = "abc1234") => ({
	[`Harbour/wharf/pulls/${pull}`]: {
		stdout: JSON.stringify({
			number: pull,
			title: "Teach the widget to swim",
			body: "It sinks today.",
			state: "open",
			draft: false,
			merged_at: null,
			user: { login: "morgan" },
			base: { ref: "main" },
			head: { ref: "topic", sha },
			html_url: link(pull),
			created_at: "2026-08-01T00:00:00Z",
			updated_at: "2026-08-02T00:00:00Z",
		}),
	},
	[`pr diff ${pull}`]: {
		stdout: [
			"diff --git a/lib/pool.rb b/lib/pool.rb",
			"index 1111111..2222222 100644",
			"--- a/lib/pool.rb",
			"+++ b/lib/pool.rb",
			"@@ -1 +1 @@",
			"-sinks",
			"+floats",
			"",
		].join("\n"),
	},
});

/** What the person was told in their own window. */
export const told: string[] = [];

/** The session's own window, where a person types and is told things. */
export const WINDOW = {
	...HEADLESS,
	hasUI: true,
	ui: { notify: (line: string) => void told.push(line) },
};

/** The host's answer of one open thread, morgan's, with one comment. */
export const THREADS = {
	PrReviewThreads: {
		stdout: JSON.stringify({
			data: {
				repository: {
					pullRequest: {
						reviewThreads: {
							nodes: [
								{
									id: "PRRT_one",
									isResolved: false,
									isOutdated: false,
									path: "lib/pool.rb",
									line: 1,
									startLine: null,
									diffSide: "RIGHT",
									comments: {
										nodes: [
											{
												id: "PRRC_one",
												databaseId: 555,
												author: { login: "morgan" },
												body: "Does it float in salt water?",
												createdAt: "2026-08-02T00:00:00Z",
												url: `${link(756)}#discussion_r555`,
											},
										],
									},
								},
							],
							pageInfo: { hasNextPage: false, endCursor: null },
						},
					},
				},
			},
		}),
	},
};

/**
 * A session signed in as joel over morgan's changes, each its own,
 * driven from `window` where a call names no other.
 */
export const session = (
	pulls: number[],
	more: object = {},
	window: object = WINDOW,
) => {
	const stub = activate({
		// A case may have the host answer who is signed in otherwise.
		"api user": { stdout: JSON.stringify({ login: "joel", name: "Joel" }) },
		...more,
		...Object.assign({}, ...pulls.map((pull) => answered(pull))),
		// No other change is open beside those a case lists itself.
		"pr list": { stdout: "[]" },
	});
	const hears = (text: string, source = "interactive", ctx: object = window) =>
		stub.lifecycle.get("input")?.({ type: "input", text, source }, ctx);
	const call = async (
		tool: string,
		pull: number,
		params: object,
		ctx: object = window,
	) => {
		const answer = (await toolNamed(stub, tool).execute(
			"x",
			{ change: link(pull), ...params },
			undefined,
			undefined,
			ctx,
		)) as { content: { text: string }[] };
		return answer.content.map((part) => part.text).join("\n");
	};
	/** Read `pull`'s diff, as a review of it begins. */
	const reads = (pull: number) => call("review_see", pull, { action: "diff" });
	/** Draft a review of `pull` carrying `verdict`, shown to nobody. */
	const drafts = (pull: number, verdict = "comment") =>
		call("review_draft", pull, {
			action: "verdict",
			verdict,
			body: "Looks fine in the shallow end.",
		});
	const publishes = (pull: number) =>
		call("review_draft", pull, { action: "publish" });
	/** Read `pull`, draft a review of it and publish that. */
	const reviews = async (pull: number, verdict = "comment") => {
		await reads(pull);
		await drafts(pull, verdict);
		return publishes(pull);
	};
	const posts = () => stub.commands.filter(isPost).length;
	return { stub, hears, call, reads, drafts, publishes, reviews, posts };
};

/**
 * The mutations that say something in a thread and name no method: an
 * answer in it, and its resolving or reopening, which says in the
 * person's name that a remark is settled or is not.
 */
const SAYS_IN_A_THREAD =
	/\b(?:addPullRequestReviewThreadReply|resolveReviewThread|unresolveReviewThread)\b/;

/**
 * Whether a command sent to the host posts something there: by its
 * method, or as an answer in a thread or its resolving or reopening,
 * which go as mutations and name no method.
 */
export const isPost = (command: readonly string[]): boolean =>
	command.includes("POST") ||
	command.some((part) => SAYS_IN_A_THREAD.test(part));

export const REFUSED = /^⊘ morgan wrote this change/;

/** A window on a session of its own, whose log holds `lines` as said to it. */
export const windowHolding = (...lines: string[]) => {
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

/**
 * A session over morgan's change `pull`, its host answering `more`
 * beside the change, and what a case drives it with from the window
 * `ctx`: a review read, drafted and published under `verdict`, and an
 * answer in the one thread its host holds, since a comment under
 * another's change is refused.
 */
export const drivenOver = (pull: number, ctx: object, more: object = {}) => {
	const made = session([pull], { ...THREADS, ...more });
	return {
		...made,
		reviewsAs: async (verdict: string) => {
			await made.call("review_see", pull, { action: "diff" }, ctx);
			await made.call(
				"review_draft",
				pull,
				{ action: "verdict", verdict, body: "Looks fine in the shallow end." },
				ctx,
			);
			return made.call("review_draft", pull, { action: "publish" }, ctx);
		},
		says: () =>
			made.call(
				"review_say",
				pull,
				{ action: "reply", thread: 1, body: "It does, in both." },
				ctx,
			),
	};
};

/**
 * Stand a node in for each case of the suite that calls this, and
 * answer how a case has it say the person asked the session's start
 * at `from`, or that a cell did: the session is pointed at that node,
 * and what the node heard is answered.
 */
export const useNodeThePersonAsked = () => {
	useStandInNode();
	return async (from: string, by: Asker = "person") => {
		const heard = await node(() => [startAskedAt(from, by)]);
		vi.stubEnv(WORKER_SOCKET_VARIABLE, `${dir}/worker.sock`);
		return heard;
	};
};

/**
 * Who a stand-in node says asked a start: the person, the person
 * from their launcher as the session's own node proved it (which
 * names no machine), a cell, or nobody it can name, which is what a
 * node says of a start whose command handed its session no seed.
 */
type Asker = "person" | "launcher" | "cell" | "unsaid";

/** A node's word of a start asked at `from`, as `by` has it say. */
const startAskedAt = (from: string, by: Asker) => {
	const at = Date.now() - 60_040;
	const words = "c".repeat(64);
	const said = {
		person: { asked: { by, at, words, from } },
		launcher: { asked: { by: "person", at, words, surface: "launcher" } },
		cell: { asked_of: { address: "CELL42", at, words, joined: 0 } },
		unsaid: {},
	};
	const asked = said[by];
	return JSON.stringify({
		Ok: {
			StartedOwn: {
				held: "hold-9",
				by: "unknown",
				at: Date.now() - 60_000,
				...asked,
			},
		},
	});
};

const started = process.argv;

beforeEach(() => {
	// What a session heard is kept for the process, and so is whether
	// its first input has passed: each case starts as a pi just started
	// with no words on its command line.
	for (const kept of [
		"pi:review-shown-and-typed",
		"pi:review-started-ask",
		"pi:person-behind",
		"pi:held-for-the-persons-word",
		"pi:typed-yes-met-held-acts",
		"agentic-harness.pi/first-prompt",
	]) {
		delete (globalThis as Record<symbol, unknown>)[Symbol.for(kept)];
	}
	process.argv = started.slice(0, 2);
	told.length = 0;
});
afterEach(() => {
	process.argv = started;
	setGuardReportSink(undefined);
	vi.unstubAllEnvs();
	vi.useRealTimers();
});
