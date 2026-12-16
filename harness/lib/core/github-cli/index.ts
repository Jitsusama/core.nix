/**
 * Detects gh pr/issue commands that violate the
 * github-cli-convention skill's formatting rules.
 *
 * The convention asks for heredoc syntax (--body-file -) with a
 * quoted delimiter for an inline body. A body in a file and labels
 * on a create were refused too until 8 December 2026: neither
 * refusal gave the person anything, so both go up as written.
 */

import { findFlag } from "../../command/flags.ts";
import { tokenize } from "../../command/tokenize.ts";
import type { SimpleCommand } from "../../command/types.ts";
import {
	hasUnquotedHeredoc,
	stripHeredocBodies,
	stripShellData,
} from "../../shell/parse.ts";
import { GH_BODY_SPEC } from "./command-spec.ts";

export {
	type BodyFileReader,
	readBodyFile,
} from "./body-file.ts";
export { GH_BODY_SPEC } from "./command-spec.ts";

/**
 * The form every one of these blocks is asking for, written out.
 *
 * Here rather than in the skill it came from, because a block that names a rule and
 * sends the reader elsewhere for the fix is only actionable while the elsewhere is
 * loaded. Four of these messages used to end with "read the github-cli-convention
 * skill for the heredoc pattern", which is a redirect to a document the reader may
 * not have and cannot be sure of. The pattern is three lines. It fits here.
 */
const REQUIRED_FORM =
	"The required form is:\n\n" +
	"gh pr create --draft --title '...' --body-file - <<'EOF'\n" +
	"### \u{1F4A1} TL;DR\n...\nEOF\n\n" +
	"A quoted delimiter, and nothing piped or wrapped " +
	"around the command. A pull request goes up as a draft from the shell; " +
	"review_offer puts it in front of people once our own council has read it.";

/** Matches gh pr or issue create/edit commands. */
const GH_ENTITY_COMMAND = /\bgh\s+(?:pr|issue)\s+(?:create|edit)\b/;

/** Matches --body-file - (stdin). */
const BODY_FILE_STDIN = /--body-file\s+-(?:\s|$)/;

