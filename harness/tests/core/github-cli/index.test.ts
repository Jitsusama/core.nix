import { describe, expect, it } from "vitest";
import {
	baseMovedUnder,
	checkGithubCli,
	detectDeleteBranchOnMerge,
	detectInlineBody,
	detectMergeOutsideReview,
	type FaultedMerge,
	faultRoadCommand,
	hostRefused,
	mergeByFaultRoad,
} from "../../../lib/core/github-cli/index.ts";

// A create carrying a label or an assignee was refused, with the
// labels to be added in a second command. On 7 December the person
// said a guard may not turn down work they asked for without saying
// what that gives them, and "file an issue labelled bug and assign it
// to me" is such work: the refusal gave nothing a create with the
// flags does not. The skill still says to add them after by default.
describe("a create carrying labels, an assignee, a project or a milestone", () => {
	const body = "--body-file - <<'EOF'\nbody\nEOF";

	it.each([
		`gh issue create --title 'x' --label bug --assignee @me ${body}`,
		`gh pr create --draft --title 'X' --label ci --milestone v2 ${body}`,
		`gh issue create --title 'x' --project Roadmap ${body}`,
	])("goes up as written: %s", (command) => {
		expect(checkGithubCli(command)).toBeNull();
	});

	it("goes up with its body in a file, which has none of a heredoc's quoting risk", () => {
		expect(
			checkGithubCli("gh pr create --draft --title 'X' --body-file docs/pr.md"),
		).toBeNull();
	});

	it("is still held to the body's form", () => {
		expect(
			checkGithubCli("gh issue create --title 'x' --label bug --body 'y'"),
		).toMatch(/^Blocked: gh pr\/issue command uses an inline body/);
	});
});

describe("a body fed by a heredoc with an unquoted delimiter", () => {
	it("is refused with the delimiter that mends it, then the form to retry", () => {
		const refused = checkGithubCli(
			"gh pr create --draft --title 'X' --body-file - <<EOF\nbody\nEOF",
		);

		expect(refused).toMatch(/^Blocked: heredoc uses an unquoted delimiter/);
		expect(refused).toContain(
			"from corrupting the body content.\n\nThe required form is:",
		);
	});
});

describe("detectInlineBody", () => {
	it("blocks an inline --body", () => {
		expect(detectInlineBody('gh pr create --body "x"')).not.toBeNull();
	});

	it("blocks the short -b form", () => {
		expect(detectInlineBody('gh pr create -b "x"')).not.toBeNull();
	});

	it("allows the body-file heredoc form", () => {
		expect(
			detectInlineBody("gh pr create --body-file - <<'EOF'\nx\nEOF"),
		).toBeNull();
	});

	it("ignores a command that is not gh pr/issue", () => {
		expect(detectInlineBody('git commit -m "x"')).toBeNull();
	});
});

