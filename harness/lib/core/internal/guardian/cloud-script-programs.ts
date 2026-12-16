/**
 * A script file the production cloud gate can't read as calls: a
 * program's, or a shell's too long to read within the budget. It is
 * judged by what its text names where it may run it.
 *
 * A text names a cloud program in places that run nothing: a
 * comment, a docstring, a string handed to `print`, the middle of a
 * sentence. A command that ran a program which only wrote out a page
 * naming a grave call was held for it. So python and javascript are
 * read in one pass into code, comments and strings, and a name counts
 * where it may be run: any word of the code, and in a string the
 * first word of a command, which the first word of an argument
 * list's own string is.
 *
 * It is a reader for a slip, and reads less than each language does.
 * Where it isn't sure of a text (a quote left open at a line's end, a
 * string or a comment never closed, another language) every name
 * counts wherever it stands, as it did. It takes a call a program
 * only builds for one it runs: a string that opens with the program,
 * a list that does, a line of a page that does. It does not see a
 * program run in one string behind a program it knows no wrapper by
 * (`ssh host gcloud ...`, `docker run image gcloud ...`), a string
 * printed and run both, a javascript pattern or a template inside a
 * template whose quote or `//` it takes for the text's own, or a file
 * whose name says one language and whose text is another's.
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

/** Words before a command's own program that only set its run up. */
const SETS_UP =
	/^([A-Za-z_]\w*=.*|-.*|\d+(\.\d+)?[smhd]?|sudo|doas|env|timeout|stdbuf|time|nice|ionice|nohup|exec|command|setsid|xargs|watch|if|then|elif|else|do|while|until)$/;

/** Marks in a string past which a command starts. */
const STARTS_COMMAND = "\n\r;&|`'\"";

