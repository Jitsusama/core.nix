/**
 * Sending a shell `gh pr` that puts a change in front of people to
 * review_offer, which holds it until our own council has read it.
 *
 * Joel, 17 November: "we must run our own reviews on everything before
 * asking for reviews from others". review_offer keeps that at every
 * door it has (extensions/review-integration/reviewed-first.ts), and
 * the shell had the same doors open beside it: `gh pr create` without
 * `--draft`, `gh pr create --reviewer`, `gh pr ready` and
 * `gh pr edit --add-reviewer`. Those are refused here, naming the
 * review_offer action that does the same thing once a council has
 * read the change. A draft with no reviewers, `gh pr ready --undo`,
 * `gh pr create --web` or `--dry-run` (nothing goes up until a person
 * submits the form, or at all) and every other `gh pr` go through.
 *
 * It refuses rather than reading the councils itself, because
 * review_offer is already the one door that knows a change's own
 * commits, and a second reading of them here could only disagree with
 * it.
 *
 * The flags are read as gh's own parser reads them: each one knows
 * whether it takes a value, so `--title --draft` is a title and not a
 * draft, a cluster such as `-fdr evan` is read letter by letter, and a
 * boolean given a value counts only when the value is true, so
 * `--draft=false` is no draft. Detection is broader than the reading,
 * so a `gh pr` inside a subshell, a brace group or control flow
 * reaches the fail-closed check that asks for a simpler form. A line
 * in such a shape runs where it asks nobody (asksNobodyUnread): a loop
 * over `gh pr view` is a read, and refusing it gave the person
 * nothing. One whose every `gh` stands where a command starts is read
 * as a line in a simple form is (ghHeldUnread says which), whatever
 * stands beside it: 81 of the 88 lines one machine's sessions had refused for their
 * shape in thirteen days were refused by this guard, none for a `gh`
 * that asked anybody, each for a `cd`, a `git` or a variable beside a
 * `gh` that only read. A refusal for a line's shape says where the `gh`
 * it can't read stands.
 *
 * What a command substitution holds is read as a line of its own, in a
 * double-quoted word as outside one (lib/shell/unfold.ts): the shell
 * runs it either way, and read as data, `url="$(gh pr create --fill)"`
 * was never detected and `gh pr view "$(gh pr ready 2)"` was read as a
 * view. So a `gh pr ready` in a substitution is refused by name, and a
 * `gh` that only reads there runs beside a `cd` or a `git`, where the
 * line was refused for its shape: taking a pull request's head into a
 * variable is the commonest such line. The words a heredoc's opening
 * line holds after its delimiter are read too.
 *
 * Not read: `gh api` calls that request reviewers, which name an
 * endpoint rather than a move; a command inside a quoted string handed
 * to another shell (`bash -c '...'`); gh aliases; a substitution in a
 * heredoc's body; one in a double-quoted word holding a `case` whose
 * pattern closes a bracket it never opened, which the unfolding cuts
 * short, on a line in a simple form; a double-quoted substitution
 * that gives gh a flag; and bash 5.3's `${ ...; }`.
 */

import {
	type SimpleCommand,
	tokenize,
	type Word,
} from "../../lib/command/index.ts";
import { refusalUnder } from "../../lib/guardian/apply.ts";
import type {
	CommandGuardian,
	GuardianBlock,
} from "../../lib/guardian/types.ts";
import { GUARDS } from "../../lib/internal/guardian/guards.ts";
import {
	stripHeredocBodies,
	stripShellData,
	unquote,
} from "../../lib/shell/index.ts";
import { CUT, unfold, withoutHeredocs } from "../../lib/shell/unfold.ts";

/** One `gh pr` flag: its long name, its short letter, and whether it takes a value. */
interface GhFlag {
	readonly long: string;
	readonly short?: string;
	readonly takesValue: boolean;
}

/** A boolean flag, with its short letter when it has one. */
const on = (long: string, short?: string): GhFlag => ({
	long,
	takesValue: false,
	...(short ? { short } : {}),
});

