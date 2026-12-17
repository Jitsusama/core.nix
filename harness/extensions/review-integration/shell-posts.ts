/**
 * Words put on a change from the shell, on a change the person did
 * not write: a comment, a review, a close's or a reopening's
 * comment, or an edit of any part of it.
 *
 * Nothing is posted in the person's name on anyone else's change but
 * through the review tools, which ask whose the change is and who is
 * behind the session, refuse a comment under another's change, and
 * write down what goes (posting.ts). The shell was a road round all
 * of it: `gh pr comment` and `gh pr review` went up on any author's
 * change, held by nothing. In the seven days to 16 December no
 * session on the machine this was written on took that road, among
 * 122,746 commands in 140 logs, so this closes it before one does
 * rather than after.
 *
 * So each such command is read before it runs
 * (lib/core/github-cli/posts.ts), and with it the other `gh`
 * commands that act on a change in the person's name: a comment said
 * as an issue's, a close or a reopening that carries a comment, and
 * any edit, since a change another put up stays its writer's to
 * title, label and describe. Whose its change is, is asked of the
 * change's host as the tools ask it. On the person's own it
 * runs as it always did. On another's, or one that can't be told
 * from theirs, it is refused whatever a guard's mode, and the refusal
 * names the review tools as the way. A comment that is the merge's
 * command alone is not held here, nor a command that names a host
 * other than github.com for itself, which the review tools don't
 * reach through `gh`. A comment said as an issue's runs where the
 * host says its number is an issue and no pull request, and is
 * refused where the host doesn't say which. A comment or review
 * inside another command's words, as a shell's `-c` line, is refused
 * for what can't be read of it.
 *
 * A guard on a shell narrows a road and walls none. Still open, and
 * said here so nobody takes it for held: a raw `gh api` call that
 * posts, any other program that reaches a host, what `xargs` runs, a
 * verb that comes from a variable or an alias, a close's comment or
 * an edit inside another command's words, and a `gh issue close` or
 * `gh issue edit` on a pull request's number, which nobody has
 * walked. What posts in
 * the person's name through the review tools is held by their own
 * gate, whatever the shell lets by.
 */

import {
	type ExtensionAPI,
	isToolCallEventType,
	type ToolCallEventResult,
} from "@earendil-works/pi-coding-agent";
import { effectiveCwd } from "../../lib/command/cwd.ts";
import { tokenize } from "../../lib/command/tokenize.ts";
import {
	mayPostByGh,
	postsByGh,
	type ShellPost,
} from "../../lib/core/github-cli/posts.ts";
import { reportGuard } from "../../lib/guardian/report.ts";
import { GUARDS } from "../../lib/internal/guardian/guards.ts";
import { writesInBash } from "../../lib/internal/pineapple/writes.ts";
import { REVIEW_COMMANDS } from "./commands.ts";
import { reviewEngine } from "./engine.ts";
import { whoseChange } from "./posting.ts";
import { messageOf } from "./tools/shared.ts";

/** How long the host is given to say which change a command means. */
const NAMED_MS = 20_000;

/** The most of a failure's words a refusal passes on. */
const WHY_MOST = 200;

/** The way a comment refused here goes instead, and that nobody is waited on. */
const COMMENT_AS_A_REVIEW =
	"Put the words in a review with review_draft (action verdict with verdict comment and the words as its body; a remark on a line is action finding), then plan and publish it. An answer in a thread that is there is review_say reply. Nothing was sent, and nothing here waits on the person.";

/** The way a review refused here goes instead. */
const REVIEW_BY_THE_TOOLS =
	"Draft it with review_draft (action verdict for its verdict and body, action finding for a remark on a line), then plan and publish it: the review tools post it where the person is behind this session or lists its author, and write it down for them, which a review typed here does not. Nothing was sent, and nothing here waits on the person.";

/** The way either goes on a change that is the person's own after all. */
const ON_THEIR_OWN =
	"Where the change is the person's own, say a comment with review_say (action comment) or name the change by its page, as https://github.com/OWNER/REPO/pull/NUMBER, in a command of its own.";

/** The way a close, a reopening or an edit goes on a change that is the person's own after all. */
const BY_ITS_PAGE =
	"Where the change is the person's own, name it by its page, as https://github.com/OWNER/REPO/pull/NUMBER, in a command of its own.";

/** That an issue's comment runs once the host says its number is an issue's. */
const AN_ISSUE_RUNS =
	"A comment on an issue that is no pull request is not held: run it again once the host answers.";