/** Marks that end a word of a command in a string. */
const ENDS_WORD = /[\s;&|`'"(){}]/;

/** How many words before a name are read back for a command's start. */
const MOST_BEFORE = 32;

/** How many characters before a name are read back for it. */
const MOST_BACK = 400;

/** A program's text as its calls are read, and where it names a cloud program to run. */
interface Namings {
	/** The text calls are read from: its comments and printed strings blanked, where read. */
	readonly text: string;
	/** Whether the text was read into places, so that not every naming counts. */
	readonly byPlace: boolean;
	/** Each cloud program named where it may be run, by where its name starts. */
	readonly at: readonly (readonly [string, number])[];
}

/**
 * Where the text of the file at `path` names a cloud program it may
 * run ({@link mayRun}), and the text its calls are read from. A text
 * not read into places counts every naming, as it stands.
 */
function namingsIn(path: string, text: string): Namings {
	const places = placesOf(path, text);
	const from = places?.text ?? text;
	const at = Array.from(from.matchAll(NAMES_CLOUD_PROGRAM))
		.filter((naming) => places === undefined || mayRun(places, naming.index))
		.map((naming): [string, number] => [naming[1] ?? "", naming.index]);
	return { text: from, byPlace: places !== undefined, at };
}

/**
 * What a program's script does to production, as far as its text
 * says: nothing unless it names a cloud program where it may run it
 * ({@link namingsIn}) and a production project is named anywhere in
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
	const namings = namingsIn(run.path, text);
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
 * names a cloud program to run, the words from the name to the end of what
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
	 * Whether a name counted only where the file may run it, and not
	 * in a comment, a docstring, a printed string or mid-sentence.
	 */
	readonly byPlace: boolean;
}

/**
 * The grave calls the text of the file at `path` writes, as {@link
 * programFindings}
 * reads them: how many places read as one, the line the first names
 * its cloud program on, and the bare words read there as the call,
 * without the marks a sentence ends on, {@link MOST_SAID} characters
 * of them at most and marked where they are cut, and whether the
 * text was read by where it may run a name. Nothing where it
 * writes none, and where the text wasn't read, which counts as grave
 * and stands on no line.
 */
export function graveWrittenAt(
	path: string,
	text: string,
	budget: ReadBudget,
): GraveWritten | undefined {
	const namings = namingsIn(path, text);
	const at = graveAt(namings, budget, MOST_NAMINGS);
	const first = at === "unread" ? undefined : at[0];
	if (at === "unread" || first === undefined) return undefined;
	const words = callWritten(namings.text, first).replace(/[^A-Za-z0-9]+$/, "");
	return {
		places: at.length,
		line: text.slice(0, first).split("\n").length,
		words: words.length > MOST_SAID ? `${words.slice(0, MOST_SAID)}…` : words,
		byPlace: namings.byPlace,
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

/** A program's text read into the places where a word may be run. */
interface Places {
	/**
	 * The text with each comment, docstring and printed string blanked,
	 * its lines and their lengths kept.
	 */
	readonly text: string;
	/** Each string kept, from its first character to past its last, in order. */
	readonly strings: readonly (readonly [number, number])[];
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
 * The places of the file at `path` whose text is `text`, by the
 * language its name's ending says, or with no ending its first line.
 * Nothing for another language's, and for a text not read for sure.
 */
function placesOf(path: string, text: string): Places | undefined {
	const tongue = tongueOf(path, text);
	return tongue === undefined ? undefined : placesRead(text, tongue);
}

/**
 * Whether a word that starts at `at` in `places`' text may be run
 * there: it stands in the code, or is the command word of its string.
 */
function mayRun(places: Places, at: number): boolean {
	const within = stringAt(places.strings, at);
	return within === undefined || startsCommand(places.text, within[0], at);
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

/** The string among `strings` that holds `at`, found by halving. */
function stringAt(
	strings: Places["strings"],
	at: number,
): readonly [number, number] | undefined {
	let low = 0;
	let high = strings.length - 1;
	while (low <= high) {
		const middle = (low + high) >> 1;
		const one = strings[middle];
		if (one === undefined) return undefined;
		if (at < one[0]) high = middle - 1;
		else if (at >= one[1]) low = middle + 1;
		else return one;
	}
	return undefined;
}

/**
 * Whether the word at `at` is where a command's program stands in the
 * string that opens at `opens`: the string's first word, or the first
 * past a mark that starts a command, with nothing before it there but
 * words that set a run up, a flag's own word among them. A bracket or
 * a brace that opens before it counts where it stands so itself, and
 * one that closes there is taken to end a word that sets up. Past
 * {@link MOST_BEFORE} words or {@link MOST_BACK} characters read
 * back it is taken to, since the text is a stranger's.
 */
function startsCommand(text: string, opens: number, at: number): boolean {
	const from = Math.max(opens, at - MOST_BACK);
	let end = at;
	// The name's own word: a path may stand before it.
	while (end > from && /[\w./~+-]/.test(text[end - 1] ?? "")) end -= 1;
	const blanks = (): void => {
		while (end > from && (text[end - 1] === " " || text[end - 1] === "\t"))
			end -= 1;
	};
	const word = (): string => {
		const last = end;
		while (end > from && !ENDS_WORD.test(text[end - 1] ?? "")) end -= 1;
		return text.slice(end, last);
	};
	for (let read = 0; read < MOST_BEFORE; read += 1) {
		blanks();
		if (end === from) return true;
		const mark = text[end - 1] ?? "";
		if (STARTS_COMMAND.includes(mark)) return true;
		if (mark === "(" || mark === "{") {
			end -= 1;
			// What a `$(`, `<(` or `>(` holds is a command of its own.
			if (mark === "(" && /[$<>]/.test(text[end - 1] ?? "")) return true;
			if (text[end - 1] === "$") end -= 1;
			continue;
		}
		const before = word();
		// No word of letters: what a bracket closed, or a blank of another kind.
		if (before === "") return true;
		if (SETS_UP.test(before)) continue;
		// A plain word a flag holds sets the run up as the flag does.
		blanks();
		if (!word().startsWith("-")) return false;
	}
	return true;
}

/**
 * An open bracket of the code, and whether a string in it is only
 * shown: the bracket is a call's of what prints, and nothing stands
 * in it yet but strings, commas and what joins two strings.
 */
interface Open {
	shows: boolean;
}

/**
 * `text` read as `tongue`'s into its places, or nothing where a
 * string or a comment isn't closed where the language ends it. A
 * docstring is a string that is a statement alone at a line's start
 * outside brackets, which runs nothing.
 */
function placesRead(text: string, tongue: Tongue): Places | undefined {
	const python = tongue === "python";
	const prints = python ? PYTHON_PRINTS : JAVASCRIPT_PRINTS;
	const kept: [number, number][] = [];
	const blanked: [number, number][] = [];
	const open: Open[] = [];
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
			const alone =
				python &&
				open.length === 0 &&
				(began === -1 || began === first) &&
				endsStatement(text, end);
			const shown = open[open.length - 1]?.shows === true;
			if (!fills && (alone || shown)) blanked.push([first, end]);
			else kept.push([at + quotes, end - quotes]);
			if (began === -1) began = first;
			at = end;
		} else {
			const inner = open[open.length - 1];
			// Code among a call's words: a string past it may be run there.
			const words = /[\s,+]/.test(mark) || (python && lettersAt(text, at));
			if (inner !== undefined && !words) inner.shows = false;
			if ("([{".includes(mark))
				open.push({ shows: mark === "(" && prints.test(called(text, at)) });
			else if (")]}".includes(mark)) open.pop();
			if (began === -1 && !/\s/.test(mark)) began = at;
			at += 1;
		}
	}
	return { text: blankedIn(text, blanked), strings: kept };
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

/** The letters python reads a string by, written before its quote at `at`. */
function lettersBefore(text: string, at: number): string {
	const letters = /(?<![\w.])[rbuf]{1,2}$/i.exec(
		text.slice(Math.max(0, at - 3), at),
	);
	return letters?.[0] ?? "";
}

/** Whether the letter at `at` is one python reads the string after it by. */
function lettersAt(text: string, at: number): boolean {
	let quote = at;
	while (quote < at + 2 && /[rbuf]/i.test(text[quote] ?? "")) quote += 1;
	const opens = text[quote] === '"' || text[quote] === "'";
	return opens && lettersBefore(text, quote).length >= quote - at;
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
function blankedIn(text: string, spans: readonly [number, number][]): string {
	let made = "";
	let from = 0;
	for (const [start, end] of spans) {
		made += text.slice(from, start);
		made += text.slice(start, end).replace(/[^\n]/g, " ");
		from = end;
	}
	return made + text.slice(from);
}