/** A flag taking a value, with its short letter when it has one. */
const valued = (long: string, short?: string): GhFlag => ({
	long,
	takesValue: true,
	...(short ? { short } : {}),
});

/** Flags every `gh pr` subcommand takes. */
const EVERY_PR = [valued("repo", "R"), on("help", "h")];

/**
 * The flags of each subcommand this guard reads, as `gh pr <sub> --help`
 * lists them, so a value is never mistaken for a flag nor a flag for a
 * value.
 */
const FLAGS: Readonly<Record<string, readonly GhFlag[]>> = {
	create: [
		...EVERY_PR,
		valued("assignee", "a"),
		valued("base", "B"),
		valued("body", "b"),
		valued("body-file", "F"),
		on("draft", "d"),
		on("dry-run"),
		on("editor", "e"),
		on("fill", "f"),
		on("fill-first"),
		on("fill-verbose"),
		valued("head", "H"),
		valued("label", "l"),
		valued("milestone", "m"),
		on("no-maintainer-edit"),
		valued("project", "p"),
		valued("recover"),
		valued("reviewer", "r"),
		valued("template", "T"),
		valued("title", "t"),
		on("web", "w"),
	],
	ready: [...EVERY_PR, on("undo")],
	edit: [
		...EVERY_PR,
		valued("add-assignee"),
		valued("add-label"),
		valued("add-project"),
		valued("add-reviewer"),
		valued("base", "B"),
		valued("body", "b"),
		valued("body-file", "F"),
		valued("milestone", "m"),
		on("remove-milestone"),
		valued("remove-assignee"),
		valued("remove-label"),
		valued("remove-project"),
		valued("remove-reviewer"),
		valued("title", "t"),
	],
};

/** gh's other names for a subcommand. */
const ALIASES: Readonly<Record<string, string>> = { new: "create" };

/** pflag's words for true and false, as strconv.ParseBool reads them. */
const TRUE_WORDS = new Set(["1", "t", "T", "true", "TRUE", "True"]);

/** The flags a `gh pr` invocation set, by long name, with their values. */
type SetFlags = Map<string, string[]>;

/**
 * Read `words` as gh reads them against `flags`: each flag's values, a
 * boolean holding "true" or "false". A boolean given a value pflag
 * can't read is held as false, since gh refuses it and nothing runs.
 * Reading stops at `--`, after which every word is an argument.
 */
function readFlags(
	words: readonly string[],
	flags: readonly GhFlag[],
): SetFlags {
	const set: SetFlags = new Map();
	const keep = (flag: GhFlag, value: string) =>
		set.set(flag.long, [...(set.get(flag.long) ?? []), value]);
	const asBool = (value: string | undefined) =>
		value === undefined || TRUE_WORDS.has(value) ? "true" : "false";
	for (let i = 0; i < words.length; i++) {
		const word = words[i] ?? "";
		if (word === "--") break;
		if (word.startsWith("--")) {
			const eq = word.indexOf("=");
			const name = word.slice(2, eq < 0 ? undefined : eq);
			const attached = eq < 0 ? undefined : word.slice(eq + 1);
			const flag = flags.find((one) => one.long === name);
			if (!flag) continue;
			if (!flag.takesValue) keep(flag, asBool(attached));
			else if (attached !== undefined) keep(flag, attached);
			else keep(flag, words[++i] ?? "");
			continue;
		}
		if (!word.startsWith("-") || word === "-") continue;
		// A cluster, letter by letter: a letter taking a value takes the
		// rest of the word, or the next word, and ends the cluster.
		for (let at = 1; at < word.length; at++) {
			const flag = flags.find((one) => one.short === word[at]);
			if (!flag) continue;
			const rest = word.slice(at + 1);
			if (flag.takesValue) {
				keep(
					flag,
					rest.startsWith("=") ? rest.slice(1) : rest || (words[++i] ?? ""),
				);
				break;
			}
			if (rest.startsWith("=")) {
				keep(flag, asBool(rest.slice(1)));
				break;
			}
			keep(flag, "true");
		}
	}
	return set;
}