// A session merges its own change without asking, and its person is
// told after by the landing review_offer merge says. A merge typed in
// the shell says none, so he would never hear of it: the one failure
// that would make him take the rule back. A fenced command is already
// refused this where it reaches GitHub.
describe("a merge typed in the shell", () => {
	const noHost = {};

	it.each([
		"gh pr merge 12 --merge",
		"gh pr merge --squash",
		"gh pr merge 12 --auto --merge",
		"cd repo && gh pr merge 12 --rebase",
		"gh api -X PUT repos/o/r/pulls/12/merge -f sha=abc",
		"gh api --method PUT /repos/o/r/pulls/12/merge",
		"gh api --method=put repos/o/r/pulls/12/merge",
		"gh api graphql -f query='mutation { mergePullRequest(input: {pullRequestId: \"PR_1\"}) { clientMutationId } }'",
		"gh api graphql -f query='mutation { enablePullRequestAutoMerge(input: {pullRequestId: \"PR_1\"}) { clientMutationId } }'",
		"gh api graphql -f query='mutation { enqueuePullRequest(input: {pullRequestId: \"PR_1\"}) { clientMutationId } }'",
	])(
		"is sent to review_offer merge, in the fence's own words: %s",
		(command) => {
			const refused = detectMergeOutsideReview(command, noHost) ?? "";

			expect(refused).toContain("Blocked: merge with review_offer merge.");
			expect(refused).toContain("person as one sentence of what changes");
		},
	);

	// review_offer reaches github.com alone through gh, so a merge on
	// another host has no other way to land and stays open.
	it.each([
		["GH_HOST=git.example.com gh pr merge 12 --merge", noHost],
		["gh pr merge 12 --merge --repo git.example.com/o/r", noHost],
		["gh pr merge 12 --merge -R git.example.com/o/r", noHost],
		["gh pr merge https://git.example.com/o/r/pull/12 --merge", noHost],
		[
			"gh api --hostname git.example.com -X PUT repos/o/r/pulls/12/merge",
			noHost,
		],
		["gh pr merge 12 --merge", { GH_HOST: "git.example.com" }],
	] as const)(
		"goes through on a host review_offer doesn't reach: %s",
		(command, env) => {
			expect(detectMergeOutsideReview(command, env)).toBeNull();
		},
	);

	it.each([
		["GH_HOST=github.com gh pr merge 12 --merge", noHost],
		["gh pr merge 12 --merge --repo o/r", noHost],
		["gh pr merge https://github.com/o/r/pull/12 --merge", noHost],
		["gh pr merge 12 --merge", { GH_HOST: "github.com" }],
		// What the command's words name wins over GH_HOST, as it does to gh.
		[
			"GH_HOST=git.example.com gh pr merge https://github.com/o/r/pull/12 --merge",
			noHost,
		],
		[
			"gh pr merge 12 --merge --repo github.com/o/r",
			{ GH_HOST: "git.example.com" },
		],
		[
			"gh api --hostname github.com -X PUT repos/o/r/pulls/12/merge",
			{ GH_HOST: "git.example.com" },
		],
	] as const)(
		"is still refused where the host named is GitHub's own: %s",
		(command, env) => {
			expect(detectMergeOutsideReview(command, env)).not.toBeNull();
		},
	);

	it.each([
		"gh pr merge 12 --disable-auto",
		"gh pr view 12 --json mergeCommit",
		"gh api repos/o/r/pulls/12/merge",
		"gh api repos/o/r/pulls/12",
		"gh pr list --search 'merge'",
		"git merge main",
		"echo 'gh pr merge 12 --merge'",
		"git commit -m 'say why gh pr merge is refused'",
	])("leaves alone what merges nothing: %s", (command) => {
		expect(detectMergeOutsideReview(command, noHost)).toBeNull();
	});

	// Where review_offer merge itself broke, the one merge it was making
	// goes through, so the person types nothing to let it (Joel, 10
	// December: "we can't have things waiting on me that i can't
	// interact with"). Only as the tool's answer writes it: by its
	// page, held to the head the tool's merge was.
	describe("after the tool's merge of that change failed", () => {
		const fault: FaultedMerge = {
			owner: "acme",
			repo: "widgets",
			number: 12,
			head: "b8210c7420448a5390ca3b2d8bc65c5ceab2af0f",
		};
		const page = "https://github.com/acme/widgets/pull/12";
		const held = `--match-head-commit ${fault.head}`;

		it("is written by its page and held to that head", () => {
			expect(faultRoadCommand(fault)).toBe(
				`gh pr merge ${page} --merge ${held}`,
			);
			expect(faultRoadCommand(fault, "squash")).toBe(
				`gh pr merge ${page} --squash ${held}`,
			);
		});

		it.each([
			faultRoadCommand(fault),
			faultRoadCommand(fault, "squash"),
			faultRoadCommand(fault, "rebase"),
			`gh pr merge ${page}/ --match-head-commit=${fault.head} -m`,
			`gh pr merge https://github.com/Acme/Widgets/pull/12 --match-head-commit ${fault.head.toUpperCase()} --merge`,
			`cd repo && ${faultRoadCommand(fault)}`,
		])("goes through as the tool's answer writes it: %s", (command) => {
			expect(mergeByFaultRoad(command, [fault])).toEqual(fault);
			expect(detectMergeOutsideReview(command, noHost, [fault])).toBeNull();
		});

		it.each([
			["by its number", `gh pr merge 12 --merge ${held}`],
			["held to no head", `gh pr merge ${page} --merge`],
			[
				"held to another head",
				`gh pr merge ${page} --merge --match-head-commit ${"0".repeat(40)}`,
			],
			["of another change", faultRoadCommand({ ...fault, number: 13 })],
			["in another repository", faultRoadCommand({ ...fault, repo: "gears" })],
			["past what its host asks", `${faultRoadCommand(fault)} --admin`],
			["left to merge later", `${faultRoadCommand(fault)} --auto`],
			["taking its branch", `${faultRoadCommand(fault)} --delete-branch`],
			["two ways at once", `${faultRoadCommand(fault)} --squash`],
			[
				"beside another merge",
				`${faultRoadCommand(fault)} && gh pr merge 13 --merge`,
			],
			["by the API", "gh api -X PUT repos/acme/widgets/pulls/12/merge"],
		])("is still refused %s, and told the command", (_, command) => {
			expect(mergeByFaultRoad(command, [fault])).toBeUndefined();
			const refused = detectMergeOutsideReview(command, noHost, [fault]);

			expect(refused).toContain("Blocked: merge with review_offer merge.");
			expect(refused).toContain(
				`review_offer merge failed in this session, as a fault and not a refusal, and what it was merging goes through here once, within 5 minutes of that failure, typed exactly so and alone, with --squash or --rebase in place of --merge where the repository takes no merge commit:\n${faultRoadCommand(fault)}\nThe person is then told of it as a merge that told them nothing, so say in the reply that ends the run what it changes for them and that you revert it at their word.`,
			);
		});

		it("is sent back to the tool where the tool's merge failed too long ago", () => {
			const refused = detectMergeOutsideReview(
				faultRoadCommand(fault),
				noHost,
				[],
				[fault],
			);

			expect(refused).toContain("Blocked: merge with review_offer merge.");
			expect(refused).toContain(
				"review_offer merge of that change failed in this session more than 5 minutes ago, too long ago for its merge to go through here: the shell holds a merge to its head and not to the base the tool's gate read, which may have moved since. Call review_offer merge again.",
			);
			expect(refused).not.toContain("goes through here once");
		});

		it("is refused as ever where no merge of the tool's failed", () => {
			const refused = detectMergeOutsideReview(faultRoadCommand(fault), noHost);

			expect(refused).toContain("Blocked: merge with review_offer merge.");
			expect(refused).not.toContain("failed in this session");
		});
	});

	it("is refused by the check every gh command passes", () => {
		expect(checkGithubCli("gh pr merge 12 --merge")).toContain(
			"merge with review_offer merge",
		);
	});
});

