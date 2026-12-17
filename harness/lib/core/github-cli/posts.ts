/**
 * The words a bash command would put on a pull request with `gh`,
 * past the review tools.
 *
 * Nothing is posted in the person's name on a change they did not
 * write but as a review they are behind, which the review tools hold
 * (extensions/review-integration/posting.ts). Until 17 December a
 * session's shell was a road round them: `gh pr comment` and `gh pr
 * review` went up on any author's change, held by nothing. This reads
 * a command for the two, and for the three other `gh` commands that
 * put words on a change: `gh issue comment`, which goes on a pull
 * request by its number as on an issue; `gh pr close` with a comment;
 * and `gh pr edit` with a body. Whoever knows the hosts says whose
 * each change is (extensions/review-integration/shell-posts.ts).
 *
 * Read as a merge typed in the shell is read (index.ts): the `gh`
 * commands a line is made of, on github.com, which is every
 * repository the review tools reach through `gh`. Each is read as
 * the shell would run it: its words unquoted, and its verb found
 * past a flag that stands before it. One that names another host for
 * itself is none of these. A comment that is the merge's command
 * alone is none either: it says nothing under the change, and stands
 * as it did. A `gh` inside another command's words, as a shell's `-c`
 * line, is not among a line's commands and is not read here, so
 * {@link ShellPosts.read} says how many were: a caller that reads
 * deeper refuses those it finds past them. What `xargs` runs, and a
 * verb that comes from a variable or an alias, no reader here finds,
 * so those run. A raw `gh api` call is not read here at all.
 */

import { tokenize } from "../../command/tokenize.ts";
import { unquote } from "../../shell/parse.ts";
import { reachesAnotherHost } from "./index.ts";

/** The `gh` verbs that can put words on a change. */
type Verb = "comment" | "review" | "close" | "edit";