/** A shell `gh pr` that asks people to look, and what to use instead. */
export interface PeopleAsked {
	/** The move, as the refusal says it, e.g. `gh pr ready`. */
	readonly move: string;
	/** The review_offer action that makes the same move. */
	readonly instead: string;
	/** The `gh pr` command as written, which an override is kept for. */
	readonly command: string;
	/** What else the command did, which still wants running without the ask. */
	readonly besides?: string;
}

/** Programs that run the command after them, and how many words of their own each takes. */
const WRAPPERS: Readonly<Record<string, number>> = {
	command: 0,
	builtin: 0,
	exec: 0,
	env: 0,
	nohup: 0,
	nice: 0,
	time: 0,
	stdbuf: 0,
	xargs: 0,
	timeout: 1,
};

/**
 * Where gh's own arguments start in `words`, past any wrapper running
 * it (`timeout 60 gh`, `env FOO=1 gh`, `/usr/bin/gh`), or -1 when the
 * command isn't gh.
 */
function ghStart(words: readonly string[]): number {
	let i = 0;
	while (i < words.length) {
		const word = words[i] ?? "";
		if (word === "gh" || word.endsWith("/gh")) return i + 1;
		const own = WRAPPERS[word.slice(word.lastIndexOf("/") + 1)];
		if (own === undefined) return -1;
		i++;
		while (words[i]?.startsWith("-") || words[i]?.includes("=")) i++;
		i += own;
	}
	return -1;
}

/**
 * A command's words as the shell hands them over: unquoted, and cut at
 * an unquoted `#`, where a comment starts, since the tokenizer reads a
 * comment's words as arguments.
 */
function wordsOf(command: SimpleCommand): string[] {
	const end = command.argv.findIndex(
		(word: Word) => word.quoting === "none" && word.text.startsWith("#"),
	);
	return (end < 0 ? command.argv : command.argv.slice(0, end)).map((word) =>
		unquote(word.text),
	);
}

/**
 * The subcommand of `gh pr` and the words after it, past any `-R` given
 * before it, or nothing when `words` isn't a `gh pr`.
 */
function subcommandOf(
	words: readonly string[],
): { sub: string; rest: string[] } | undefined {
	const start = ghStart(words);
	if (start < 0 || words[start] !== "pr") return undefined;
	let i = start + 1;
	while (words[i]?.startsWith("-")) {
		const word = words[i] ?? "";
		const valueNext = word === "-R" || word === "--repo";
		i += valueNext ? 2 : 1;
	}
	const said = words[i];
	if (said === undefined) return undefined;
	return { sub: ALIASES[said] ?? said, rest: words.slice(i + 1) };
}

/** What a `gh pr` command asks of people, or null when it asks nothing. */
function asks(words: readonly string[], command: string): PeopleAsked | null {
	const found = subcommandOf(words);
	if (!found) return null;
	const flags = FLAGS[found.sub];
	if (!flags) return null;
	const set = readFlags(found.rest, flags);
	const is = (name: string) => set.get(name)?.at(-1) === "true";
	switch (found.sub) {
		case "create":
			// Nothing goes up from the shell: --web leaves it to a person
			// submitting the form in the browser, --dry-run sends nothing.
			if (is("web") || is("dry-run")) return null;
			if (set.has("reviewer"))
				return {
					move: "gh pr create --reviewer",
					instead: "review_offer propose, then review_offer reviewers",
					command,
				};
			if (!is("draft"))
				return {
					move: "gh pr create without --draft",
					instead: "review_offer propose with draft: false",
					command,
				};
			return null;
		case "ready":
			return is("undo")
				? null
				: { move: "gh pr ready", instead: "review_offer ready", command };
		case "edit": {
			if (!set.has("add-reviewer")) return null;
			const others = [...set.keys()].filter(
				(name) => name !== "add-reviewer" && name !== "repo",
			);
			return {
				move: "gh pr edit --add-reviewer",
				instead: "review_offer reviewers",
				command,
				...(others.length > 0
					? {
							besides: `its other edits (${others.map((name) => `--${name}`).join(", ")}) still want running, as a gh pr edit without --add-reviewer`,
						}
					: {}),
			};
		}
		default:
			return null;
	}
}

