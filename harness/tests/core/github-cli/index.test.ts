import { describe, expect, it } from "vitest";
import {
	checkGithubCli,
	detectDeleteBranchOnMerge,
	detectInlineBody,
	detectMergeOutsideReview,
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
