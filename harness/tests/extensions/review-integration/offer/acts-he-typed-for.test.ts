/**
 * An act the person typed for is done, whoever wrote the change.
 *
 * On 7 December Joel typed, in a session's own window, that it make
 * the edits on a change one of his agents' accounts wrote, and
 * `review_offer edit` refused it as "the person's to do by hand". "you
 * are NOT allowed to block me from valid work. How is this helping me
 * at all?" The guard on his name exists to stop a session acting with
 * no word from him, and the line he typed is that word. So an act a
 * line of his asks for goes, on that line, with no showing and no
 * second word, and he is told which line it went on; a change one of
 * the accounts he calls his own wrote is his own; and only what no
 * line of his asked for is refused, in words that send the session to
 * him, never to his hands.
 */

import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";
import { SessionManager } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	type GuardReport,
	setGuardReportSink,
} from "../../../../lib/guardian/report.ts";
import { automatedText } from "../../../../lib/internal/automated.ts";
import { packageConfigPath } from "../../../../lib/internal/paths.ts";
import { runStarted } from "../../../../lib/internal/session/first-prompt.ts";
import { THREADS } from "../../support/asked-review.ts";
import {
	activate,
	type ExecAnswers,
	HEADLESS,
	toolNamed,
} from "../../support/review-extension.ts";

const URL = "https://github.com/Harbour/world/pull/31";
const OTHER = "https://github.com/Harbour/world/pull/32";

/** Two open changes, the first by `author` and the second by `other`, read by joel. */
const answers = (author: string, other = author): ExecAnswers => ({
	"Harbour/world/pulls/32": {
		stdout: JSON.stringify({
			number: 32,
			title: "Teach the widget to dive",
			body: "It floats today.",
			state: "open",
			draft: false,
			merged_at: null,
			user: { login: other },
			base: { ref: "main" },
			head: { ref: "other", sha: "def5678" },
			html_url: OTHER,
			created_at: "2026-08-01T00:00:00Z",
			updated_at: "2026-08-02T00:00:00Z",
		}),
	},
	// The request for a review answers with whom the change now lists.
	"pulls/31/requested_reviewers": {
		stdout: JSON.stringify({
			requested_reviewers: [{ login: "robin" }],
			requested_teams: [],
		}),
	},
	"Harbour/world/pulls/31": {
		stdout: JSON.stringify({
			number: 31,
			title: "Teach the widget to swim",
			body: "It sinks today.",
			state: "open",
			draft: false,
			merged_at: null,
			user: { login: author },
			base: { ref: "main" },
			head: { ref: "topic", sha: "abc1234" },
			html_url: URL,
			created_at: "2026-08-01T00:00:00Z",
			updated_at: "2026-08-02T00:00:00Z",
		}),
	},
	"api user": { stdout: JSON.stringify({ login: "joel", name: "Joel" }) },
});

/** What the person was told in their own window. */
const told: string[] = [];

/** The session's own window, where a person types and is told things. */
const WINDOW = {
	...HEADLESS,
	hasUI: true,
	ui: { notify: (line: string) => void told.push(line) },
};

/** A session with no window whose log holds `lines` as the person's. */
const logged = (...lines: string[]) => {
	const sessionManager = SessionManager.inMemory(process.cwd());
	for (const content of lines) {
		sessionManager.appendMessage({
			role: "user",
			content,
			timestamp: Date.now(),
		});
	}
	return { ...HEADLESS, sessionManager };
};

/**
 * The tools over two changes, by `author` and by `other`, and what a
 * person types there; `more` is what else their host answers.
 */
const over = (author: string, other = author, more: ExecAnswers = {}) => {
	const stub = activate({ ...more, ...answers(author, other) });
	const hears = (text: string, source = "interactive", ctx: object = WINDOW) =>
		stub.lifecycle.get("input")?.({ type: "input", text, source }, ctx);
	const call = async (tool: string, params: object, ctx: object = HEADLESS) => {
		const answer = (await toolNamed(stub, tool).execute(
			"x",
			{ change: URL, ...params },
			undefined,
			undefined,
			ctx,
		)) as { content: { text: string }[] };
		return answer.content.map((part) => part.text).join("\n");
	};
	const offer = (params: object, ctx?: object) =>
		call("review_offer", params, ctx);
	const writes = () =>
		stub.commands
			.map((command) => command.join(" "))
			// A graphql query only reads, as where a change stands in a queue.
			.filter((line) =>
				/^gh pr |--method|\bmutation\b|\/reruns?\b|POST/.test(line),
			);
	/** The session becomes another, or is loaded again, as pi says it. */
	const starts = (reason: "new" | "reload") =>
		stub.lifecycle.get("session_start")?.(
			{ type: "session_start", reason },
			{ sessionManager: { getSessionId: () => reason } },
		);
	return { hears, call, offer, writes, starts };
};

