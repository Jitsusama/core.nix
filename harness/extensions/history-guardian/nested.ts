/**
 * Where a command line stops being plain steps.
 *
 * A step that keeps a copy goes before a git command only where the
 * command is a step of the line itself (`aside.ts`). The command
 * model reads no nesting: it answers that a line holds a
 * substitution, a group or a loop somewhere and no more, so a
 * forced branch delete was refused for a variable set from a
 * substitution six commands before it, and the whole line with it.
 *
 * This reads where each such part begins and ends, so the commands
 * outside every one of them are known to be the line's own steps:
 * a substitution (`$(...)`, backticks, `<(...)`, `${ ...; }`), a
 * subshell, a brace group, and a block of control flow from its `if`, `for`,
 * `while`, `until`, `case` or `select` to the `fi`, `done` or `esac`
 * that ends it. Quoted text, comments and heredoc bodies are read
 * past, but for a substitution inside double quotes, which runs.
 *
 * It errs one way. Where the brackets or the keywords don't pair up
 * as written, the whole line is answered as one part, and a part
 * never closed runs to the line's end: a command is then read as
 * inside one, and takes no step, rather than as a step it may not
 * be.
 */

import type { CommandLine, Span } from "../../lib/command/index.ts";

/** A part of a line that is not its own plain steps. */
export interface Nested extends Span {
	/**
	 * Which shell runs it: one of its own, which a `cd` inside never
	 * leaves, or the line's, as a brace group and control flow do.
	 */
	readonly shell: "own" | "same";
}

/** What is open at a point of the line, and where it opened. */
interface Frame {
	readonly kind: "paren" | "tick" | "brace" | "quote";
	readonly start: number;
}

/** What opens a block of control flow, and what ends one. */
const OPENS = new Set(["if", "for", "while", "until", "case", "select"]);
const ENDS = new Set(["fi", "done", "esac"]);

/** What stands only inside a block, between its opening and its end. */
const INSIDE = new Set(["then", "else", "elif", "do"]);

/** What may stand before a command's own first word. */
const BEFORE_A_COMMAND = new Set([...INSIDE, "!", "time"]);

/** What a word starts after. */
const BREAKS_A_WORD = new Set([" ", "\t", "\n", ";", "&", "|", "("]);

/** What a command starts after, spaces aside. */
const ENDS_A_COMMAND = new Set(["\n", ";", "&", "|", "("]);

/** What may follow a `}` that ends a group, one in double quotes included. */
const AFTER_A_GROUP = new Set([
	undefined,
	" ",
	"\t",
	"\n",
	";",
	"&",
	"|",
	")",
	'"',
]);

/**
 * Every part of `line` that is not its own plain steps, each from
 * where it opens to where it closes. A command that overlaps none of
 * them is a step of the line itself.
 */
export function nestedSpans(line: CommandLine): readonly Nested[] {
	const whole: Nested[] = [
		{ start: 0, end: line.source.length, shell: "same" },
	];
	const read = bracketedSpans(line);
	if (read === null) return whole;
	const blocks = blockSpans(line, [...read.spans, ...read.comments]);
	return blocks === null ? whole : [...read.spans, ...blocks];
}

/**
 * The comments of `line`, each from its `#` to where it ends, or none
 * where a bracket of the line pairs with nothing.
 */
export function commentSpans(line: CommandLine): readonly Span[] {
	return bracketedSpans(line)?.comments ?? [];
}

/**
 * Whether a bracket or a keyword of `line` pairs with nothing, so
 * that the whole of it is answered as one part.
 */
export function unpaired(line: CommandLine): boolean {
	const read = bracketedSpans(line);
	if (read === null) return true;
	return blockSpans(line, [...read.spans, ...read.comments]) === null;
}

/** Whether two ranges share any of the line. */
export const overlaps = (a: Span, b: Span) =>
	a.start < b.end && b.start < a.end;

/**
 * The substitutions, subshells and brace groups of a line, outermost
 * only, with its comments beside them, or nothing where a `)` closes
 * what was never opened: a `case` pattern, or a line misread.
 */