/** Matches a heredoc operator. */
const HEREDOC = /<<-?\s*['"]?\w/;

/**
 * Check whether a gh command uses --body instead of
 * --body-file with heredoc. Returns a block reason or
 * null if the command is fine.
 */
export function detectInlineBody(command: string): string | null {
	const gh = findGhEntityCommand(command);
	if (!gh) return null;
	// The body-file heredoc form is the correct one; only an inline
	// body (--body or its short -b) is the violation.
	if (gh.heredoc) return null;
	if (findFlag(gh, GH_BODY_SPEC, "body-file")) return null;
	if (!findFlag(gh, GH_BODY_SPEC, "body")) return null;

	return (
		"Blocked: gh pr/issue command uses an inline body (--body or " +
		"-b) instead of --body-file with a heredoc. An inline body has " +
		`quoting issues with markdown content.\n\n${REQUIRED_FORM}`
	);
}

/**
 * Refuse `gh pr merge --delete-branch`.
 *
 * The flag deletes the branch through a separate API call, and GitHub auto-closes
 * every open PR that used it as a base. Those cannot be reopened, so a stacked PR
 * merged this way destroys the rest of the stack with no way back. The flag saves one
 * command and the failure is unrecoverable, which is the trade a gate exists for.
 *
 * Blocked whether or not anything is stacked on it, because the interceptor cannot
 * know that from the command, and the safe sequence costs one extra call. This rule
 * used to live in a skill, where it was correct and unenforced.
 */
export function detectDeleteBranchOnMerge(command: string): string | null {
	if (!/\bgh\s+pr\s+merge\b/.test(command)) return null;
	if (!/(?:--delete-branch|(?<![\w-])-d(?![\w-]))/.test(command)) return null;

	return (
		"Blocked: --delete-branch on a merge deletes the branch through a " +
		"separate API call, and GitHub permanently closes every open PR that " +
		"used it as a base. Closed that way, they cannot be reopened.\n\n" +
		"Merge without it, then delete the branch once you have confirmed " +
		"nothing is based on it:\n\n" +
		"gh pr merge <number> --merge\n" +
		"gh pr list --base <branch>   # empty means nothing depends on it\n" +
		"git push origin --delete <branch>\n\n" +
		"Prefer `review_offer merge`, which does not offer the flag at all."
	);
}

/** GitHub's own host, the one whose repositories `review_offer` reaches. */
const GITHUB_HOST = "github.com";

/** The GraphQL mutations that merge a pull request, or have it merged later. */
const MERGING_MUTATION =
	/\b(?:mergePullRequest|enablePullRequestAutoMerge|enqueuePullRequest)\b/;

/** The REST path that merges a pull request. */
const MERGE_PATH = /(?:^|\/)pulls\/\d+\/merge(?:$|[?#])/;

/** Whether `words`, a `gh api` call's, ask for a PUT, which the merge path takes. */
function puts(words: readonly string[]): boolean {
	return words.some(
		(word, at) =>
			/^(?:-X|--method=)PUT$/i.test(word) ||
			(/^(?:-X|--method)$/.test(word) && /^PUT$/i.test(words[at + 1] ?? "")),
	);
}

/**
 * Whether a `gh` command merges a pull request or has it merged: `gh pr
 * merge`, auto-merge included, though not the flag that turns that off,
 * and `gh api` on a pull's merge path or with a mutation that merges.
 */
function mergesByGh(gh: SimpleCommand): boolean {
	const words = gh.argv.map((word) => word.text);
	if (words[1] === "pr" && words[2] === "merge") {
		return !words.includes("--disable-auto");
	}
	if (words[1] !== "api") return false;
	const asked = words.slice(2);
	if (asked.some((word) => MERGING_MUTATION.test(word))) return true;
	return asked.some((word) => MERGE_PATH.test(word)) && puts(asked);
}

/**
 * The hosts a `gh` command names for itself, those among its words
 * first: `--hostname`; a `--repo` written as HOST/OWNER/REPO; and a
 * URL. Last, the one `GH_HOST` sets, on the command or else in `env`,
 * which `gh` goes by only where its words name none.
 */
function hostsNamed(
	gh: SimpleCommand,
	env: { readonly GH_HOST?: string | undefined },
): { readonly worded: string[]; readonly set: string | undefined } {
	const words = gh.argv.map((word) => word.text);
	const set = gh.assignments
		.map((word) => /^GH_HOST=(.*)$/.exec(word.text)?.[1])
		.find((host) => host !== undefined);
	const hosts: (string | undefined)[] = [];
	words.forEach((word, at) => {
		const valued = /^(--hostname|--repo|-R)(?:=(.*))?$/.exec(word);
		if (valued) {
			const value = valued[2] ?? words[at + 1] ?? "";
			const parts = value.split("/");
			if (valued[1] === "--hostname") hosts.push(value);
			else if (parts.length === 3) hosts.push(parts[0]);
		}
		hosts.push(/^https?:\/\/(?:[^@/]+@)?([^/:]+)/.exec(word)?.[1]);
	});
	return {
		worded: hosts.filter((host): host is string => !!host),
		set: (set ?? env.GH_HOST) || undefined,
	};
}

/**
 * Whether a `gh` command reaches a host other than github.com. Its
 * words say first, as they do to `gh`: one that names github.com
 * among them reaches it whatever `GH_HOST` says, so a merge there
 * isn't let through for naming another host beside it.
 */
function reachesAnotherHost(
	gh: SimpleCommand,
	env: { readonly GH_HOST?: string | undefined },
): boolean {
	const { worded, set } = hostsNamed(gh, env);
	if (worded.includes(GITHUB_HOST)) return false;
	if (worded.length > 0) return true;
	return set !== undefined && set !== GITHUB_HOST;
}

/**
 * Refuse a merge typed in the shell where `review_offer merge` reaches
 * the repository.
 *
 * A session merges its own change without asking, and its person is
 * told after, by the landing `review_offer merge` says: what changed
 * for them and what undoes it. A `gh pr merge` here says no landing,
 * and passes the repository's merge gate and the head guard besides,
 * so the rule held on one road only. A fenced command is already
 * refused this where it reaches GitHub, in the words this opens
 * with.
 *
 * Only on github.com, which is every repository `review_offer`
 * reaches through `gh`: a command that names another host for itself
 * goes through, so no session is left with a finished change and no
 * way to land it. `env` is where `GH_HOST` is read when the command
 * sets none.
 */
export function detectMergeOutsideReview(
	command: string,
	env: { readonly GH_HOST?: string | undefined } = process.env,
): string | null {
	const merging = tokenize(command).commands.find(
		(one) => one.argv[0]?.text === "gh" && mergesByGh(one),
	);
	if (!merging) return null;
	if (reachesAnotherHost(merging, env)) return null;

	return (
		"Blocked: merge with review_offer merge. It holds the merge to the " +
		"head you name and to the repository's own merge gate, and says the " +
		"landing with what changes for the person and what undoes it. A " +
		"merge typed here does none of that, so they would never hear of " +
		"it.\n\n" +
		"Call review_offer with action merge, the change, expectedHead as " +
		"the full head, and person as one sentence of what changes for " +
		"them.\n\n" +
		"A repository on a host other than github.com, which review_offer " +
		"doesn't reach, merges here: name the host on the command itself, " +
		"as GH_HOST=HOST before gh, or --repo HOST/OWNER/REPO."
	);
}

/** Find a gh pr/issue create or edit command in a bash command. */
function findGhEntityCommand(command: string): SimpleCommand | undefined {
	return tokenize(command).commands.find(
		(c) =>
			c.argv[0]?.text === "gh" &&
			(c.argv[1]?.text === "pr" || c.argv[1]?.text === "issue") &&
			(c.argv[2]?.text === "create" || c.argv[2]?.text === "edit"),
	);
}

/**
 * Check whether a gh command uses --body-file - but has no
 * heredoc to feed it. Without a heredoc, the command hangs
 * waiting for stdin.
 *
 * Takes both the stripped command (for gh scoping and
 * --body-file detection) and the original (for heredoc
 * presence, since stripping removes the operator).
 */
export function detectMissingHeredoc(
	stripped: string,
	original: string,
): string | null {
	if (!GH_ENTITY_COMMAND.test(stripped)) return null;
	if (!BODY_FILE_STDIN.test(stripped)) return null;
	if (HEREDOC.test(original)) return null;

	return (
		"Blocked: --body-file - has no heredoc to provide the " +
		"body content. The command will hang waiting for stdin.\n\n" +
		`Add a heredoc after the command.\n\n${REQUIRED_FORM}`
	);
}

/**
 * Check whether a gh command uses a heredoc with an unquoted
 * delimiter. Unquoted delimiters allow shell variable expansion
 * (`$variable`, backticks, `$(command)`) which corrupts body
 * content.
 *
 * Takes both the stripped command (for gh scoping) and the
 * original (for heredoc operator validation, which stripping
 * would remove).
 */
export function detectUnsafeHeredoc(
	stripped: string,
	original: string,
): string | null {
	if (!GH_ENTITY_COMMAND.test(stripped)) return null;
	if (!hasUnquotedHeredoc(original)) return null;

	return (
		"Blocked: heredoc uses an unquoted delimiter (e.g. " +
		"`<<EOF`), which allows shell variable expansion. " +
		"Use a quoted delimiter (`<<'EOF'`) to prevent " +
		"`$variable` and backtick expansion from corrupting " +
		`the body content.\n\n${REQUIRED_FORM}`
	);
}

/**
 * Run every github-cli check against a raw bash command. Returns
 * the first violation's block reason, or null if the command is
 * fine. The one entry point an adapter needs; the individual
 * `detect*` functions stay exported for adapters that want finer
 * control.
 */
export function checkGithubCli(command: string): string | null {
	const stripped = stripShellData(stripHeredocBodies(command));
	return (
		detectInlineBody(command) ??
		detectMergeOutsideReview(command) ??
		detectDeleteBranchOnMerge(stripped) ??
		detectMissingHeredoc(stripped, command) ??
		detectUnsafeHeredoc(stripped, command) ??
		null
	);
}

/** Detect whether a bash command contains a specific gh subcommand. */
export function isGhCommand(command: string, subcommand: string): boolean {
	const re = new RegExp(`\\bgh\\s+${subcommand}\\s+(create|edit)\\b`);
	return re.test(command);
}