describe("detectDeleteBranchOnMerge", () => {
	it("blocks the long flag, because the auto-close it causes is permanent", () => {
		expect(
			detectDeleteBranchOnMerge("gh pr merge 12 --merge --delete-branch"),
		).toMatch(/cannot be reopened/);
	});

	it("blocks the short -d form", () => {
		expect(
			detectDeleteBranchOnMerge("gh pr merge 12 --merge -d"),
		).not.toBeNull();
	});

	it("names the safe sequence rather than only the hazard", () => {
		const reason = detectDeleteBranchOnMerge("gh pr merge 12 -d") ?? "";

		expect(reason).toContain("git push origin --delete");
		expect(reason).toContain("gh pr list --base");
	});

	it("allows a merge that leaves the branch alone", () => {
		expect(detectDeleteBranchOnMerge("gh pr merge 12 --merge")).toBeNull();
	});

	it("does not fire on a flag that merely starts with -d", () => {
		expect(detectDeleteBranchOnMerge("gh pr merge 12 --dry-run")).toBeNull();
	});

	it("ignores deleting a branch outside a merge, which is the fix we ask for", () => {
		expect(
			detectDeleteBranchOnMerge("git push origin --delete feature"),
		).toBeNull();
	});
});

// A merge the tool failed at goes through the shell once, but only
// where the tool failed and not where its host said no. A merge
// queue's no comes by GraphQL with no status, and read as a failure
// it would send most of a queue's refusals round the tool.
describe("whether a failed call's words are its host's own no", () => {
	it.each([
		[
			"a refusal with its status",
			"merging failed: gh: Not mergeable (HTTP 405)",
		],
		["a status with no words", "merging failed: gh: HTTP 404"],
		[
			"a refusal that carries no status, as GraphQL's do",
			'adding to the merge queue failed: gh: Not ready to be queued\n{"errors":[]}',
		],
		["gh's words alone", "gh: Head branch was modified (HTTP 409)"],
	])("takes %s as a no", (_, said) => {
		expect(hostRefused(said), said).toBe(true);
	});

	it.each([
		[
			"the way to the host breaking",
			"merging failed: error connecting to api.github.com",
		],
		["an answer cut short", "merging failed: unexpected end of JSON input"],
		[
			"the host breaking, in words",
			"merging failed: gh: Server Error (HTTP 502)",
		],
		["the host breaking, with a status alone", "merging failed: gh: HTTP 503"],
		["a throw of the tool's own", "GitHub did not say its id"],
		["words that merely end on gh", "the merge went through gh: no"],
	])("takes %s as no answer of the host's", (_, said) => {
		expect(hostRefused(said), said).toBe(false);
	});
});

// 17 December: a merge was refused with these words for a main that
// took another merge as the host merged, and the same merge asked
// again seconds later went through.
describe("whether a failed merge's words say its base moved as it merged", () => {
	it.each([
		[
			"the host's no, after what was being done",
			"merging pull request 7 failed: gh: Base branch was modified. Review and try the merge again. (HTTP 405)",
		],
		[
			"the host's no, with its body after it",
			'merging pull request 7 failed: gh: Base branch was modified. Review and try the merge again. (HTTP 405)\n{"message":"Base branch was modified. Review and try the merge again.","status":"405"}',
		],
		[
			"gh's words alone",
			"gh: Base branch was modified. Review and try the merge again. (HTTP 405)",
		],
	])("takes %s as the base having moved", (_, said) => {
		expect(baseMovedUnder(said), said).toBe(true);
	});

	it.each([
		[
			"a head that moved, which asking again can't cure",
			"merging pull request 7 failed: gh: Head branch was modified. Review and try the merge again. (HTTP 409)",
		],
		[
			"another no with the same status",
			"merging pull request 7 failed: gh: Pull Request is not mergeable (HTTP 405)",
		],
		[
			"the words in what the host sent back, not in gh's own",
			'merging pull request 7 failed: gh: Not Found (HTTP 404)\n{"message":"Base branch was modified"}',
		],
		[
			"the host breaking",
			"merging pull request 7 failed: gh: Server Error (HTTP 502)",
		],
	])("takes %s as no such thing", (_, said) => {
		expect(baseMovedUnder(said), said).toBe(false);
	});
});