function bracketedSpans(
	line: CommandLine,
): { readonly spans: Nested[]; readonly comments: Span[] } | null {
	const { source } = line;
	const bodies = line.commands.flatMap(({ heredoc }) =>
		heredoc ? [heredoc.bodySpan] : [],
	);
	const spans: Nested[] = [];
	const comments: Span[] = [];
	const open: Frame[] = [];
	const close = (end: number) => {
		const frame = open.pop();
		if (frame === undefined || frame.kind === "quote") return;
		if (open.some(({ kind }) => kind !== "quote")) return;
		const shell = frame.kind === "brace" ? "same" : "own";
		spans.push({ start: frame.start, end, shell });
	};
	let wordStart = true;
	// Whether a word here would be a command's first: a `}` ends a
	// group only there, and is a word like any other after `echo`.
	let commandStart = true;
	let i = 0;
	while (i < source.length) {
		const ch = source[i];
		const top = open.at(-1)?.kind;
		if (top === "quote") {
			if (ch === "\\") i += 2;
			else if (ch === '"') close(++i);
			else if (ch === "$" && source[i + 1] === "(") {
				open.push({ kind: "paren", start: i });
				i += 2;
				wordStart = true;
				commandStart = true;
			} else if (ch === "$" && opensGroup(source, i + 1)) {
				open.push({ kind: "brace", start: i });
				i += 2;
				wordStart = true;
				commandStart = true;
			} else if (ch === "`") open.push({ kind: "tick", start: i++ });
			else i += 1;
			continue;
		}
		const body = bodies.find(({ start, end }) => i >= start && i < end);
		if (body) {
			i = body.end;
			continue;
		}
		const startsWord = wordStart;
		const startsCommand = commandStart;
		wordStart = ch !== undefined && BREAKS_A_WORD.has(ch);
		if (ch !== " " && ch !== "\t") {
			commandStart = ch !== undefined && ENDS_A_COMMAND.has(ch);
		}
		if (ch === "\\") i += 2;
		else if (ch === "'") i = pastSingleQuoted(source, i);
		else if (ch === '"') open.push({ kind: "quote", start: i++ });
		else if (ch === "#" && startsWord) {
			const end = endOfComment(source, i, top === "tick");
			comments.push({ start: i, end });
			i = end;
			wordStart = true;
		} else if (ch === "`") {
			if (top === "tick") close(++i);
			else open.push({ kind: "tick", start: i++ });
		} else if (ch === "(") {
			const before = source[i - 1];
			const led = before === "$" || before === "<" || before === ">";
			open.push({ kind: "paren", start: led ? i - 1 : i });
			i += 1;
		} else if (ch === ")") {
			if (top !== "paren") return null;
			close(++i);
		} else if (opensGroup(source, i)) {
			open.push({ kind: "brace", start: source[i - 1] === "$" ? i - 1 : i });
			i += 1;
			wordStart = true;
			commandStart = true;
		} else if (
			ch === "}" &&
			startsCommand &&
			top === "brace" &&
			AFTER_A_GROUP.has(source[i + 1])
		) {
			close(++i);
		} else i += 1;
	}
	const unclosed = open.find(({ kind }) => kind !== "quote");
	if (unclosed) {
		const shell = unclosed.kind === "brace" ? "same" : "own";
		spans.push({ start: unclosed.start, end: source.length, shell });
	}
	return { spans, comments };
}

/**
 * The blocks of control flow of a line, outermost only, read from
 * the commands that start outside every range in `unread`: a
 * bracketed part, or a comment. Nothing where a keyword ends or
 * continues a block none opened.
 */
function blockSpans(
	line: CommandLine,
	unread: readonly Span[],
): Nested[] | null {
	const spans: Nested[] = [];
	let depth = 0;
	let start = 0;
	for (const { argv, span } of line.commands) {
		const [first] = argv;
		if (first === undefined) continue;
		const at = { start: first.span.start, end: first.span.start + 1 };
		if (unread.some((part) => overlaps(part, at))) continue;
		const lead = first.text;
		const word = argv.find(({ text }) => !BEFORE_A_COMMAND.has(text))?.text;
		if (depth === 0 && INSIDE.has(lead)) return null;
		if (word !== undefined && OPENS.has(word)) {
			if (depth === 0) start = span.start;
			depth += 1;
		} else if (ENDS.has(lead)) {
			if (depth === 0) return null;
			depth -= 1;
			if (depth === 0) spans.push({ start, end: span.end, shell: "same" });
		}
	}
	if (depth > 0) {
		spans.push({ start, end: line.source.length, shell: "same" });
	}
	return spans;
}

/**
 * Whether the `{` at `i` opens a group of commands: one followed by
 * a space, wherever it stands, so that the braces bash runs commands
 * in as a substitution (`${ make; }`, `${| make; }`) are read with a
 * group's, and a brace that only looks like one errs toward a part.
 */
function opensGroup(source: string, i: number): boolean {
	if (source[i] !== "{") return false;
	const next = source[i + 1];
	if (next === " " || next === "\t" || next === "\n") return true;
	return next === "|" && source[i - 1] === "$";
}

/** The index past the single-quoted text that opens at `i`. */
function pastSingleQuoted(source: string, i: number): number {
	const end = source.indexOf("'", i + 1);
	return end < 0 ? source.length : end + 1;
}

/**
 * The index a comment that opens at `i` ends at: its line's end, or
 * inside backticks the backtick that closes them, if that comes first.
 */
function endOfComment(source: string, i: number, inTicks: boolean): number {
	const line = source.indexOf("\n", i);
	const end = line < 0 ? source.length : line;
	if (!inTicks) return end;
	const tick = source.indexOf("`", i);
	return tick < 0 || tick > end ? end : tick;
}
