/**
 * In a repository of the person's own a change is marked ready, or
 * proposed for review, with no council of ours started: the rule that
 * holds a change for one (Joel, 17 November: "we must run our own
 * reviews on everything before asking for reviews from others") is
 * about asking other people, and there nobody else is asked. The
 * writer merges once its checks pass and a council reads it after.
 * Naming reviewers asks other people wherever the change lives.
 */

import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { witnessCouncilsWith } from "../../../../extensions/review-integration/reviewed-first.ts";
import { packageConfigPath } from "../../../../lib/internal/paths.ts";
import {
	activate,
	type ExecAnswers,
	HEADLESS,
	toolNamed,
} from "../../support/review-extension.ts";

/** One open draft by joel in `repo`, read by joel. */
const answers = (repo: string): ExecAnswers => ({
	[`${repo}/pulls/31`]: {
		stdout: JSON.stringify({
			number: 31,
			title: "Teach the widget to swim",
			body: "It sinks today.",
			state: "open",
			draft: true,
			merged_at: null,
			user: { login: "joel" },
			base: { ref: "main" },
			head: { ref: "topic", sha: `abc1234${"0".repeat(33)}` },
			html_url: `https://github.com/${repo}/pull/31`,
			created_at: "2026-08-01T00:00:00Z",
			updated_at: "2026-08-02T00:00:00Z",
		}),
	},
	"api user": { stdout: JSON.stringify({ login: "joel", name: "Joel" }) },
});

/** Keep `own` as the repositories the person lists as their own. */
const listing = (own: unknown) => {
	mkdirSync(dirname(packageConfigPath()), { recursive: true });
	writeFileSync(
		packageConfigPath(),
		JSON.stringify({ sections: { review: { own } } }),
	);
};

afterEach(() => rmSync(packageConfigPath(), { force: true }));

/** review_offer over one change in `repo` that no council of ours has read. */
const unread = (repo: string, more: ExecAnswers = {}) => {
	const stub = activate({ ...more, ...answers(repo) });
	witnessCouncilsWith(async () => false);
	const offer = async (params: object) => {
		const answer = (await toolNamed(stub, "review_offer").execute(
			"x",
			{ change: `https://github.com/${repo}/pull/31`, ...params },
			undefined,
			undefined,
			HEADLESS,
		)) as { content: { text: string }[] };
		return answer.content.map((part) => part.text).join("\n");
	};
	return { offer, commands: stub.commands };
};

const HELD = "No council of ours has read";

/** The change's diff as its host answers it: one file edited at each path. */
const touching = (...paths: string[]): ExecAnswers => ({
	"pr diff 31": {
		stdout: paths
			.flatMap((path) => [
				`diff --git a/${path} b/${path}`,
				"index 1111111..2222222 100644",
				`--- a/${path}`,
				`+++ b/${path}`,
				"@@ -1 +1 @@",
				"-sinks",
				"+floats",
			])
			.concat("")
			.join("\n"),
	},
});

/** The change's diff as its host answers it: 20 lines of program, 100 of test. */
const HEAVY: ExecAnswers = {
	"pr diff 31": {
		stdout: [
			"diff --git a/lib/a.ts b/lib/a.ts",
			"--- a/lib/a.ts",
			"+++ b/lib/a.ts",
			"@@ -0,0 +1,20 @@",
			...Array.from({ length: 20 }, (_, at) => `+const a${at} = ${at};`),
			"diff --git a/tests/a.test.ts b/tests/a.test.ts",
			"--- a/tests/a.test.ts",
			"+++ b/tests/a.test.ts",
			"@@ -0,0 +1,100 @@",
			...Array.from({ length: 100 }, (_, at) => `+it(${at});`),
			"",
		].join("\n"),
	},
};

/** What the change's remarks hold, as its host lists them. */
const remarked = (...bodies: string[]): ExecAnswers => ({
	"issues/31/comments?": {
		stdout: JSON.stringify(
			bodies.map((body, id) => ({ id, body, user: { login: "joel" } })),
		),
	},
});

