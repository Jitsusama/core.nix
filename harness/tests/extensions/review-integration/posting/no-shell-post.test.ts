/**
 * No comment or review goes from the shell on a change the person
 * did not write.
 *
 * The person's word of 6 December: nothing is posted in their name on
 * anyone else's change. The review tools hold that; a `gh pr comment`
 * or a `gh pr review` typed as a command went round them, on any
 * author's change. So one is refused before it runs, with the review
 * tools named as the way, and nothing is asked of the person. On their
 * own change it runs as it always did, and the merge's command, said
 * alone, is not held here.
 */

import { rmSync } from "node:fs";
import { afterEach, describe, expect, it } from "vitest";
import { setGuardReportSink } from "../../../../lib/guardian/report.ts";
import { packageConfigPath } from "../../../../lib/internal/paths.ts";
import { keeping, link, session, WINDOW } from "../../support/asked-review.ts";

/** A checkout of Harbour/wharf, as git answers of it. */
const CHECKOUT = {
	"rev-parse --show-toplevel": { stdout: "/repo\n" },
	"--get-regexp": {
		stdout: "remote.origin.url https://github.com/Harbour/wharf\n",
	},
};

/** The host signed in as morgan, who wrote every change here. */
const AS_MORGAN = {
	"api user": { stdout: JSON.stringify({ login: "morgan", name: "Morgan" }) },
};

/**
 * A session over morgan's changes in a checkout of their repository,
 * and what it is answered when it types `command` in its shell:
 * nothing where the command runs, the refusal's words where it is
 * refused.
 */
const over = (pulls: number[], more: object = {}) => {
	const made = session(pulls, { ...CHECKOUT, ...more });
	const refusals: { guard: string; kind: string }[] = [];
	setGuardReportSink(({ guard, kind }) => void refusals.push({ guard, kind }));
	const types = async (command: string) => {
		const answer = (await made.stub.lifecycle.get("tool_call")?.(
			{
				type: "tool_call",
				toolName: "bash",
				toolCallId: "x",
				input: { command },
			},
			{ ...WINDOW, cwd: "/repo" },
		)) as { block?: boolean; reason?: string } | undefined;
		return answer?.block ? (answer.reason ?? "") : undefined;
	};
	return { ...made, types, refusals };
};

afterEach(() => rmSync(packageConfigPath(), { force: true }));

describe("a comment typed in the shell on a change the person did not write", () => {
	it.each([
		["its page", `gh pr comment ${link(3501)} --body 'Two things.'`],
		["its number and repository", "gh pr comment 3501 -R Harbour/wharf -b x"],
		["its number in the checkout", "gh pr comment 3501 --body 'Two things.'"],
		["its number after a cd", "cd /repo && gh pr comment 3501 --body x"],
	])(
		"is refused before it runs, named by %s, with the review tools as the way",
		async (_by, command) => {
			const { types, refusals } = over([3501]);

			const refused = await types(command);

			expect(refused).toMatch(
				/^Not run: morgan wrote Harbour\/wharf#3501, and no comment is posted on a change the person did not write/,
			);
			expect(refused).toContain("review_draft");
			expect(refused).toContain("review_say reply");
			expect(refused).toContain("nothing here waits on the person");
			expect(refusals).toEqual([{ guard: "review-say", kind: "refused" }]);
		},
	);

	it("is refused where its author is on their list, as a tool's comment is", async () => {
		keeping({ authors: [{ author: "morgan" }] });
		const { types } = over([3502]);

		expect(await types(`gh pr comment ${link(3502)} --body x`)).toMatch(
			/^Not run: morgan wrote/,
		);
	});

	it("is refused for the branch checked out, asked of its host", async () => {
		const { types, stub } = over([3503], {
			"pr view": { stdout: `${link(3503)}\n` },
		});

		expect(await types("gh pr comment --body 'Two things.'")).toMatch(
			/^Not run: morgan wrote Harbour\/wharf#3503/,
		);
		expect(stub.commands.map((one) => one.join(" "))).toContain(
			"gh pr view --json url --jq .url",
		);
	});
});

describe("a review typed in the shell on a change the person did not write", () => {
	it.each([
		"--approve",
		"--comment --body 'Looks fine.'",
		"--request-changes -b 'Not yet.'",
	])(
		"is refused before it runs, with the review tools as the way: %s",
		async (flags) => {
			const { types, refusals } = over([3511]);

			const refused = await types(`gh pr review ${link(3511)} ${flags}`);

			expect(refused).toMatch(
				/^Not run: morgan wrote Harbour\/wharf#3511, and a review of a change the person did not write is posted by the review tools alone/,
			);
			expect(refused).toContain("review_draft");
			expect(refused).toContain("nothing here waits on the person");
			expect(refusals).toEqual([{ guard: "review-publish", kind: "refused" }]);
		},
	);
});