/** The host saying a number is no pull request's. */
const NO_PULL_REQUEST = /Could not resolve to a PullRequest/i;

/**
 * What each post is called in a refusal, the guard it is counted
 * under (that of the tool that would have carried it), the rule that
 * refuses it on another's change, the way it goes instead, and the
 * way it goes on a change that is the person's own after all.
 */
const SAID: Record<
	ShellPost["kind"],
	{ called: string; guard: string; rule: string; way: string; own: string }
> = {
	comment: {
		called: "comment",
		guard: GUARDS.reviewSay.name,
		rule: "no comment is posted on a change the person did not write: what a session of theirs says of another's change goes as a review",
		way: COMMENT_AS_A_REVIEW,
		own: ON_THEIR_OWN,
	},
	review: {
		called: "review",
		guard: GUARDS.reviewPublish.name,
		rule: "a review of a change the person did not write is posted by the review tools alone",
		way: REVIEW_BY_THE_TOOLS,
		own: ON_THEIR_OWN,
	},
	close: {
		called: "close's comment",
		guard: GUARDS.reviewOffer.name,
		rule: "no comment is posted on a change the person did not write, a close's among them",
		way: "Close it with review_offer close, which acts on another's change only at the person's word and carries the comment then. Nothing was sent, and nothing here waits on the person.",
		own: BY_ITS_PAGE,
	},
	reopen: {
		called: "reopening's comment",
		guard: GUARDS.reviewOffer.name,
		rule: "no comment is posted on a change the person did not write, a reopening's among them",
		way: "Reopen it with review_offer reopen, which acts on another's change only at the person's word, and put the words in a review. Nothing was sent, and nothing here waits on the person.",
		own: BY_ITS_PAGE,
	},
	edit: {
		called: "edit",
		guard: GUARDS.reviewOffer.name,
		rule: "a change the person did not write is not edited from the shell, its title, labels and reviewers no more than its description",
		way: "Edit its title, description, base, labels or assignees with review_offer edit, and ask its reviewers with review_offer reviewers: each acts on another's change only at the person's word. Nothing was sent, and nothing here waits on the person.",
		own: BY_ITS_PAGE,
	},
};

/** One line of a failure's words, cut to what a refusal carries. */
function brief(error: unknown): string {
	return messageOf(error).replace(/\s+/g, " ").trim().slice(0, WHY_MOST);
}

/** A repository as `--repo` names it, less a host before its owner. */
function ownerAndName(repo: string): string {
	const parts = repo.split("/");
	return parts.length === 3 ? parts.slice(1).join("/") : repo;
}

/**
 * The reference the review tools read `post`'s change by: its page,
 * its number in the repository the command names, or its number in
 * the checkout at `folder`. A branch, or no name at all, is asked of
 * the host from `folder`, as `gh` itself would read it.
 */