/** The person's own corner of a repository an organisation holds. */
const CORNER = [{ repo: "harbour/world", paths: ["home/their-corner/"] }];

describe("marking a change ready", () => {
	it("says how big it is, by what its lines are", async () => {
		const { offer } = unread(
			"Joel/widgets",
			touching("lib/a.ts", "tests/a.test.ts"),
		);

		expect(await offer({ action: "ready" })).toContain(
			"\n   size: 1 program, 1 test, 0 comment and 0 document lines added, 2 removed, in 2 files of 2 zones (lib, tests); 1.0 lines of test, comment and document to each of program",
		);
	});

	it("says its size went unread where its diff can't be read", async () => {
		const { offer } = unread("Joel/widgets", {
			"pr diff 31": { code: 1, stderr: "the diff is too big\nTry less." },
		});

		expect(
			await offer({ action: "ready" }),
			"in one line, whatever the refusal went on to say",
		).toMatch(
			/is now ready for review\.\n {3}size not read: [^\n]*the diff is too big$/,
		);
	});

	it("says nothing of size as it goes back to a draft", async () => {
		const { offer } = unread("Joel/widgets", touching("lib/a.ts"));

		expect(await offer({ action: "unready" })).toMatch(/is now a draft\.$/);
	});
});

describe("marking ready a change whose other lines outweigh its program", () => {
	const SIZE =
		"20 program, 100 test, 0 comment and 0 document lines added, 0 removed, in 2 files of 2 zones (lib, tests); 5.0 lines of test, comment and document to each of program";
	const WHY = "The fix is one branch and the cases pin its four ends.";

	/** What a ready over `more` ran at the change's host, a line each. */
	const readied = async (params: object, more: ExecAnswers = {}) => {
		const { offer, commands } = unread("Joel/widgets", { ...HEAVY, ...more });
		const answer = await offer({ action: "ready", ...params });
		const ran = commands.map((command) => command.join(" "));
		return {
			answer,
			posts: ran.filter((line) => line.includes("--method POST")),
			posted: ran.findIndex((line) => line.includes("--method POST")),
			marked: ran.findIndex((line) =>
				line.includes("markPullRequestReadyForReview"),
			),
		};
	};

	// Five refusals in five sessions in a day: the counts and the head a
	// remark must open with were said only by the refusal, so each
	// change over the measure paid one refused call.
	it("is marked in one call that gives the why, said first as the remark at its head", async () => {
		const { answer, posts, posted, marked } = await readied({ comment: WHY });

		expect(answer).toContain("is now ready for review");
		expect(posts).toHaveLength(1);
		expect(posts[0]).toContain("repos/Joel/widgets/issues/31/comments");
		expect(posts[0]).toContain(`body=Size at abc1234: ${WHY}`);
		expect(marked, "marked once its why is on the change").toBeGreaterThan(
			posted,
		);
	});

	it("opens the why once where the call wrote the opening itself", async () => {
		const { posts } = await readied({ comment: `Size at abc1234: ${WHY}` });

		expect(posts).toHaveLength(1);
		expect(posts[0]).toContain(`body=Size at abc1234: ${WHY}`);
	});

	it("isn't marked where the why can't go out as a remark, and says the remark's refusal", async () => {
		const { answer, posts, marked } = await readied({
			comment: "A fix-after pins the four ends.",
		});

		expect(answer).toContain(
			"isn't marked ready: its why was not said on the change. This goes out in the person's name, and it carries our workings",
		);
		expect(posts).toHaveLength(0);
		expect(marked).toBe(-1);
	});

	it.each([
		[
			"where a remark at its head says why already",
			remarked(`Size at abc1234: ${WHY}`),
		],
		[
			"where its lines don't outweigh its program",
			touching("lib/a.ts", "tests/a.test.ts"),
		],
	])("is marked and says nothing on the change %s", async (_where, more) => {
		const { answer, posts } = await readied({ comment: WHY }, more);

		expect(answer).toMatch(
			/is now ready for review\.\n {3}size: [^\n]*\n {3}No why is asked at this head, so comment was not said on the change\.$/,
		);
		expect(posts).toHaveLength(0);
	});

	it.each([
		["asks why, and marks nothing", {}, {}, "isn't marked ready"],
		["takes a blank why as none", {}, { comment: " \n" }, "isn't marked ready"],
		[
			"goes ahead where a remark on the change says why at its head",
			remarked("Looks right.", `Size at abc1234: ${WHY}`),
			{},
			"is now ready for review",
		],
		[
			"asks again once the head has moved",
			remarked(`Size at 0000000: ${WHY}`),
			{},
			"isn't marked ready",
		],
	])("%s", async (_what, remarks, params, said) => {
		const { offer, commands } = unread("Joel/widgets", {
			...HEAVY,
			...remarks,
		});

		const answer = await offer({ action: "ready", ...params });

		expect(answer).toContain(said);
		const ran = commands.map((command) => command.join(" "));
		expect(
			ran.some((line) => line.includes("markPullRequestReadyForReview")),
			"whether it was marked ready at its host",
		).toBe(said !== "isn't marked ready");
		expect(
			ran.find((line) => line.includes("--method POST")),
			"what marking it ready said on the change",
		).toBeUndefined();
	});

	it("says what it asks: the call that gives the why and the remark it makes, or fewer lines", async () => {
		const { offer } = unread("Joel/widgets", HEAVY);

		expect(await offer({ action: "ready" })).toContain(
			`isn't marked ready: ${SIZE}. Mark it ready again with comment set to one line of why its tests, comments and documents must outweigh its program so (review_offer ready), which is said on the change as a remark opening "Size at abc1234: "; or cut them down first: a row in a standing table over a new test.`,
		);
	});
});