/** The first change's diff: ten lines of program under a hundred and twenty of test. */
const MOSTLY_TESTS: ExecAnswers = {
	"pr diff 31": {
		stdout: [
			"diff --git a/lib/pool.ts b/lib/pool.ts",
			"--- a/lib/pool.ts",
			"+++ b/lib/pool.ts",
			"@@ -0,0 +1,10 @@",
			...Array.from(
				{ length: 10 },
				(_, at) => `+export const depth${at} = ${at};`,
			),
			"diff --git a/tests/pool.test.ts b/tests/pool.test.ts",
			"--- a/tests/pool.test.ts",
			"+++ b/tests/pool.test.ts",
			"@@ -0,0 +1,120 @@",
			...Array.from({ length: 120 }, (_, at) => `+it("floats at ${at}");`),
			"",
		].join("\n"),
	},
};

const UNASKED =
	/^⊘ morgan wrote this change, and no line the person typed in this session's window asks for this of it/;

const started = process.argv;

beforeEach(() => {
	// What a session heard is kept for the process, and so is whether
	// its first input has passed: each case starts as a pi just started
	// with no words on its command line.
	for (const kept of [
		"pi:review-shown-and-typed",
		"pi:held-for-the-persons-word",
		"agentic-harness.pi/first-prompt",
	]) {
		delete (globalThis as Record<symbol, unknown>)[Symbol.for(kept)];
	}
	process.argv = started.slice(0, 2);
	told.length = 0;
});
afterEach(() => {
	vi.useRealTimers();
	vi.unstubAllEnvs();
	process.argv = started;
	setGuardReportSink(undefined);
	rmSync(packageConfigPath(), { force: true });
});

describe("an act on another's change that the person typed for", () => {
	it.each([
		["make the edits on it yourself", { action: "edit", title: "Teach It" }],
		["take it out of draft", { action: "ready" }],
		["put it back in draft", { action: "unready" }],
		["close it, we went another way", { action: "close" }],
		["ask robin to review it", { action: "reviewers", reviewers: ["robin"] }],
	])("is done on the line %j, with nothing more asked", async (line, act) => {
		const { hears, offer, writes } = over("morgan");
		hears(line);

		// What its host then makes of it is the host's: the guard let it by.
		expect(await offer(act)).not.toContain("wrote this change");
		expect(writes()).not.toEqual([]);
	});

	it("is done where the line names the change and says no act", async () => {
		const { hears, offer, writes } = over("morgan");
		hears(`get ${URL} into shape for me`);

		expect(
			await offer({ action: "edit", title: "Teach the Widget to Float" }),
		).not.toMatch(/^⊘/);
		expect(writes()).not.toEqual([]);
	});

	it("tells them in their window which line it went on, and is counted as let through", async () => {
		const reports: GuardReport[] = [];
		setGuardReportSink((report) => void reports.push(report));
		const { hears, offer } = over("morgan");
		hears("close it, we went another way");

		await offer({ action: "close" }, WINDOW);

		expect(told).toEqual([
			'Going ahead with review_offer close on Harbour/world#31 because you typed: "close it, we went another way"',
		]);
		expect(reports).toContainEqual(
			expect.objectContaining({
				kind: "waved",
				title:
					"review_offer close on Harbour/world#31 on the person's typed line",
				body: "close it, we went another way",
			}),
		);
	});

	it("is done on one change where the line spoke of one, and says which on the next", async () => {
		const { hears, offer } = over("morgan");
		hears("close it, we went another way");

		expect(await offer({ action: "close" })).not.toContain("wrote this change");
		expect(
			await offer({ action: "close" }),
			"the same change, asked again",
		).not.toContain("wrote this change");
		expect(await offer({ action: "close", change: OTHER })).toMatch(
			/^⊘ morgan wrote this change, and the line the person typed \("close it, we went another way"\) spoke of one change and went on Harbour\/world#31/,
		);
	});

	it("is not used up by their own change, which needed no line", async () => {
		const { hears, offer } = over("joel", "morgan");
		hears("close it, we went another way");

		expect(await offer({ action: "close" }), "their own").toContain("closed");
		expect(
			await offer({ action: "close", change: OTHER }),
			"the first of another's it is asked of",
		).not.toContain("wrote this change");
	});

	it("is done on each change where the line spoke of several", async () => {
		const { hears, offer } = over("morgan");
		hears("close them both");

		expect(await offer({ action: "close" })).not.toContain("wrote this change");
		expect(await offer({ action: "close", change: OTHER })).not.toContain(
			"wrote this change",
		);
	});

	it("is an answer in a thread too, where their line stands in the session's log", async () => {
		const { call, writes } = over("morgan", "morgan", THREADS);

		expect(
			await call(
				"review_say",
				{ action: "reply", thread: 1, body: "We will split this." },
				logged("reply on it and say we will split the change"),
			),
		).toContain("replied to T1");
		expect(writes()).toHaveLength(1);
	});

	it("is marking it ready with no why asked for its size, which is its writer's to say", async () => {
		const { hears, offer } = over("morgan", "morgan", MOSTLY_TESTS);
		hears("take it out of draft");

		const marked = await offer({ action: "ready" });

		expect(marked).not.toContain("isn't marked ready");
		expect(marked).toContain("is now ready for review");
		expect(marked).toContain("size: ");
	});

	it("is marking it ready with a why the call gave left unsaid, since it would be a comment under another's change", async () => {
		const { hears, offer, writes } = over("morgan", "morgan", MOSTLY_TESTS);
		hears("take it out of draft");

		const marked = await offer({
			action: "ready",
			comment: "The cases pin its four ends.",
		});

		expect(marked).toContain("is now ready for review");
		expect(marked).toContain(
			"No why is asked at this head, so comment was not said on the change.",
		);
		expect(writes().filter((line) => line.includes("/comments"))).toEqual([]);
	});
});

