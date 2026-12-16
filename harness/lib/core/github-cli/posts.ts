/**
 * The comments and reviews a bash command would post on a pull
 * request with `gh`, past the review tools.
 *
 * Nothing is posted in the person's name on a change they did not
 * write but as a review they are behind, which the review tools hold
 * (extensions/review-integration/posting.ts). Until 17 December a
 * session's shell was a road round them: `gh pr comment` and `gh pr
 * review` went up on any author's change, held by nothing. This reads
 * a command for the two, and whoever knows the hosts says whose each
 * change is (extensions/review-integration/shell-posts.ts).
 *
 * Read as a merge typed in the shell is read (index.ts): the `gh`
 * commands a line is made of, on github.com, which is every
 * repository the review tools reach through `gh`. One that names
 * another host for itself is none of these. A comment that is the
 * merge's command alone is none either: it says nothing under the
 * change, and stands as it did. A `gh` inside another command's
 * words, as a shell's `-c` line or what `xargs` runs, is not among
 * a line's commands and is not read here, so {@link ShellPosts.read}
 * says how many were: a caller that reads deeper refuses the rest. A
 * raw `gh api` call is not read here at all.
 */

import { tokenize } from "../../command/tokenize.ts";
import type { SimpleCommand } from "../../command/types.ts";
import { unquote } from "../../shell/parse.ts";
import { reachesAnotherHost } from "./index.ts";

/** A comment or a review one `gh` command would post. */
export interface ShellPost {
	readonly kind: "comment" | "review";
	/**
	 * The change as the command names it: its page, its number or its
	 * branch. None where it names none, which is the pull request of
	 * the branch checked out where it runs.
	 */
	readonly change?: string;
	/** The repository `--repo` names, as the command wrote it. */
	readonly repo?: string;
	/** Where in the command it starts, which says the folder it runs in. */
	readonly at: number;
}

/** What a command would post, and how many of its commands were read for it. */
export interface ShellPosts {
	readonly posts: readonly ShellPost[];
	/**
	 * How many `gh pr comment` and `gh pr review` commands the line is
	 * made of, those that post nothing here among them.
	 */
	readonly read: number;
}

/** A long flag of the two that takes a value, with it where it is attached. */
const LONG_VALUED = /^--(body|body-file|repo)(?:=([\s\S]*))?$/;

/** The short flags of the two that take a value, as a cluster holds one. */
const SHORT_VALUED = /[bFR]/;

/** What each valued flag is kept as. */
const KEPT: Record<string, "body" | "repo" | undefined> = {
	body: "body",
	b: "body",
	repo: "repo",
	R: "repo",
};

/** The command that queues a merge, with nothing after it but its options. */
const MERGE_ALONE = /^\s*\/merge(?:[ \t]+-\S+)*\s*$/i;

/** `gh pr comment` or `gh pr review`, wherever a line says one. */
const SAYS_A_POST = /(?<![\w-])gh\s+pr\s+(?:comment|review)(?![\w-])/;

/**
 * Whether `command` says `gh pr comment` or `gh pr review` anywhere,
 * among its own commands or inside another's words: the cheap
 * question asked of every line before any is read for more.
 */
export function mayPostByGh(command: string): boolean {
	return SAYS_A_POST.test(command);
}

/** What a `gh pr comment` or `gh pr review` names, word by word. */
function named(gh: SimpleCommand): {
	change?: string;
	repo?: string;
	body?: string;
} {
	const words = gh.argv.slice(3).map((word) => unquote(word.text));
	const kept: { change?: string; repo?: string; body?: string } = {};
	const keep = (flag: string, value: string | undefined) => {
		const as = KEPT[flag];
		if (as !== undefined && value !== undefined) kept[as] = value;
	};
	for (let at = 0; at < words.length; at++) {
		const word = words[at] ?? "";
		const long = LONG_VALUED.exec(word);
		if (long) {
			keep(long[1] ?? "", long[2] ?? words[++at]);
		} else if (/^-[^-]/.test(word)) {
			// A cluster's first valued flag takes what follows it there, or
			// else the next word: `-Ro/r`, `-ab words`.
			const valued = SHORT_VALUED.exec(word.slice(1));
			if (valued) {
				const rest = word.slice(valued.index + 2);
				keep(valued[0], rest === "" ? words[++at] : rest);
			}
		} else if (!word.startsWith("-")) {
			kept.change ??= word;
		}
	}
	return kept;
}

/**
 * The comments and reviews `command` would post with `gh` on
 * github.com, in order, less a comment that is the merge's command
 * alone. `env` is where `GH_HOST` is read when the command sets none.
 */
export function postsByGh(
	command: string,
	env: { readonly GH_HOST?: string | undefined } = process.env,
): ShellPosts {
	// Read only for a line that could hold one.
	if (!mayPostByGh(command)) return { posts: [], read: 0 };
	const posts: ShellPost[] = [];
	let read = 0;
	for (const one of tokenize(command).commands) {
		const [gh, pr, verb] = one.argv.map((word) => unquote(word.text));
		if (gh !== "gh" || pr !== "pr") continue;
		if (verb !== "comment" && verb !== "review") continue;
		read++;
		if (reachesAnotherHost(one, env)) continue;
		const { body, ...where } = named(one);
		if (verb === "comment" && body !== undefined && MERGE_ALONE.test(body)) {
			continue;
		}
		posts.push({ kind: verb, ...where, at: one.span.start });
	}
	return { posts, read };
}