async function referenceOf(
	post: ShellPost,
	folder: string | undefined,
): Promise<string> {
	const { change, repo } = post;
	const number = /^#?(\d+)$/.exec(change ?? "")?.[1];
	if (change !== undefined && /^https?:\/\//.test(change)) return change;
	if (number !== undefined && repo !== undefined) {
		return `${ownerAndName(repo)}#${number}`;
	}
	if (folder === undefined) {
		throw new Error("the folder the command runs in can't be read from it");
	}
	if (number !== undefined) return number;
	const asked = await REVIEW_COMMANDS.exec(
		"gh",
		[
			"pr",
			"view",
			...(change === undefined ? [] : [change]),
			...(repo === undefined ? [] : ["--repo", repo]),
			"--json",
			"url",
			"--jq",
			".url",
		],
		{ cwd: folder, timeout: NAMED_MS },
	);
	const page = asked.stdout.trim();
	if (asked.code !== 0 || page === "") {
		throw new Error(
			asked.stderr.trim() || "the host named no pull request for it",
		);
	}
	return page;
}

/**
 * The page of the pull request a comment said as an issue's would go
 * on, or nothing where its number is an issue's and no change. `gh`
 * takes an issue by its number or its page alone, and the host is
 * asked which the number is, from `folder` where the command names
 * no repository.
 */
async function pullOfAnIssue(
	post: ShellPost,
	folder: string | undefined,
	cwd: string,
): Promise<string | undefined> {
	const page = /^https?:\/\/[^/]+\/([^/]+\/[^/]+)\/(?:issues|pull)\/(\d+)/.exec(
		post.change ?? "",
	);
	const number = page?.[2] ?? /^#?(\d+)$/.exec(post.change ?? "")?.[1];
	const repo = page?.[1] ?? post.repo;
	if (number === undefined) return undefined;
	if (repo === undefined && folder === undefined) {
		throw new Error("the folder the command runs in can't be read from it");
	}
	const asked = await REVIEW_COMMANDS.exec(
		"gh",
		[
			"pr",
			"view",
			number,
			...(repo === undefined ? [] : ["--repo", repo]),
			"--json",
			"url",
			"--jq",
			".url",
		],
		{ cwd: folder ?? cwd, timeout: NAMED_MS },
	);
	const said = asked.stdout.trim();
	if (asked.code === 0 && said !== "") return said;
	if (NO_PULL_REQUEST.test(asked.stderr)) return undefined;
	throw new Error(
		`the host didn't say whether ${number} is a pull request or an issue: ${asked.stderr.trim() || "it answered nothing"}`,
	);
}

/** Why `post` may not run, or nothing where its change is the person's own. */
async function refusalOf(
	pi: ExtensionAPI,
	post: ShellPost,
	command: string,
	cwd: string,
): Promise<{ label: string; why: string } | undefined> {
	const { called, rule, way, own } = SAID[post.kind];
	const untold = (why: string, unread: readonly string[] = []) => ({
		label: post.change ?? "a change",
		why: [
			`Not run: whose change this ${called} would go on couldn't be told (${why}), and one typed in the shell goes only on a change known to be the person's own.`,
			...unread,
			...(post.issue ? [AN_ISSUE_RUNS] : []),
			own,
			`Of another's change: ${way}`,
		].join(" "),
	});
	try {
		const where = effectiveCwd(tokenize(command), cwd, post.at);
		const folder = "dir" in where ? where.dir : undefined;
		const { engine } = await reviewEngine(pi);
		const reference = post.issue
			? await pullOfAnIssue(post, folder, cwd)
			: await referenceOf(post, folder);
		// An issue that is no pull request is no change, and nobody's.
		if (reference === undefined) return undefined;
		const bound = await engine.resolve(reference, folder ?? cwd);
		const whose = await whoseChange(bound);
		if (whose.own) return undefined;
		if (whose.untold !== undefined) return untold(whose.untold, whose.unread);
		const label =
			bound.target.kind === "change" ? bound.target.change.label : "a change";
		return {
			label,
			why: [
				`Not run: ${whose.author} wrote ${label}, and ${rule}.`,
				...whose.unread,
				way,
			].join(" "),
		};
	} catch (error) {
		return untold(brief(error));
	}
}

/** Refuse `command` for `why`, counted under the guard of `kind`'s tool. */
function refused(
	kind: ShellPost["kind"],
	label: string,
	why: string,
): ToolCallEventResult {
	reportGuard({
		guard: SAID[kind].guard,
		kind: "refused",
		title: `Post on ${label} in the person's name, typed in the shell`,
		body: why,
	});
	return { block: true, reason: why };
}

/**
 * Refuse a `gh` command typed in bash that would put words on a
 * change that is not known to be the person's own, or edit one,
 * before it runs. No guard's mode lets one by, as none lets a tool's
 * post by (posting.ts).
 */
export function refuseShellPosts(pi: ExtensionAPI): void {
	pi.on(
		"tool_call",
		async (event, ctx): Promise<ToolCallEventResult | undefined> => {
			if (!isToolCallEventType("bash", event)) return undefined;
			const command = event.input.command;
			// Whose a change is, is asked only of a line that could post.
			if (!mayPostByGh(command)) return undefined;
			const { posts, read } = postsByGh(command);
			for (const post of posts) {
				const no = await refusalOf(pi, post, command, ctx.cwd);
				if (no) return refused(post.kind, no.label, no.why);
			}
			// The stops' reader goes deeper than a line's own commands: what
			// it finds past them names a change nothing here can read.
			const deeper = writesInBash(command, ctx.cwd).filter(
				(write) =>
					write.action === "gh pr comment" || write.action === "gh pr review",
			);
			if (deeper.length <= read) return undefined;
			const kind = deeper.some((write) => write.action === "gh pr comment")
				? "comment"
				: "review";
			return refused(
				kind,
				"a change",
				`Not run: this line holds a gh pr ${kind} inside another command's words, as a shell's -c line or what a wrapper runs, where the change it names can't be read, and one typed in the shell goes only on a change known to be the person's own. ${ON_THEIR_OWN} Of another's change: ${SAID[kind].way}`,
			);
		},
	);
}
