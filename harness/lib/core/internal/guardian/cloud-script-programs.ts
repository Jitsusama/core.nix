/**
 * A script file the production cloud gate can't read as calls: a
 * program's, or a shell's too long to read within the budget. It is
 * judged by what its text names, but where the text can't be run.
 *
 * A text names a cloud program in places that run nothing, and a
 * command that ran a program which only wrote out a page naming a
 * grave call was held for it. So python and javascript are read in
 * one pass into code, comments and strings, and three kinds of place
 * are blanked before the names are looked for: a comment, a
 * docstring, and a string whose only use is to be written to the
 * standard streams or a logger. Everywhere else a name counts
 * wherever it stands, in a string's middle too, as it did.
 *
 * It is a reader for a slip, and reads less than each language does.
 * Where it isn't sure of a text (a quote left open at a line's end, a
 * string or a comment never closed, a name of what prints given to
 * something else, another language) nothing is blanked. It does not
 * see a standard stream or a logger pointed at a shell some other
 * way, the command itself piping what is printed into one, a
 * javascript pattern or a template inside a template whose quote or
 * `//` it takes for the text's own, or a file whose name says one
 * language and whose text is another's.
 */

import { programName, type ReadBudget, withinBudget } from "./cloud-shell.ts";
import {
	type CloudJudgement,
	hasGraveCloudCall,
	namedProjects,
	type ProductionFindings,
} from "./production-cloud-gate.ts";

/** Cloud programs a script of another language names when it runs one. */
const NAMES_CLOUD_PROGRAM =
	/(?<![\w.-])(gcloud|gsutil|bq|kubectl|helm|terraform|tofu|pulumi)(?![\w-])/g;

/** The flag by which a call of each says which project it goes to. */
const POINTS_GCLOUD: Record<string, RegExp> = {
	gcloud: / --project[= ]/,
	gsutil: / -p /,
	bq: / --project_id[= ]/,
};

/** The flag by which a call of each says which cluster it goes to. */
const POINTS_KUBECTL: Record<string, RegExp> = {
	kubectl: / --context[= ]/,
	helm: / --kube-context[= ]/,
};

/** How many of a program's namings of a cloud program are read as calls. */
const MOST_NAMINGS = 200;

/** How many lines one call written in a program is read over. */
const MOST_CALL_LINES = 8;

/** How many characters one call written in a program is read over. */
export const MOST_CALL_CHARS = 4000;

/** How many characters of a call written in a program are said back. */
const MOST_SAID = 120;

/** How a change found in a program's script ends, after its path. */
const CALLS_UNREAD = " (a program's script, whose calls can't be read)";

/** What a program's change opens with, before the program it was handed to. */
const SCRIPT_BY = "script by ";