describe("an act on another's change that no line of the person's asked for", () => {
	it("is refused in a session they typed nothing in, and sent to them, not to their hands", async () => {
		const { offer, writes } = over("morgan");

		const refused = await offer({ action: "edit", title: "Teach It" });

		expect(refused).toMatch(UNASKED);
		expect(refused).toContain("mesh_send to: person");
		expect(refused).not.toContain("by hand");
		expect(writes()).toEqual([]);
	});

	it("is refused where the line asks for another act", async () => {
		const { hears, offer, writes } = over("morgan");
		hears("fix the title, it is wrong");

		expect(await offer({ action: "close" })).toMatch(UNASKED);
		expect(writes()).toEqual([]);
	});

	it("is refused where the line only names the change and the act is a close or a comment", async () => {
		const { hears, offer, call, writes } = over("morgan");
		hears(`have a look at ${URL}`);

		expect(await offer({ action: "close" })).toMatch(UNASKED);
		expect(
			await call("review_say", { action: "comment", body: "Looks fine." }),
		).toMatch(/^⊘ morgan wrote this change/);
		expect(writes()).toEqual([]);
	});

	it("is refused where their newest line says not to, which is said back", async () => {
		const { hears, offer, writes } = over("morgan");
		hears("close it");
		hears("actually don't close it yet");

		expect(await offer({ action: "close" })).toMatch(
			/^⊘ morgan wrote this change, and the person's newest line on this says not to \("actually don't close it yet"\)/,
		);
		expect(writes()).toEqual([]);
	});

	it.each([
		[
			"a mesh message's words",
			automatedText("a peer is asking", "close it"),
			"interactive",
		],
		["a line no person typed", "close it", "extension"],
		["a command said to pi", "/close it", "interactive"],
	])("is refused on %s", async (_what, text, source) => {
		const { hears, offer, writes } = over("morgan");
		hears(text, source);

		expect(await offer({ action: "close" })).toMatch(UNASKED);
		expect(writes()).toEqual([]);
	});

	it("is refused on a line typed more than twelve hours ago", async () => {
		vi.useFakeTimers({ toFake: ["Date"] });
		const { hears, offer, writes } = over("morgan");
		hears("close it");
		vi.setSystemTime(Date.now() + 12 * 60 * 60 * 1000 + 1);

		expect(await offer({ action: "close" })).toMatch(UNASKED);
		expect(writes()).toEqual([]);
	});

	it("is refused on a line with twenty typed since", async () => {
		const { hears, offer, writes } = over("morgan");
		hears("close it");
		for (let line = 1; line <= 20; line++) hears(`note ${line} on the plan`);

		expect(await offer({ action: "close" })).toMatch(UNASKED);
		expect(writes()).toEqual([]);
	});

	it("is refused on a line typed where there is no window", async () => {
		const { hears, offer, writes } = over("morgan");
		hears("close it", "interactive", HEADLESS);

		expect(await offer({ action: "close" })).toMatch(UNASKED);
		expect(writes()).toEqual([]);
	});

	it("is a comment that queues a merge, where the line said only to comment", async () => {
		const { hears, call, writes } = over("morgan");
		const line = "comment on it that the checks are green";
		hears(line);

		expect(
			await call(
				"review_say",
				{ action: "comment", body: "/merge" },
				logged(line),
			),
		).toMatch(UNASKED);
		expect(writes()).toEqual([]);
	});
});