describe("a comment or review typed in the shell on the person's own change", () => {
	it.each([
		"gh pr comment 3521 --body 'Rebased on main.'",
		"gh pr comment 3521 --body-file - <<'EOF'\nRebased on main.\nEOF",
		`gh pr review ${link(3521)} --comment --body 'A note to self.'`,
	])("runs as it always did: %s", async (command) => {
		const { types, refusals } = over([3521], AS_MORGAN);

		expect(await types(command)).toBeUndefined();
		expect(refusals).toEqual([]);
	});

	it("runs where an account they call their own wrote it", async () => {
		keeping({ own: ["morgan"] });
		const { types } = over([3522]);

		expect(await types(`gh pr comment ${link(3522)} --body x`)).toBeUndefined();
	});
});

describe("the merge's command, typed alone as a comment", () => {
	it("is not held here, and whose the change is, is not asked", async () => {
		const { types, stub } = over([3531]);

		expect(
			await types(`gh pr comment ${link(3531)} --body /merge`),
		).toBeUndefined();
		expect(stub.commands).toEqual([]);
	});

	it("is refused with words after it", async () => {
		const { types } = over([3532]);

		expect(
			await types(`gh pr comment ${link(3532)} --body '/merge and thanks'`),
		).toMatch(/^Not run: morgan wrote/);
	});
});

describe("a comment or review whose change can't be told from the person's own", () => {
	it("is refused where the host doesn't say who is signed in", async () => {
		const { types } = over([3541], {
			"api user": { code: 1, stderr: "HTTP 401" },
		});

		const refused = await types(`gh pr comment ${link(3541)} --body x`);

		expect(refused).toMatch(
			/^Not run: whose change this comment would go on couldn't be told \(This change's host didn't say who is signed in/,
		);
		expect(refused).toContain("review_say (action comment)");
		expect(refused).toContain("review_draft");
	});

	it("is refused where the host names no change for the branch", async () => {
		const { types } = over([3542], {
			"pr view": { code: 1, stderr: "no pull requests found for branch" },
		});

		expect(await types("gh pr review --approve")).toMatch(
			/^Not run: whose change this review would go on couldn't be told \(no pull requests found for branch\)/,
		);
	});

	it("is refused where the folder it runs in can't be read from the line", async () => {
		const { types } = over([3543]);

		expect(await types('cd "$TREE" && gh pr comment 3543 --body x')).toMatch(
			/^Not run: whose change this comment would go on couldn't be told \(the folder the command runs in can't be read from it\)/,
		);
	});

	it.each([
		"bash -c 'gh pr comment 3544 --body x'",
		"timeout 20 gh pr review 3544 --approve",
	])("is refused inside another command's words: %s", async (command) => {
		const { types, stub } = over([3544]);

		const refused = await types(command);

		expect(refused).toMatch(
			/^Not run: this line holds a gh pr (comment|review) inside another command's words/,
		);
		expect(refused).toContain("in a command of its own");
		expect(stub.commands).toEqual([]);
	});
});

describe("a comment whose verb is written another way", () => {
	it.each([
		"gh pr -R Harbour/wharf comment 3561 -b x",
		"gh pr 'comment' 3561 -b x",
		"gh pr \\\ncomment 3561 -b x",
	])("is refused as the plain one is: %s", async (command) => {
		const { types, refusals } = over([3561]);

		expect(await types(command)).toMatch(
			/^Not run: morgan wrote Harbour\/wharf#3561, and no comment is posted on a change the person did not write/,
		);
		expect(refusals).toEqual([{ guard: "review-say", kind: "refused" }]);
	});
});

describe("a comment said as an issue's", () => {
	/** The host saying a number is no pull request. */
	const AN_ISSUE = {
		code: 1,
		stderr:
			"GraphQL: Could not resolve to a PullRequest with the number of 3572. (repository.pullRequest)",
	};

	it.each([
		["its number", "gh issue comment 3571 --body 'Two things.'"],
		[
			"its page",
			`gh issue comment ${link(3571).replace("/pull/", "/issues/")} -b x`,
		],
	])(
		"is refused where it goes on another's pull request, named by %s",
		async (_by, command) => {
			const { types, refusals, stub } = over([3571], {
				"pr view": { stdout: `${link(3571)}\n` },
			});

			expect(await types(command)).toMatch(
				/^Not run: morgan wrote Harbour\/wharf#3571, and no comment is posted on a change the person did not write/,
			);
			expect(refusals).toEqual([{ guard: "review-say", kind: "refused" }]);
			expect(stub.commands.map((one) => one.join(" "))).toContainEqual(
				expect.stringMatching(/^gh pr view 3571 /),
			);
		},
	);

	it("runs where its number is an issue and no pull request", async () => {
		const { types, refusals } = over([], { "pr view": AN_ISSUE });

		expect(await types("gh issue comment 3572 --body x")).toBeUndefined();
		expect(refusals).toEqual([]);
	});

	it("runs on the person's own pull request", async () => {
		const { types } = over([3573], {
			...AS_MORGAN,
			"pr view": { stdout: `${link(3573)}\n` },
		});

		expect(await types("gh issue comment 3573 --body x")).toBeUndefined();
	});

	it("is refused where the host doesn't say which it is", async () => {
		const { types } = over([], {
			"pr view": { code: 1, stderr: "HTTP 502: Bad Gateway" },
		});

		const refused = await types("gh issue comment 3574 --body x");

		expect(refused).toMatch(
			/^Not run: whose change this comment would go on couldn't be told \(the host didn't say whether 3574 is a pull request or an issue: HTTP 502: Bad Gateway\)/,
		);
		expect(refused).toContain(
			"A comment on an issue that is no pull request is not held: run it again once the host answers.",
		);
	});
});

