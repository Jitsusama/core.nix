/**
 * A comment or a review typed in the shell, on a change the person
 * did not write.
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
 * (lib/core/github-cli/posts.ts), and whose its change is, is asked
 * of the change's host as the tools ask it. On the person's own it
 * runs as it always did. On another's, or one that can't be told
 * from theirs, it is refused whatever a guard's mode, and the refusal
 * names the review tools as the way. A comment that is the merge's
 * command alone is not held here, nor a command that names a host
 * other than github.com for itself, which the review tools don't
 * reach through `gh`. One inside another command's words, as a
 * shell's `-c` line, is refused for what can't be read of it.
 *
 * Still open, and said here so nobody takes it for held: a raw
 * `gh api` call that posts a comment or a review, and any other
 * program that reaches a host.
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

/** What a post is called in a refusal. */
const CALLED = { comment: "comment", review: "review" } as const;

/** The guard each post is counted under: that of the tool that would have posted it. */
const GUARD = {
	comment: GUARDS.reviewSay.name,
	review: GUARDS.reviewPublish.name,
} as const;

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

/** Why `post` may not run, or nothing where its change is the person's own. */
async function refusalOf(
	pi: ExtensionAPI,
	post: ShellPost,
	command: string,
	cwd: string,
): Promise<{ label: string; why: string } | undefined> {
	const what = CALLED[post.kind];
	const way =
		post.kind === "comment" ? COMMENT_AS_A_REVIEW : REVIEW_BY_THE_TOOLS;
	const untold = (why: string, unread: readonly string[] = []) => ({
		label: post.change ?? "a change",
		why: [
			`Not run: whose change this ${what} would go on couldn't be told (${why}), and one typed in the shell goes only on a change known to be the person's own.`,
			...unread,
			ON_THEIR_OWN,
			`Of another's change: ${way}`,
		].join(" "),
	});
	try {
		const where = effectiveCwd(tokenize(command), cwd, post.at);
		const folder = "dir" in where ? where.dir : undefined;
		const { engine } = await reviewEngine(pi);
		const bound = await engine.resolve(
			await referenceOf(post, folder),
			folder ?? cwd,
		);
		const whose = await whoseChange(bound);
		if (whose.own) return undefined;
		if (whose.untold !== undefined) return untold(whose.untold, whose.unread);
		const label =
			bound.target.kind === "change" ? bound.target.change.label : "a change";
		const rule =
			post.kind === "comment"
				? "no comment is posted on a change the person did not write: what a session of theirs says of another's change goes as a review"
				: "a review of a change the person did not write is posted by the review tools alone";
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
		guard: GUARD[kind],
		kind: "refused",
		title: `Post on ${label} in the person's name, typed in the shell`,
		body: why,
	});
	return { block: true, reason: why };
}

/**
 * Refuse a `gh pr comment` or `gh pr review` typed as a bash command
 * on a change that is not known to be the person's own, before it
 * runs. No guard's mode lets one by, as none lets a tool's post by
 * (posting.ts).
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
				`Not run: this line holds a gh pr ${kind} inside another command's words, as a shell's -c line or what a wrapper runs, where the change it names can't be read, and one typed in the shell goes only on a change known to be the person's own. ${ON_THEIR_OWN} Of another's change: ${kind === "comment" ? COMMENT_AS_A_REVIEW : REVIEW_BY_THE_TOOLS}`,
			);
		},
	);
}