/** Words one `gh` command would put on a change. */
export interface ShellPost {
	/**
	 * What carries them: a comment, a review, a close's comment or an
	 * edit's new description.
	 */
	readonly kind: Verb;
	/**
	 * Set where the comment was said as an issue's, so its number may
	 * be an issue's and no change at all.
	 */
	readonly issue?: true;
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

/**
 * Each verb's flags that take a value, long and short, and those
 * among them that carry words onto the change. A flag missing here
 * would have its value read as the change the command names.
 */
const FLAGS: Record<
	Verb,
	{ readonly valued: readonly string[]; readonly words: readonly string[] }
> = {
	comment: {
		valued: ["body", "b", "body-file", "F", "repo", "R"],
		words: ["body", "b"],
	},
	review: {
		valued: ["body", "b", "body-file", "F", "repo", "R"],
		words: ["body", "b"],
	},
	close: { valued: ["comment", "c", "repo", "R"], words: ["comment", "c"] },
	edit: {
		valued: [
			"add-assignee",
			"add-label",
			"add-project",
			"add-reviewer",
			"base",
			"B",
			"body",
			"b",
			"body-file",
			"F",
			"milestone",
			"m",
			"remove-assignee",
			"remove-label",
			"remove-project",
			"remove-reviewer",
			"title",
			"t",
			"repo",
			"R",
		],
		words: ["body", "b", "body-file", "F"],
	},
};

/** The flags whose value is the words themselves, where they can be read. */
const SAYS_THE_WORDS = ["body", "b", "comment", "c"];

/** A long flag, with its value where one is attached. */
const LONG = /^--([a-z-]+)(?:=([\s\S]*))?$/;

/** The command that queues a merge, with nothing after it but its options. */
const MERGE_ALONE = /^\s*\/merge(?:[ \t]+-\S+)*\s*$/i;

/** What a shell takes out of a word before it runs it. */
const SHELL_MARKS = /\\\n|['"\\]/g;

/** `gh`, as a word of its own. */
const SAYS_GH = /(?<![\w-])gh(?![\w-])/;

/** A verb that can put words on a change, as a word of its own. */
const SAYS_A_VERB = /(?<![\w-])(?:comment|review|close|edit)(?![\w-])/;

/**
 * Whether `command` could put words on a change with `gh`: it says
 * `gh` and one of the verbs that do, anywhere, among its own commands
 * or inside another's words, however either is quoted, escaped or
 * folded over a line's end. The cheap question asked of every line
 * before any is read for more; it says yes to far more than post.
 */
export function mayPostByGh(command: string): boolean {
	const plain = command.replace(SHELL_MARKS, (mark) =>
		mark === "\\\n" ? " " : "",
	);
	return SAYS_GH.test(plain) && SAYS_A_VERB.test(plain);
}

/** Whether `word` is a verb that can put words on a change. */
function isVerb(word: string | undefined): word is Verb {
	return word !== undefined && Object.hasOwn(FLAGS, word);
}

/** Where the verb stands among `words`, past any flag between the noun and it. */
function verbAt(words: readonly string[]): number {
	let at = 2;
	while (words[at]?.startsWith("-")) {
		// `--repo` and `-R` alone take the next word as their value.
		at += words[at] === "--repo" || words[at] === "-R" ? 2 : 1;
	}
	return at;
}

/** What a command of `verb` names, flag by flag. */
function named(
	flags: readonly string[],
	verb: Verb,
): { change?: string; repo?: string; body?: string; worded: boolean } {
	const { valued, words } = FLAGS[verb];
	const kept: { change?: string; repo?: string; body?: string } = {};
	let worded = false;
	const keep = (flag: string, value: string | undefined) => {
		if (value === undefined) return;
		if (flag === "repo" || flag === "R") kept.repo = value;
		if (words.includes(flag)) worded = true;
		if (SAYS_THE_WORDS.includes(flag)) kept.body = value;
	};
	for (let at = 0; at < flags.length; at++) {
		const word = flags[at] ?? "";
		const long = LONG.exec(word);
		if (long) {
			const flag = long[1] ?? "";
			if (valued.includes(flag)) keep(flag, long[2] ?? flags[++at]);
		} else if (/^-[^-]/.test(word)) {
			// A cluster's first valued flag takes what follows it there, or
			// else the next word: `-Ro/r`, `-ab words`.
			const cluster = [...word.slice(1)];
			const first = cluster.findIndex((flag) => valued.includes(flag));
			if (first >= 0) {
				const rest = cluster.slice(first + 1).join("");
				keep(cluster[first] ?? "", rest === "" ? flags[++at] : rest);
			}
		} else if (!word.startsWith("-")) {
			kept.change ??= word;
		}
	}
	return { ...kept, worded };
}

/**
 * The words `command` would put on a change with `gh` on github.com,
 * in order, less a comment that is the merge's command alone. `env`
 * is where `GH_HOST` is read when the command sets none.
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
		const words = one.argv.map((word) => unquote(word.text));
		const [gh, noun] = words;
		if (gh !== "gh" || (noun !== "pr" && noun !== "issue")) continue;
		const at = verbAt(words);
		const verb = words[at];
		if (!isVerb(verb)) continue;
		// Of an issue's verbs only its comment reaches a pull request.
		if (noun === "issue" && verb !== "comment") continue;
		const said = verb === "comment" || verb === "review";
		if (noun === "pr" && said) read++;
		if (reachesAnotherHost(one, env)) continue;
		const { body, worded, ...where } = named(
			[...words.slice(2, at), ...words.slice(at + 1)],
			verb,
		);
		// A close with no comment and an edit of no body say nothing.
		if (!said && !worded) continue;
		if (verb === "comment" && body !== undefined && MERGE_ALONE.test(body)) {
			continue;
		}
		posts.push({
			kind: verb,
			...(noun === "issue" ? { issue: true as const } : {}),
			...where,
			at: one.span.start,
		});
	}
	return { posts, read };
}