/** Words a command may stand behind in a loop or a test. */
const OPENERS = new Set(["do", "then", "else", "while", "until", "if", "elif"]);

/** `words` past the loop and test words a command may stand behind. */
function pastOpeners(words: readonly string[]): readonly string[] {
	let at = 0;
	while (OPENERS.has(words[at] ?? "") || words[at] === "!") at++;
	return words.slice(at);
}

/**
 * The first `gh pr` in a command line that asks people to look. A
 * command behind a loop's or a test's word (`do gh pr ready`) is read
 * as the command it is, and so is one a substitution holds, or one
 * after a heredoc's delimiter on the line that opens it. The command
 * an override is kept for is the one found where the line holds it as
 * written, and the whole line where a substitution was cut out of it,
 * so that a call changed inside a substitution is a new one.
 */
export function peopleAsked(command: string): PeopleAsked | null {
	for (const text of unfold(withoutHeredocs(command)).lines) {
		const line = tokenize(text);
		for (const one of line.commands) {
			const written = line.source.slice(one.span.start, one.span.end);
			const subject = command.includes(written) ? written : command;
			const asked = asks(pastOpeners(wordsOf(one)), subject);
			if (asked) return asked;
		}
	}
	return null;
}

/** `gh` as a word of its own, or the end of a path to it. */
const GH = /(?:^|[^\w.-])gh(?:$|[^\w.-])/;

/**
 * Whether a command line, with its quoted data stripped as the gate
 * hands it over, might hold a `gh pr`. Broader than the reading on
 * purpose: one inside a subshell or control flow, or with its words
 * quoted, has to reach the fail-closed check rather than slip past it.
 */
export function mightAskPeople(stripped: string): boolean {
	return GH.test(stripped) && /\bpr\b|''|""/.test(stripped);
}

/** A `gh pr` verb that only reads. */
const READS = new Set(["view", "list", "diff", "checks", "status"]);
const BRACES = new Set(["!", "{"]);
/** Words that end a loop, a test or a group, with only redirects after. */
const CLOSERS = new Set(["done", "fi", "}"]);
/**
 * Commands that read what they are given and run none of it. Left out
 * on purpose: any that can start a program (sort, rg, sed, awk, find,
 * xargs, env) and every shell.
 */
const INERT = new Set([
	..."jq grep wc cut tr head tail cat echo printf read true false".split(" "),
	..."sleep test [ [[ seq basename date".split(" "),
]);
/**
 * A variable of the line's own set, and nothing run. One named in
 * capitals may be the shell's or gh's (PATH, GH_HOST), so it isn't.
 */
const ASSIGNMENT = /^[a-z_]\w*=\S*$/;
/** What the repository gh is pointed at may be written as. */
const REPO = "[\\w./'\"-]+";
const REPO_ALONE = new RegExp(`^${REPO}$`);
const REPO_JOINED = new RegExp(`^(?:-R|--repo=)${REPO}$`);