describe("a close typed in the shell that carries a comment", () => {
	it("is refused on a change the person did not write, with the tool that closes as the way", async () => {
		const { types, refusals } = over([3581]);

		const refused = await types("gh pr close 3581 --comment 'Not this way.'");

		expect(refused).toMatch(
			/^Not run: morgan wrote Harbour\/wharf#3581, and no comment is posted on a change the person did not write, a close's among them/,
		);
		expect(refused).toContain("review_offer close");
		expect(refused).toContain("nothing here waits on the person");
		expect(refusals).toEqual([{ guard: "review-offer", kind: "refused" }]);
	});

	it("runs on the person's own change", async () => {
		const { types } = over([3582], AS_MORGAN);

		expect(
			await types("gh pr close 3582 -c 'Folded into another.'"),
		).toBeUndefined();
	});

	it("runs with no comment, and whose the change is, is not asked", async () => {
		const { types, stub } = over([3583]);

		expect(await types("gh pr close 3583 --delete-branch")).toBeUndefined();
		expect(stub.commands).toEqual([]);
	});
});

describe("a reopening typed in the shell that carries a comment", () => {
	it("is refused on a change the person did not write, with the tool that reopens as the way", async () => {
		const { types, refusals } = over([3585]);

		const refused = await types("gh pr reopen 3585 --comment 'Once more.'");

		expect(refused).toMatch(
			/^Not run: morgan wrote Harbour\/wharf#3585, and no comment is posted on a change the person did not write, a reopening's among them/,
		);
		expect(refused).toContain("review_offer reopen");
		expect(refused).toContain("nothing here waits on the person");
		expect(refusals).toEqual([{ guard: "review-offer", kind: "refused" }]);
	});

	it("runs on the person's own change", async () => {
		const { types } = over([3586], AS_MORGAN);

		expect(await types("gh pr reopen 3586 -c 'Once more.'")).toBeUndefined();
	});

	it("runs with no comment, and whose the change is, is not asked", async () => {
		const { types, stub } = over([3587]);

		expect(await types("gh pr reopen 3587")).toBeUndefined();
		expect(stub.commands).toEqual([]);
	});
});

describe("an edit typed in the shell", () => {
	it.each([
		"gh pr edit 3591 --body 'Another account of it.'",
		"gh pr edit 3591 --title 'A title' -F body.md",
		"gh pr edit 3591 --title 'A title'",
		"gh pr edit 3591 --add-label bug",
		"gh pr edit 3591 --add-reviewer joel --base main",
	])(
		"is refused on a change the person did not write, with the tool that edits as the way: %s",
		async (command) => {
			const { types, refusals } = over([3591]);

			const refused = await types(command);

			expect(refused).toMatch(
				/^Not run: morgan wrote Harbour\/wharf#3591, and a change the person did not write is not edited from the shell/,
			);
			expect(refused).toContain("review_offer edit");
			expect(refused).toContain("review_offer reviewers");
			expect(refused).toContain("nothing here waits on the person");
			expect(refusals).toEqual([{ guard: "review-offer", kind: "refused" }]);
		},
	);

	it("runs on the person's own change", async () => {
		const { types } = over([3592], AS_MORGAN);

		expect(
			await types("gh pr edit 3592 --body 'Mine to say.'"),
		).toBeUndefined();
	});

	it("runs on the person's own change whatever it edits", async () => {
		const { types } = over([3593], AS_MORGAN);

		expect(await types("gh pr edit 3593 --add-label bug")).toBeUndefined();
	});
});

describe("a line that posts nothing", () => {
	it.each([
		"gh pr view 3551 --json comments",
		"grep -n 'gh pr review' notes.md",
		"echo 'walk whether gh pr comment is guarded' >> notes.md",
		"GH_HOST=git.example.com gh pr comment 3551 --body x",
		"gh issue list",
	])("runs, and nothing is asked of any host: %s", async (command) => {
		const { types, stub, refusals } = over([3551]);

		expect(await types(command)).toBeUndefined();
		expect(stub.commands).toEqual([]);
		expect(refusals).toEqual([]);
	});

	it("is none of this guard's where it is no bash command", async () => {
		const { stub } = over([3552]);

		expect(
			await stub.lifecycle.get("tool_call")?.(
				{
					type: "tool_call",
					toolName: "read",
					toolCallId: "x",
					input: { path: "gh pr comment" },
				},
				WINDOW,
			),
		).toBeUndefined();
	});
});