/** A line's end that says the call it writes goes on at the next. */
const GOES_ON = /[,([{+\\]\s*$/;

/** The languages whose text is read into places. */
type Tongue = "python" | "javascript";

/** The endings of a file's name that say its text is javascript. */
const JAVASCRIPT_ENDS = /^(js|mjs|cjs|jsx|ts|mts|cts|tsx)$/;

/** A first line's program, by the language it reads. */
const BY_PROGRAM: readonly [RegExp, Tongue][] = [
	[/^python[0-9.]*$/, "python"],
	[/^(node|nodejs|deno|bun|tsx)$/, "javascript"],
];

/** What python calls with a string only to show it. */
const PYTHON_PRINTS =
	/^(print|sys\.(stdout|stderr)\.write|(\w+\.)?(logging|logger|log)\.(debug|info|warning|warn|error|critical|exception))$/;

/** What javascript calls with a string only to show it. */
const JAVASCRIPT_PRINTS = /^(console\.\w+|process\.(stdout|stderr)\.write)$/;

/** Calls that only make text of what they are handed, in python. */
const PYTHON_FORMATS = /^(json\.dumps|str|repr)$/;

/** Calls that only make text of what they are handed, in javascript. */
const JAVASCRIPT_FORMATS = /^(JSON\.stringify|String)$/;

/**
 * A python text that gives a name of what prints to something else,
 * may do so through the names in hand, or reads its own docstring.
 */
const PYTHON_REBINDS =
	/\b(def|as|class)\s+print\b|\bimport\b.*\bprint\b|\bprint\s*:?=(?!=)|\b(for|lambda)\b[^:\n]*\bprint\b[^(\n]*:|\bdef\b.*[(,]\s*\*{0,2}print\s*[,)=:]|\b(setattr|globals|__builtins__|__doc__)\b|\bsys\.(stdout|stderr)\s*=(?!=)|\bredirect_std|\bdup2\b/;

/**
 * A javascript text that gives a name of what prints to something
 * else, or hands `console` on where it may be given one.
 */
const JAVASCRIPT_REBINDS =
	/\b(console|process\.(stdout|stderr))(\.\w+)?\s*=(?!=)|\b(function|class)\s+console\b|\bconsole\s*\[|\bassign\(\s*console\b|[(,]\s*console\s*[,)=]/;

/** A print's `file=` that names no standard stream. */
const PRINTS_ELSEWHERE = /^file\s*=\s*(?!sys\.(stdout|stderr)\b)/;

/** Words by which a python text reaches a name without writing it. */
const REACHES_NAMES =
	/\b(globals|locals|vars|eval|exec|getattr|compile|__dict__|__import__)\b/;

/**
 * A command that feeds what its programs print to another: a pipe, a
 * substitution, or a `>` to a file, which may be run after. A `>` to
 * another stream (`2>&1`, `>&2`, `>&-`) or to `/dev/null` feeds nothing.
 */
const FEEDS_ON =
	/[|`]|\$\(|<\(|>(?![>&])(?!\s*\/dev\/null\b)|>&(?![\d-])(?!\s*\/dev\/null\b)/;

/** A javascript word a pattern may stand after, where a name's `/` divides. */
const HANDS_ON =
	/(?<![\w$.])(return|typeof|case|in|of|delete|void|throw|new|do|else|yield|await|instanceof)$/;

/** How far back a `/` is read for what stands before it. */
const MOST_BEFORE = 80;

/** Matches no call: nothing is taken to print. */
const PRINTS_NOTHING = /(?!)/;

/** How many strings kept under a name are looked at for their uses. */
const MOST_KEPT = 64;

/** A program's text as its calls are read, and where it names a cloud program to run. */
interface Namings {
	/** The text calls are read from: what can't be run blanked, where read. */
	readonly text: string;
	/** Whether the text was read into places, so that not every naming counts. */
	readonly byPlace: boolean;
	/** Each cloud program named in that text, by where its name starts. */
	readonly at: readonly (readonly [string, number])[];
}

/**
 * Where the text of the file at `path` names a cloud program, the
 * places that can't be run blanked first ({@link runnableIn}), and
 * the text its calls are read from. A text not read into places
 * counts every naming, as it stands. Where what the file prints is
 * `fed` to another, a printed string may be run and is not blanked.
 */
function namingsIn(path: string, text: string, fed: boolean): Namings {
	const runnable = runnableIn(path, text, fed);
	const from = runnable ?? text;
	const at = Array.from(
		from.matchAll(NAMES_CLOUD_PROGRAM),
		(naming): [string, number] => [naming[1] ?? "", naming.index],
	);
	return { text: from, byPlace: runnable !== undefined, at };
}

/**
 * What a program's script does to production, as far as its text
 * says: nothing unless it names a cloud program where it could run
 * it ({@link namingsIn}) and a production project is named anywhere in
 * it, beside it or pointed at; then one change, grave
 * where a call it writes is ({@link writesGraveCall}). The change is
 * worded so that its first five words, which the record keeps, say
 * what ran it and which programs it names, and hold no path.
 */
export function programFindings(
	run: { readonly by?: string; readonly path: string },
	text: string,
	beside: readonly string[],
	judgement: CloudJudgement,
	budget: ReadBudget,
): ProductionFindings[] {
	// Fed unless said not to be: a caller that says nothing loosens nothing.
	const namings = namingsIn(run.path, text, judgement.fed !== false);
	const runs = [...new Set(namings.at.map(([name]) => name))];
	if (runs.length === 0) return [];
	const named = [
		...new Set([...beside, ...namedProjects(text, judgement.projects)]),
	];
	const ambient = [
		...(leftToAmbient(namings, POINTS_GCLOUD)
			? [judgement.ambient?.gcloudProject ?? ""]
			: []),
		...(leftToAmbient(namings, POINTS_KUBECTL)
			? [judgement.ambient?.kubeContext ?? ""]
			: []),
	];
	const pointed = namedProjects(ambient.join("\n"), judgement.projects).filter(
		(id) => !named.includes(id),
	);
	const projects = [...named, ...pointed];
	if (projects.length === 0) return [];
	const said = `${SCRIPT_BY}${run.by ?? "path"} naming ${runs.join(",")} in ${run.path}${CALLS_UNREAD}`;
	return [
		{
			command: text,
			projects,
			pointed,
			writes: [said],
			grave: writesGraveCall(namings, budget) ? [said] : [],
		},
	];
}

/**
 * Whether a program's text names one of `points`' programs in a call
 * with no flag of that program's saying where it goes, which is so
 * left to where the machine points. Past {@link MOST_NAMINGS} it is
 * taken to.
 */
function leftToAmbient(
	{ text, at }: Namings,
	points: Record<string, RegExp>,
): boolean {
	const namings = at.filter(([name]) => points[name] !== undefined);
	return (
		namings.length > MOST_NAMINGS ||
		namings.some(
			([name, index]) => !points[name]?.test(callWritten(text, index)),
		)
	);
}

/**
 * Whether a program's text writes a grave call: at each place it
 * names a cloud program so, the words from the name to the end of what
 * it writes there, over the lines a list or a joined string runs on,
 * are read as that program's call and judged as the gate judges one.
 * So `delete` counts where it follows `gcloud` in a call, and not as a
 * word of the language. Text too long to read within the budget, or
 * that names cloud programs more than {@link MOST_NAMINGS} times,
 * counts, since nobody read it.
 */
function writesGraveCall(namings: Namings, budget: ReadBudget): boolean {
	const at = graveAt(namings, budget, 1);
	return at === "unread" || at.length > 0;
}

/**
 * Where in a program's text the grave calls it writes begin, the
 * first `most` of them, or that the text wasn't read: it is too long
 * to read within the budget, or names cloud programs more than
 * {@link MOST_NAMINGS} times.
 */
function graveAt(
	namings: Namings,
	budget: ReadBudget,
	most: number,
): readonly number[] | "unread" {
	if (namings.at.length > MOST_NAMINGS) return "unread";
	const found = withinBudget(() => {
		const at: number[] = [];
		for (const [, index] of namings.at) {
			if (at.length >= most) break;
			if (hasGraveCloudCall(callWritten(namings.text, index), budget))
				at.push(index);
		}
		return at;
	});
	return found ?? "unread";
}

/** Where a file's text writes grave calls, and the first as it was read. */
export interface GraveWritten {
	/** How many places in the text read as a grave call. */
	readonly places: number;
	/** The line the first is named on, counted from 1. */
	readonly line: number;
	/** The bare words read there as the call. */
	readonly words: string;
	/**
	 * Whether a name went uncounted in a comment, a docstring and a
	 * string only printed, as it does where the text was read so and
	 * what it prints is fed to nothing.
	 */
	readonly byPlace: boolean;
}

/**
 * The grave calls the text of the file at `path` writes, as {@link
 * programFindings}
 * reads them for a command that feeds what it prints on, or not
 * (`fed`): how many places read as one, the line the first names
 * its cloud program on, and the bare words read there as the call,
 * without the marks a sentence ends on, {@link MOST_SAID} characters
 * of them at most and marked where they are cut, and whether the
 * text was read by where it can't run a name. Nothing where it
 * writes none, and where the text wasn't read, which counts as grave
 * and stands on no line.
 */
export function graveWrittenAt(
	path: string,
	text: string,
	budget: ReadBudget,
	fed: boolean,
): GraveWritten | undefined {
	const namings = namingsIn(path, text, fed);
	const at = graveAt(namings, budget, MOST_NAMINGS);
	const first = at === "unread" ? undefined : at[0];
	if (at === "unread" || first === undefined) return undefined;
	const words = callWritten(namings.text, first).replace(/[^A-Za-z0-9]+$/, "");
	return {
		places: at.length,
		line: text.slice(0, first).split("\n").length,
		words: words.length > MOST_SAID ? `${words.slice(0, MOST_SAID)}…` : words,
		byPlace: namings.byPlace && !fed,
	};
}

/**
 * Whether `change` is worded whole as {@link programFindings} words
 * one of the script at `path`: such a file was judged by its text, as
 * {@link graveWrittenAt} reads it again. A call's own words stand
 * among the changes too and can open and end as one does, so before
 * its ending it must be five words: its opening's two, the one of
 * what ran it, `naming` and the one of the programs named. A call
 * shaped so hands its cloud program `naming` or `in` as its first
 * word.
 */
export function ofProgramScript(change: string, path: string): boolean {
	const ending = ` in ${path}${CALLS_UNREAD}`;
	if (!change.endsWith(ending)) return false;
	const said = change.slice(0, -ending.length).split(" ");
	return (
		said.length === 5 && change.startsWith(SCRIPT_BY) && said[3] === "naming"
	);
}

/**
 * The call a program's text writes from `at`, as bare words: its line,
 * and each next one while the line before ends as a list or a joined
 * string goes on, with every mark of the language taken for a space.
 */
function callWritten(text: string, at: number): string {
	const lines = text
		.slice(at, at + MOST_CALL_CHARS)
		.split("\n", MOST_CALL_LINES);
	const last = lines.findIndex((line) => !GOES_ON.test(line));
	return lines
		.slice(0, last < 0 ? lines.length : last + 1)
		.join(" ")
		.replace(/[^A-Za-z0-9_.:/=@%~-]+/g, " ");
}

/**
 * Whether `command` feeds what its programs print to another, by a
 * pipe, a substitution or a `>` to a file, so that a string one only
 * prints may be run.
 */
export function feedsOn(command: string): boolean {
	return FEEDS_ON.test(command);
}

/**
 * Whether the file at `path` is a program's read by its places, a
 * python or javascript one, and so no file that runs another: what
 * such a file prints goes where the command's own words send it.
 */
export function readsByPlace(path: string, text: string): boolean {
	return tongueOf(path, text) !== undefined;
}

/**
 * The program a file's first line hands it to, by its name alone:
 * past `env`, its flags and each `NAME=value`. Nothing where the
 * text opens with no such line.
 */
export function firstLineProgram(text: string): string | undefined {
	const line = /^#!\s*(.*)/.exec(text);
	if (line === null) return undefined;
	const words = (line[1] ?? "").split(/\s+/).filter((word) => word !== "");
	const first = programName(words[0] ?? "");
	if (first !== "env") return first;
	return programName(
		words
			.slice(1)
			.find((word) => !word.startsWith("-") && !/^[A-Za-z_]\w*=/.test(word)) ??
			"",
	);
}

/**
 * The text of the file at `path` with each place that can't be run
 * blanked, its lines and their lengths kept, by the language its
 * name's ending says, or with no ending its first line. Nothing for
 * another language's, and for a text not read for sure. Where what
 * it prints is `fed` to another, no string is taken to be only shown.
 */
function runnableIn(
	path: string,
	text: string,
	fed: boolean,
): string | undefined {
	const tongue = tongueOf(path, text);
	return tongue === undefined ? undefined : runnableRead(text, tongue, fed);
}

/** The language of the file at `path`, by its ending or its first line. */
function tongueOf(path: string, text: string): Tongue | undefined {
	const ending = /\.([A-Za-z]+)$/.exec(path)?.[1];
	if (ending === "py") return "python";
	if (ending !== undefined)
		return JAVASCRIPT_ENDS.test(ending) ? "javascript" : undefined;
	const program = firstLineProgram(text) ?? "";
	return BY_PROGRAM.find(([named]) => named.test(program))?.[1];
}

/** A span of a text, from its first character to past its last. */
type Span = readonly [number, number];

/**
 * A call of what prints: where its bracket opens, the plain strings
 * in it, and whether it is plain, so that all it is handed is only
 * shown. It is not once it holds a call that may do more than make
 * text, a string filled in or tagged, a value given a name, or a
 * `file=` that is no standard stream.
 */
interface Print {
	readonly from: number;
	readonly strings: Span[];
	plain: boolean;
}

/** A plain string python keeps under a name, and where the name stands. */
interface Kept {
	readonly name: string;
	readonly at: number;
	readonly span: Span;
}

/**
 * `text` read as `tongue`'s with what can't be run blanked, or
 * nothing where a string or a comment isn't closed where the language
 * ends it, or a name of what prints is given to something else. A
 * docstring is a string that is a statement alone at a line's start
 * outside brackets, which runs nothing. A string is only shown where
 * it stands in a plain call of what prints ({@link Print}), or is
 * kept under a name whose every other mention does ({@link
 * onlyShown}).
 */
function runnableRead(
	text: string,
	tongue: Tongue,
	fed: boolean,
): string | undefined {
	const python = tongue === "python";
	if ((python ? PYTHON_REBINDS : JAVASCRIPT_REBINDS).test(text))
		return undefined;
	const shows = python ? PYTHON_PRINTS : JAVASCRIPT_PRINTS;
	const prints = fed ? PRINTS_NOTHING : shows;
	const formats = python ? PYTHON_FORMATS : JAVASCRIPT_FORMATS;
	const kept: Kept[] = [];
	const shown: Span[] = [];
	const blanked: Span[] = [];
	// Each open bracket: the call of what prints it stands in, and whether it opens it.
	const open: { readonly print?: Print; readonly own: boolean }[] = [];
	const printing = (): Print | undefined => open[open.length - 1]?.print;
	// Where the statement in hand began, or -1 on a fresh line.
	let began = -1;
	let at = 0;
	// A first line that names the file's program is no code.
	if (text.startsWith("#!")) {
		at = lineEnd(text, 0);
		blanked.push([0, at]);
	}
	while (at < text.length) {
		const mark = text[at] ?? "";
		if (mark === "\n") {
			// A line's end starts a statement outside brackets, unless joined on.
			const joined = /\\\r?$/.test(text.slice(Math.max(0, at - 2), at));
			if (open.length === 0 && !joined) began = -1;
			at += 1;
		} else if (python ? mark === "#" : opensLineComment(text, at)) {
			const end = lineEnd(text, at);
			blanked.push([at, end]);
			at = end;
		} else if (!python && text.startsWith("/*", at)) {
			const end = text.indexOf("*/", at + 2);
			if (end < 0) return undefined;
			blanked.push([at, end + 2]);
			at = end + 2;
		} else if (!python && mark === "/" && mayOpenPattern(text, at)) {
			// A pattern's quotes and slashes are not the text's own.
			return undefined;
		} else if (mark === '"' || mark === "'" || (!python && mark === "`")) {
			const letters = python ? lettersBefore(text, at) : "";
			const end = stringEnd(text, at, python);
			if (end === undefined) return undefined;
			const quotes = text.startsWith(mark.repeat(3), at) && python ? 3 : 1;
			const inside = text.slice(at + quotes, end - quotes);
			const fills = python
				? /f/i.test(letters) && inside.includes("{")
				: mark === "`" && inside.includes("${");
			const first = at - letters.length;
			// A template a name stands hard before is a call of that name.
			const plain =
				!fills && !(mark === "`" && /[\w$)\]]/.test(text[at - 1] ?? ""));
			const starts = began === -1 || began === first;
			const ends = open.length === 0 && endsStatement(text, end);
			const within = printing();
			if (python && plain && starts && ends) blanked.push([first, end]);
			else if (within !== undefined && plain) within.strings.push([first, end]);
			else if (within !== undefined) within.plain = false;
			else if (python && plain && ends && began !== -1) {
				const named = /^([A-Za-z_]\w*)\s*=\s*$/.exec(text.slice(began, first));
				if (named?.[1] !== undefined)
					kept.push({ name: named[1], at: began, span: [first, end] });
			}
			if (began === -1) began = first;
			at = end;
		} else {
			const within = printing();
			if (mark === "(") {
				const name = called(text, at);
				// A bracket that groups, or a call that only makes text, shows still.
				const makes = name === "" ? groups(text, at) : formats.test(name);
				if (within !== undefined && !makes) within.plain = false;
				open.push(
					prints.test(name)
						? { print: { from: at, strings: [], plain: true }, own: true }
						: { print: within, own: false },
				);
			} else if (mark === "[" || mark === "{")
				open.push({ print: within, own: false });
			else if (")]}".includes(mark)) {
				const closed = open.pop();
				if (closed?.own && closed.print?.plain) {
					for (const one of closed.print.strings) blanked.push(one);
					shown.push([closed.print.from, at]);
				}
			} else if (within !== undefined && namesAgain(text, at, python))
				within.plain = false;
			if (began === -1 && !/\s/.test(mark)) began = at;
			at += 1;
		}
	}
	const once = blankedIn(text, blanked);
	const only = python ? onlyShown(once, kept, shown) : [];
	return only.length === 0 ? once : blankedIn(text, [...blanked, ...only]);
}

/**
 * Whether the bracket at `at` only groups what it holds: nothing
 * stands before it that it could be a call of.
 */
function groups(text: string, at: number): boolean {
	let before = at;
	while (before > 0 && /[ \t]/.test(text[before - 1] ?? "")) before -= 1;
	return !/[\w$.)\]'"`]/.test(text[before - 1] ?? "(");
}

/**
 * Whether the mark at `at`, among a print's words, gives what is
 * printed a second use: in python a `:=`, or a `file=` that names no
 * standard stream; in javascript any `=`, which may name a value.
 */
function namesAgain(text: string, at: number, python: boolean): boolean {
	if (!python) return text[at] === "=";
	if (text.startsWith(":=", at)) return true;
	return (
		text[at] === "f" &&
		!/[\w.]/.test(text[at - 1] ?? "") &&
		PRINTS_ELSEWHERE.test(text.slice(at, at + 40))
	);
}

/**
 * The strings among `kept` that are only shown: one that names a
 * cloud program, kept under a name the text mentions nowhere but
 * where it is set to a plain string and inside `shown`, the plain
 * calls of what prints, at least once there. None where the text
 * reaches names without writing them, and none past {@link
 * MOST_KEPT}, since the text is a stranger's. `text` has its
 * comments and docstrings blanked, so a mention there is none.
 */
function onlyShown(
	text: string,
	kept: readonly Kept[],
	shown: readonly Span[],
): Span[] {
	const naming = kept.filter(
		({ span }) => text.slice(...span).search(NAMES_CLOUD_PROGRAM) >= 0,
	);
	if (naming.length === 0 || naming.length > MOST_KEPT) return [];
	if (REACHES_NAMES.test(text)) return [];
	const sets = new Set(kept.map(({ name, at }) => `${name} ${at}`));
	const printed = new Uint8Array(text.length);
	for (const [from, to] of shown) printed.fill(1, from, to);
	return naming
		.filter(({ name }) => {
			const mentions = Array.from(
				text.matchAll(new RegExp(`(?<!\\w)${name}(?!\\w)`, "g")),
				(mention) => mention.index,
			).filter((at) => !sets.has(`${name} ${at}`));
			return mentions.length > 0 && mentions.every((at) => printed[at] === 1);
		})
		.map(({ span }) => span);
}

/** Whether nothing but a comment follows `at` in its statement. */
function endsStatement(text: string, at: number): boolean {
	let next = at;
	while (text[next] === " " || text[next] === "\t") next += 1;
	const mark = text[next];
	return mark === undefined || "\r\n#;".includes(mark);
}

/** Where the line that holds `at` ends, before its line feed. */
function lineEnd(text: string, at: number): number {
	const end = text.indexOf("\n", at);
	return end < 0 ? text.length : end;
}

/**
 * Whether a javascript comment opens at `at`: a `//`, but one a
 * backslash stands before, which a pattern writes for a slash.
 */
function opensLineComment(text: string, at: number): boolean {
	return text.startsWith("//", at) && text[at - 1] !== "\\";
}

/**
 * Whether the `/` at `at` of a javascript text may open a pattern
 * and not divide: nothing that names or closes a value stands before
 * it, or a word that hands a value on does.
 */
function mayOpenPattern(text: string, at: number): boolean {
	const before = text.slice(Math.max(0, at - MOST_BEFORE), at).trimEnd();
	return !/[\w$)\]]$/.test(before) || HANDS_ON.test(before);
}