/** How many substitutions `text` opens. */
const opened = (text: string) => text.split(/\$\(|`/).length;

/**
 * Whether `command` holds a substitution the unfolding didn't read: one
 * in a heredoc's body, one whose end it can't find, or what only looks
 * like one, in a single-quoted word or a comment.
 */
const leavesUnread = (command: string) =>
	opened(command) - 1 !== unfold(withoutHeredocs(command)).read;

/** Whether a quoted word, a heredoc or a comment of `command` holds a substitution. */
const quotesSubstitution = (command: string) =>
	opened(command) !== opened(stripShellData(stripHeredocBodies(command)));

/** How many times `text` names gh. */
const named = (text: string) => text.split(/(?<![\w.-])gh(?![\w.-])/).length;

/**
 * Whether `command` names a gh its unfolded skeleton doesn't, on a
 * line where a substitution may be what names it: one left unread, or
 * one in a quoted word, which the unfolding may have cut short (a
 * `case` pattern's bracket), leaving the rest as that word's data.
 */
const namesHidden = (stripped: string, command: string) =>
	(leavesUnread(command) || quotesSubstitution(command)) &&
	named(command) !== named(stripped);

/** What a group, a substitution or a function is written with. */
const STRUCTURE = /[(){}`]/;
/** A word of gh's own that is written out: its command, or a verb. */
const WRITTEN_OUT = /^[a-z][a-z-]*$/;
/** A function being defined, which may take a wrapper's name. */
const FUNCTION = /\(\s*\)|(?:^|[\s;&|(){}])function\s/;
/** A `gh pr` verb whose title and description the pr guard reads. */
const WRITES = new Set(["create", "edit"]);

/**
 * Whether one command of a stripped line that names gh is one the
 * reading reads: gh is its program, past a loop's word or a wrapper,
 * with nothing set ahead of it, no group among its words, and its
 * command and a `gh pr`'s verb written out. A substitution may stand
 * among the words after the verb of a `gh pr` that only reads. Ahead
 * of the verb what it gives may be the verb, and under any other verb
 * it is split into words gh may read as flags.
 */
function standsPlain(one: SimpleCommand, text: string): boolean {
	if (STRUCTURE.test(text) || one.assignments.length > 0) return false;
	const words = pastOpeners(one.argv.map((word) => word.text));
	const start = ghStart(words);
	const kind = words[start] ?? "";
	if (start < 0 || !WRITTEN_OUT.test(kind)) return false;
	if (kind !== "pr") return true;
	const found = subcommandOf(words);
	if (!WRITTEN_OUT.test(found?.sub ?? "")) return false;
	if (!text.includes(CUT)) return true;
	const upToVerb = words.slice(0, words.length - (found?.rest.length ?? 0));
	return (
		READS.has(found?.sub ?? "") && !upToVerb.some((word) => word.includes(CUT))
	);
}

/** Each command of a stripped line, with its words as written. */
function commandsOf(stripped: string): { one: SimpleCommand; text: string }[] {
	return tokenize(stripped).commands.map((one) => ({
		one,
		text: stripped.slice(one.span.start, one.span.end),
	}));
}

/**
 * Whether a line as written, or a substitution's own line, holds a
 * comment, which the reading may misread.
 */
function hasComment(command: string): boolean {
	return [command, ...unfold(withoutHeredocs(command)).lines].some((text) =>
		tokenize(text).commands.some((one) =>
			one.argv.some((word) => word.text.startsWith("#")),
		),
	);
}

/**
 * Whether one command of a stripped line, split wherever a command may
 * start, runs a program that is not written out: a quoted word or a
 * variable where the program stands, past any wrapper, or a quoted
 * word anywhere behind a wrapper, whose own words the gate can't tell
 * from the program's. Such a word may be gh, in a place the reading
 * doesn't reach. A lone `$` opens a substitution, read as its own
 * command.
 */
function runsUnwritten(segment: string): boolean {
	const words = segment.split(/[ \t]+/).filter((word) => word !== "");
	let at = 0;
	while (
		OPENERS.has(words[at] ?? "") ||
		BRACES.has(words[at] ?? "") ||
		ASSIGNS.test(words[at] ?? "")
	)
		at++;
	if (GH.test(segment)) return false;
	const first = at;
	for (;;) {
		const word = words[at] ?? "";
		const own = WRAPPERS[word.slice(word.lastIndexOf("/") + 1)];
		if (own === undefined) break;
		at++;
		while (words[at]?.startsWith("-") || words[at]?.includes("=")) at++;
		at += own;
	}
	if (/['"]|\$./.test(words[at] ?? "")) return true;
	return at > first && words.slice(first).some((word) => /^['"]/.test(word));
}

/** A variable being set ahead of a command. */
const ASSIGNS = /^[A-Za-z_]\w*=/;

/** The most of a command a refusal quotes. */
const QUOTED_AT_MOST = 60;

/** A command as a refusal quotes it: on one line, cut, in a code span. */
function quoted(text: string): string {
	const shown = text
		.trim()
		.replaceAll(CUT, "$(…)")
		.replace(/\s+/g, " ")
		.replaceAll("`", "'");
	return shown.length > QUOTED_AT_MOST
		? `\`${shown.slice(0, QUOTED_AT_MOST)}…\``
		: `\`${shown}\``;
}

/**
 * What this guard holds on a line the gate can't read and the reading
 * can't either, in the refusal's words, or nothing where the reading
 * reads every gh on it: each stands where a command starts, between
 * the line's `;`, `&&`, `||`, `|` and line ends, inside a loop or out
 * of one, so the reading that splits a line there finds each and reads
 * it as it reads a line in a simple form. What stands beside them is
 * then held to no more than it is on such a line. A substitution's own
 * line is one of the line's, so a gh where a command starts in one is
 * read. Not read so, and left to `asksNobodyUnread`:
 *
 * - a gh inside a group, behind a variable, an assignment or a program
 *   that is no wrapper, or with its command or verb not written out;
 * - a `gh pr` with a substitution ahead of its verb, or one that may
 *   ask with a substitution among its words;
 * - a `gh pr create` or `gh pr edit` on a line that is itself in a
 *   shape the gate can't read, since the pr guard reads a title and a
 *   description only in a simple form, and under its default mode
 *   lets one it can't read run; where only a substitution's own line
 *   is in such a shape, the pr guard reads the line as it did;
 * - a line with a dollar-quoted word, a backslash outside its quotes
 *   or a line joined by one, which may spell gh in two parts;
 * - a substitution the unfolding left unread, as in a heredoc's body,
 *   or one in a quoted word, on a line that names gh where its
 *   unfolded skeleton doesn't, since the substitution may be what
 *   names it;
 * - a line with a comment, where a quote in the comment makes the
 *   reading and the stripping split the line differently;
 * - a line that defines a function, which may take a wrapper's name;
 * - a line where a program is a quoted word or a variable, or a quoted
 *   word stands behind a wrapper, since inside a group the reading
 *   does not see that it is gh.
 */
function ghHeldUnread(stripped: string, command: string): string | undefined {
	const line = (what: string) =>
		`\`gh\`, which it can't read on a line with ${what}`;
	if (stripped.includes("$'")) return line("a dollar-quoted word");
	if (stripped.includes("\\") || command.includes("\\\n"))
		return line("a backslash outside its quotes");
	if (namesHidden(stripped, command))
		return line("a substitution it can't read beside words that name gh");
	if (FUNCTION.test(stripped)) return line("a function");
	if (hasComment(command)) return line("a comment");
	const shaped = !tokenize(command).supported;
	for (const { one, text } of commandsOf(stripped)) {
		if (!GH.test(text)) continue;
		if (!standsPlain(one, text))
			return `\`gh\`, which it can't read where it stands in ${quoted(text)}`;
		const words = pastOpeners(one.argv.map((word) => word.text));
		if (shaped && WRITES.has(subcommandOf(words)?.sub ?? "")) {
			const written = words.slice(ghStart(words) - 1).join(" ");
			return `${quoted(written)}, whose title and description are read only in a simple form`;
		}
	}
	const unwritten = stripped.split(/[;&|()`\n]/).find(runsUnwritten);
	return unwritten === undefined
		? undefined
		: line(`a program that is not written out, in ${quoted(unwritten)}`);
}

/** Whether the reading reads every gh on a line the gate can't read. */
function readsEveryGh(stripped: string, command: string): boolean {
	return ghHeldUnread(stripped, command) === undefined;
}

/**
 * Whether a line the gate can't read holds nothing that asks people:
 * each command on it is a `gh pr` that only reads, a `gh` of another
 * kind, or one that runs nothing it is given. Read by each command's
 * own words, so a quoted word is data wherever it stands, and anything
 * that could run one (a shell, eval, xargs, a variable where a word
 * should be) still has to be asked for in a simple form. Not read: a
 * line holding a substitution the unfolding left unread or may have
 * cut short (namesHidden), and a dollar-quoted word, whose escapes
 * the stripping doesn't follow. An escape outside quotes needs
 * no rule: the word holding it is on none of the lists. A line that
 * builds a command out of data and has the shell read it again, as by
 * arithmetic on a variable, is no more read than one quoted for
 * another shell.
 */
export function asksNobodyUnread(stripped: string, command: string): boolean {
	if (command.includes("$'") || leavesUnread(command)) return false;
	if (namesHidden(stripped, command)) return false;
	return (
		stripped
			// A redirect to a descriptor, where the digits end the word: with
			// more after them the shell reads a file's name (`>&2view`), and
			// the word after that as gh's.
			.replace(/\d*>&\d+(?=[ \t;&|()\n]|$)/g, " ")
			.split(/[;&|()`\n]/)
			.every(runsNoAsk)
	);
}

/** Whether one command of a line is a read, or runs nothing it is given. */
function runsNoAsk(segment: string): boolean {
	// Split as the shell splits, so no other blank hides a word's end.
	const words = segment.split(/[ \t]+/).filter((word) => word !== "");
	let at = 0;
	while (OPENERS.has(words[at] ?? "") || BRACES.has(words[at] ?? "")) at++;
	const first = words[at];
	if (first === undefined || first === "for" || CLOSERS.has(first)) return true;
	if (first !== "gh") {
		return INERT.has(first) || words.slice(at).every((w) => ASSIGNMENT.test(w));
	}
	// The one flag gh takes ahead of its command, with a value that is
	// no redirect, which the shell would take out from between them.
	at += 1;
	const flag = words[at] ?? "";
	if (flag === "-R" || flag === "--repo") {
		if (!REPO_ALONE.test(words[at + 1] ?? "")) return false;
		at += 2;
	} else if (REPO_JOINED.test(flag)) at += 1;
	const kind = words[at] ?? "";
	if (!/^[a-z][a-z-]*$/.test(kind)) return false;
	return kind !== "pr" || READS.has(words[at + 1] ?? "");
}

/** The refusal, naming the review_offer action to use instead. */
function refusal(asked: PeopleAsked): GuardianBlock {
	return {
		block: true,
		reason:
			`${asked.move} puts the change in front of people, and the shell ` +
			"can't tell whether our own council has read it. It is refused " +
			"here so that nobody outside is asked to read a change before " +
			"our own council has. Use " +
			`${asked.instead}: it goes ahead once a council of ours has read, ` +
			"or been started on, one of the change's own commits, and says what to run " +
			"when none has." +
			(asked.besides ? ` Note that ${asked.besides}.` : "") +
			" A draft with no reviewers (gh pr create --draft) still goes " +
			"up from the shell.",
	};
}

/**
 * How the guardian is registered, by the extension and by its tests:
 * it holds headless, and reads what a substitution holds.
 */
export const councilFirstRegistration = {
	declaration: GUARDS.councilFirst,
	enforceWithoutUI: true,
	readsSubstitutions: true,
} as const;

/** Guardian refusing a shell `gh pr` that asks people before our council. */
export const councilFirstGuardian: CommandGuardian<PeopleAsked> = {
	detect: mightAskPeople,
	unreadGoes: asksNobodyUnread,
	unreadIsRead: readsEveryGh,
	unreadHolds: ghHeldUnread,
	parse: peopleAsked,
	review: async (asked) =>
		refusalUnder(
			GUARDS.councilFirst.name,
			refusal(asked),
			"gh pr before our council",
			asked.command,
		),
};