describe("marking a change ready that no council of ours has read", () => {
	it("goes ahead in a repository the host says is the signed-in person's", async () => {
		const { offer } = unread("Joel/widgets");

		expect(await offer({ action: "ready" })).not.toContain(HELD);
	});

	it("waits for a council in a repository that is another's", async () => {
		const { offer } = unread("Harbour/world");

		expect(await offer({ action: "ready" })).toContain(HELD);
	});

	it("goes ahead in a repository the person lists as their own", async () => {
		listing(["harbour/world"]);
		const { offer } = unread("Harbour/world");

		expect(await offer({ action: "ready" })).not.toContain(HELD);
	});

	it("waits where the list names another repository, or part of this one's name", async () => {
		listing(["harbour/else", "world"]);
		const { offer } = unread("Harbour/world");

		expect(await offer({ action: "ready" })).toContain(HELD);
	});

	it("still waits to be put to reviewers, in their own repository too", async () => {
		const { offer } = unread("Joel/widgets");

		expect(
			await offer({ action: "reviewers", reviewers: ["robin"] }),
		).toContain(HELD);
	});
});

describe("marking ready, unread, in a repository listed as their own under some paths", () => {
	it("goes ahead where every file the change touches lies under them", async () => {
		listing(CORNER);
		const { offer } = unread(
			"Harbour/world",
			touching("home/their-corner/a.nix", "home/their-corner/deep/b.nix"),
		);

		expect(await offer({ action: "ready" })).not.toContain(HELD);
	});

	it("waits where one file lies outside them, since that part asks other people", async () => {
		listing(CORNER);
		const { offer } = unread(
			"Harbour/world",
			touching("home/their-corner/a.nix", "areas/core/x.rb"),
		);

		expect(await offer({ action: "ready" })).toContain(HELD);
	});

	it("waits where a folder only begins with their corner's name", async () => {
		listing(CORNER);
		const { offer } = unread(
			"Harbour/world",
			touching("home/their-corner-too/a.nix"),
		);

		expect(await offer({ action: "ready" })).toContain(HELD);
	});

	it("waits where the change moves a file out from under them", async () => {
		listing(CORNER);
		const { offer } = unread("Harbour/world", {
			"pr diff 31": {
				stdout: [
					"diff --git a/home/their-corner/x.rb b/areas/core/x.rb",
					"similarity index 100%",
					"rename from home/their-corner/x.rb",
					"rename to areas/core/x.rb",
					"",
				].join("\n"),
			},
		});

		expect(await offer({ action: "ready" })).toContain(HELD);
	});

	it("waits where one file's path can't be read, since it may lie outside them", async () => {
		listing(CORNER);
		const { offer } = unread("Harbour/world", {
			"pr diff 31": {
				stdout: [
					touching("home/their-corner/a.nix")["pr diff 31"]?.stdout,
					// A name git quotes, in a change with no --- and +++ pair.
					'diff --git "a/areas/core/caf\\303\\251.bin" "b/areas/core/caf\\303\\251.bin"',
					"index 1111111..2222222 100644",
					'Binary files "a/areas/core/caf\\303\\251.bin" and "b/areas/core/caf\\303\\251.bin" differ',
					"",
				].join("\n"),
			},
		});

		expect(await offer({ action: "ready" })).toContain(HELD);
	});

	it("waits where the change moves a file in from outside them", async () => {
		listing(CORNER);
		const { offer } = unread("Harbour/world", {
			"pr diff 31": {
				stdout: [
					"diff --git a/areas/core/x.rb b/home/their-corner/x.rb",
					"similarity index 100%",
					"rename from areas/core/x.rb",
					"rename to home/their-corner/x.rb",
					"",
				].join("\n"),
			},
		});

		expect(await offer({ action: "ready" })).toContain(HELD);
	});

	it("waits for a lookalike folder where the corner is listed with no slash after it", async () => {
		listing([{ repo: "harbour/world", paths: ["home/their-corner"] }]);
		const { offer } = unread(
			"Harbour/world",
			touching("home/their-corner-too/a.nix"),
		);

		expect(await offer({ action: "ready" })).toContain(HELD);
	});

	it("waits where the change touches no file at all", async () => {
		listing(CORNER);
		const { offer } = unread("Harbour/world", { "pr diff 31": { stdout: "" } });

		expect(await offer({ action: "ready" })).toContain(HELD);
	});

	it("says, beside the wait, that the list didn't read, so nobody wonders why a listed corner waits", async () => {
		listing([...CORNER, { repo: "harbour/world" }]);
		const { offer } = unread(
			"Harbour/world",
			touching("home/their-corner/a.nix"),
		);

		const waits = await offer({ action: "ready" });

		expect(waits).toContain(HELD);
		expect(waits).toContain(
			"review.own should be a list of repositories, each a name or",
		);
		expect(waits).toContain("so nothing it lists is read as the person's own.");
	});

	it("says nothing of the list beside a wait where it read and another part of the config didn't", async () => {
		mkdirSync(dirname(packageConfigPath()), { recursive: true });
		writeFileSync(
			packageConfigPath(),
			JSON.stringify({
				sections: { review: { posting: "nobody", own: CORNER } },
			}),
		);
		const { offer } = unread("Harbour/world", touching("areas/core/x.rb"));

		const waits = await offer({ action: "ready" });

		expect(waits).toContain(HELD);
		expect(waits).not.toContain("Note:");
	});

	it("waits where the change's files can't be read, or it touches none", async () => {
		listing(CORNER);
		const { offer } = unread("Harbour/world", {
			"pr diff 31": { code: 1, stderr: "the diff is too big" },
		});

		expect(await offer({ action: "ready" })).toContain(HELD);
	});

	it("goes ahead for a file outside them where another entry lists the whole repository", async () => {
		listing([...CORNER, "Harbour/world"]);
		const { offer } = unread("Harbour/world", touching("areas/core/x.rb"));

		expect(await offer({ action: "ready" })).not.toContain(HELD);
	});
});