/** The letters python reads a string by, written before its quote at `at`. */
function lettersBefore(text: string, at: number): string {
	const letters = /(?<![\w.])[rbuf]{1,2}$/i.exec(
		text.slice(Math.max(0, at - 3), at),
	);
	return letters?.[0] ?? "";
}

/** The name called by the bracket at `at`, with the names it is reached through. */
function called(text: string, at: number): string {
	return /[\w.$]*$/.exec(text.slice(Math.max(0, at - 80), at))?.[0] ?? "";
}

/**
 * Where the string that opens at `at` ends, past its last quote: at
 * the next quote like its own that no backslash stands before, three
 * of them for python's three. Nothing where it is never closed, or
 * where one that can't run over lines meets a line's end.
 */
function stringEnd(
	text: string,
	at: number,
	python: boolean,
): number | undefined {
	const quote = text[at] ?? "";
	const three = python && text.startsWith(quote.repeat(3), at);
	const closes = three ? quote.repeat(3) : quote;
	const lines = three || quote === "`";
	let end = at + closes.length;
	while (end < text.length) {
		const mark = text[end];
		if (mark === "\\") end += 2;
		else if (mark === "\n" && !lines) return undefined;
		else if (text.startsWith(closes, end)) return end + closes.length;
		else end += 1;
	}
	return undefined;
}

/** `text` with each of `spans` blanked, its line feeds kept. */
function blankedIn(text: string, spans: readonly Span[]): string {
	let made = "";
	let from = 0;
	for (const [start, end] of [...spans].sort((one, next) => one[0] - next[0])) {
		made += text.slice(from, start);
		made += text.slice(start, end).replace(/[^\n]/g, " ");
		from = end;
	}
	return made + text.slice(from);
}
