/**
 * What a shell search of a file asks for, read from its command line
 * as a hypha's `show` takes it: the words for `query`, or, for a search
 * for a document's headings, its outline.
 *
 * The guard that refuses a shell search of a hypha's document named
 * the ways `show` reads one and left the session to turn its search
 * into one of them. Of 5 such searches refused on one machine in the
 * day to 2026-12-18, each a `grep -n` of two to four phrases or of the
 * headings, each was followed by a `show` of one phrase and a `read`,
 * or was made again. Read here, the refusal says the one call with the
 * session's own words in it.
 *
 * Only `grep` and `rg` are read, and a pattern only so far as a search
 * for words goes: either of several, a line's start or end, a word's
 * edge, any run between two words, and a mark written with a backslash
 * before it. What else a pattern holds is left as written, and finds
 * the lines that hold most of its words.
 */

/** What a shell search asks for, as `show` takes it. */
export type ShellSearch =
	| {
			/** What it searches for, as `query` takes it: `a|b` for either. */
			readonly query: string;
	  }
	| {
			/** It searches for headings, which a document's outline lists. */
			readonly outline: true;
	  };

/** A program that searches what it is given for a pattern. */
const SEARCHES = /(?:^|\/)(?:grep|rg)$/;

/** A flag whose value is the word after it. */
const TAKES_A_WORD =
	/^(?:-[ABCMfgjmt]|--(?:after-context|before-context|context|max-count|max-columns|file|glob|type|threads|include|exclude|exclude-dir))$/;

/**
 * A pattern for a document's headings as its outline lists them: its
 * title and its `##` sections. One for deeper headings alone is a
 * search for their marks, since an outline lists none of them.
 */
const HEADINGS = /^\^?#{1,2}(?: |\\s)?[+*]?$/;

/**
 * What the first search in `command` asks for, or nothing where it
 * holds no `grep` or `rg` with a pattern to read.
 */
export function shellSearch(command: string): ShellSearch | undefined {
	for (const words of simpleCommands(command)) {
		const at = words.findIndex((word) => SEARCHES.test(word));
		if (at < 0) continue;
		const asked = patternOf(words.slice(at + 1));
		if (!asked) continue;
		if (!asked.fixed && HEADINGS.test(asked.pattern)) return { outline: true };
		const query = asked.fixed ? asked.pattern.trim() : wordsOf(asked.pattern);
		if (query) return { query };
	}
	return undefined;
}

/**
 * The words of each simple command in a line, as the shell would hand
 * them over: split where it ends a command (`;`, `|`, `&`, a line's
 * end, a bracket) and at white space, outside quotes, and each without
 * its quotes. A backslash in double quotes stays unless the shell
 * takes it, so a pattern's `\|` and `\b` reach the search as written.
 */
function simpleCommands(command: string): string[][] {
	const commands: string[][] = [[]];
	let word = "";
	let began = false;
	let quoted: string | undefined;
	const ended = () => {
		if (began) commands.at(-1)?.push(word);
		word = "";
		began = false;
	};
	for (let at = 0; at < command.length; at++) {
		const char = command.charAt(at);
		const next = command.charAt(at + 1);
		if (quoted) {
			if (char === quoted) quoted = undefined;
			else if (char === "\\" && quoted === '"' && /["\\$`\n]/.test(next)) {
				word += next;
				at++;
			} else word += char;
		} else if (char === "'" || char === '"') {
			quoted = char;
			began = true;
		} else if (char === "\\") {
			word += next;
			began = true;
			at++;
		} else if (/[;|&\n()]/.test(char)) {
			ended();
			commands.push([]);
		} else if (/\s/.test(char)) ended();
		else {
			word += char;
			began = true;
		}
	}
	ended();
	return commands;
}

/**
 * The pattern a search's arguments name, and whether it is read as
 * written rather than as a pattern: each `-e`, either of them, else
 * the first word that is no flag and no flag's value.
 */
function patternOf(
	args: readonly string[],
): { readonly pattern: string; readonly fixed: boolean } | undefined {
	const named: string[] = [];
	let first: string | undefined;
	let fixed = false;
	for (let at = 0; at < args.length; at++) {
		const arg = args[at] ?? "";
		if (arg === "--") {
			first ??= args[at + 1];
			break;
		}
		if (arg.startsWith("--regexp=")) named.push(arg.slice("--regexp=".length));
		else if (arg === "--regexp") named.push(args[++at] ?? "");
		else if (TAKES_A_WORD.test(arg)) at++;
		else if (arg.startsWith("--")) fixed ||= arg === "--fixed-strings";
		else if (/^-\w+$/.test(arg)) {
			fixed ||= arg.includes("F");
			if (arg.endsWith("e")) named.push(args[++at] ?? "");
			else if (TAKES_A_WORD.test(`-${arg.at(-1)}`)) at++;
		} else first ??= arg;
	}
	const pattern = named.length > 0 ? named.filter(Boolean).join("|") : first;
	return pattern ? { pattern, fixed } : undefined;
}

/**
 * A pattern's words as `query` takes them: `a|b` for either, with no
 * mark of a line's start or end or of a word's edge, a space for any
 * run between two words, and each mark written as itself.
 */
function wordsOf(pattern: string): string {
	return pattern
		.replace(/\\[bB<>]/g, "")
		.replace(/\\s[+*]?|\[\[:space:\]\][+*]?|\.[*+]\??/g, " ")
		.replace(/\\\|/g, "|")
		.split("|")
		.map((side) =>
			side
				.replace(/^\^/, "")
				.replace(/\$$/, "")
				.replace(/\\([^\w\s])/g, "$1")
				.replace(/\s+/g, " ")
				.trim(),
		)
		.filter(Boolean)
		.join("|");
}