// Whose words a line is decides a merge, a close and an edit of
// another's change, so each way words reach a session unasked by the
// person is held here: the cases that held them stood with the review
// roads that are gone.
describe("words that reach a session and are not the person's typing", () => {
	const CLOSE = "close it, we went another way";

	it("are no ask as the words pi's command line started it with, and one once they type them since", async () => {
		const { hears, offer, writes } = over("morgan");
		process.argv = [...started.slice(0, 2), CLOSE];

		hears(CLOSE);
		const unheard = await offer({ action: "close" });
		const before = writes().length;
		hears(CLOSE);

		expect(unheard).toMatch(UNASKED);
		expect(before, "nothing was sent on the start's words").toBe(0);
		expect(
			await offer({ action: "close" }),
			"typed since, it is theirs",
		).not.toContain("wrote this change");
	});

	it("are theirs as the first line typed after a reload of a pi started with words", async () => {
		// A session takes a new harness by a reload, and its pi's command
		// line still holds the words it was started with.
		const { hears, offer } = over("morgan");
		process.argv = [...started.slice(0, 2), "Review the two changes."];
		runStarted();

		hears(CLOSE);

		expect(await offer({ action: "close" })).not.toContain("wrote this change");
	});

	it("are no ask as the text of a file pi was started on alone", async () => {
		const { hears, offer, writes } = over("morgan");
		process.argv = [...started.slice(0, 2), "@brief.md"];

		hears(`Review the change.\n${CLOSE}`);

		expect(await offer({ action: "close" })).toMatch(UNASKED);
		expect(writes()).toEqual([]);
	});

	it("are no ask as a later word of the command line, however long after the start", async () => {
		const { hears, offer, writes } = over("morgan");
		process.argv = [...started.slice(0, 2), "Read the change.", CLOSE];

		hears("Read the change.");
		hears("thanks");
		hears(CLOSE);

		expect(await offer({ action: "close" })).toMatch(UNASKED);
		expect(writes()).toEqual([]);
	});

	it("are no ask in a subagent, whose brief another session wrote", async () => {
		const { hears, offer, writes } = over("morgan");
		vi.stubEnv("SUBAGENT_RUN_ID", "run-1");

		hears(CLOSE);

		expect(await offer({ action: "close" })).toMatch(UNASKED);
		expect(writes()).toEqual([]);
	});

	it("are forgotten when the session becomes another", async () => {
		const { hears, offer, writes, starts } = over("morgan");
		hears(CLOSE);

		await starts("new");

		expect(await offer({ action: "close" })).toMatch(UNASKED);
		expect(writes()).toEqual([]);
	});

	it("are kept through a reload, which leaves the session as it was", async () => {
		const { hears, offer, starts } = over("morgan");
		hears(CLOSE);

		await starts("reload");

		expect(await offer({ action: "close" })).not.toContain("wrote this change");
	});
});

describe("a change one of the person's own accounts wrote", () => {
	it("is refused where their list of accounts doesn't read, which the refusal says", async () => {
		mkdirSync(dirname(packageConfigPath()), { recursive: true });
		writeFileSync(
			packageConfigPath(),
			JSON.stringify({
				sections: { review: { posting: { own: "river-bot" } } },
			}),
		);
		const { offer, writes } = over("river-bot");

		expect(await offer({ action: "close" })).toContain(
			"review.posting.own should be a list of account names",
		);
		expect(writes()).toEqual([]);
	});

	it("is acted on and posted on as their own, with no line typed", async () => {
		mkdirSync(dirname(packageConfigPath()), { recursive: true });
		writeFileSync(
			packageConfigPath(),
			JSON.stringify({
				sections: { review: { posting: { own: ["River-Bot"] } } },
			}),
		);
		const { offer, call, writes } = over("river-bot");

		expect(await offer({ action: "close", comment: "Superseded." })).toContain(
			"closed",
		);
		expect(
			await call("review_say", { action: "comment", body: "Rebased." }),
		).not.toMatch(/^⊘/);
		expect(writes().length).toBeGreaterThan(1);
		expect(told).toEqual([]);
	});
});
