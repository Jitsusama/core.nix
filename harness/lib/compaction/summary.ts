/**
 * The compaction summary, asked of the conversation itself.
 *
 * pi's summariser serialises the conversation to text, truncating
 * every tool result to 2,000 characters, and sends it under its own
 * system prompt with prompt caching switched off. So a compaction pays
 * full input price for about half of what it summarises, and the model
 * writing the checkpoint never sees the other half. This module holds
 * the parts of the other way: close the conversation exactly as the
 * session last sent it with one more message asking for the summary.
 * The prefix is then a cache read, a twentieth of the input price on
 * Opus 5.5, and the model reads every token it is summarising.
 *
 * The checkpoint format is pi's, word for word where it can be, so a
 * summary written this way reads like any other to what comes after.
 * The departures come with its length: told how much it replaces, the
 * summary is asked for about a tenth of that rather than to keep each
 * section concise, which answered more about the compacted part of a
 * session without answering more of it wrongly. A sized summary also
 * folds the one before it by carrying what still holds rather than
 * compressing it again, and by letting the latest state win.
 *
 * A summary may be asked one thing more, on a last line of its own:
 * the kind of work the stretch it covers has mostly been. The model
 * writing it has just read every step of that stretch, so the line
 * costs a few tokens of output and no request, and it is taken off
 * before the summary is kept ({@link takeKindLine}).
 */

/**
 * The line a summary written from the whole conversation opens with.
 * It describes the state at the end, yet sits before the messages kept
 * after it, so without this a reader could take those messages for
 * what happened next rather than what the summary already covers.
 */
export const SUMMARY_SPAN =
	"[This summary describes the state at the end of the conversation it replaces, so it already covers the most recent messages, which follow it verbatim.]";

/** Options that shape the closing instruction. */
export interface SummaryInstructionOptions {
	/** Whether the conversation opens with an earlier compaction's summary. */
	readonly hasPreviousSummary: boolean;
	/** Extra focus from a manual /compact or another extension. */
	readonly customInstructions?: string;
	/**
	 * What the summary replaces and may spend, which sizes it. Without
	 * this the summary is asked to keep each section concise, as pi asks.
	 */
	readonly length?: SummaryLength;
	/**
	 * What each kind of work means, where the summary is to end on a
	 * line naming the kind its stretch has mostly been. Without this no
	 * line is asked for and the instruction is as it was before one.
	 */
	readonly kinds?: string;
}

/** What a summary's length is sized from. */
export interface SummaryLength {
	/**
	 * pi's own estimate (`estimateTokens`, four characters a token) of
	 * the messages the summary replaces, an earlier summary included.
	 * The share below was measured against this estimate, which runs at
	 * about half a real token count, so a real count would ask for twice
	 * what was tested.
	 */
	readonly replacedTokens: number;
	/** The most output the summary may take, thinking included. */
	readonly maxOutputTokens: number;
	/** The most the summary is asked for, however much it replaces. */
	readonly ceilingTokens?: number;
	/**
	 * An earlier try stopped at its output cap: half the size is asked
	 * for, as a limit, leaving the rest of the cap for thinking.
	 */
	readonly halved?: boolean;
}

/**
 * The share of what it replaces a summary is asked to take. A tenth
 * lifted continuation answers from 0.556 to 0.640 against the concise
 * line, and from 0.647 to 0.711 beside excerpts, with fewer questions
 * answered wrongly or not at all; a twentieth gained about two thirds
 * of that.
 */
const SUMMARY_SHARE_OF_REPLACED = 0.1;

/** The shortest summary asked for, however little it replaces. */
const MIN_SUMMARY_TARGET_TOKENS = 2_000;

/**
 * The share of the output limit a summary may be asked to fill. The
 * model thought for about as long as it wrote, so this leaves the rest
 * of the limit for thinking rather than letting a long context ask for
 * a summary the cap would cut off.
 */
const TARGET_SHARE_OF_OUTPUT = 0.4;

/** Counts are said to the hundred, so the request reads as a size and not a quota. */
const ROUNDING = 100;

/** About how many words a token is in English prose. */
const WORDS_PER_TOKEN = 0.75;

/** What the model's reply has to show to become a checkpoint. */
export interface SummaryReply {
	readonly stopReason: string;
	readonly errorMessage?: string;
	readonly content: ReadonlyArray<{
		readonly type: string;
		readonly text?: string;
	}>;
}

/** A summary ready to persist, or why it cannot be. */
export type SummaryOutcome =
	| { ok: true; text: string }
	| { ok: false; reason: string };

/** The files a compaction saw, as pi's preparation records them. */
export interface FileOperations {
	readonly read: ReadonlySet<string>;
	readonly edited: ReadonlySet<string>;
	readonly written: ReadonlySet<string>;
}

/** pi's closing line, which a sized summary replaces. */
const CONCISE =
	"Keep each section concise. Preserve exact file paths, function names, and error messages.";

const FORMAT = `Use this EXACT format:

## Goal
[What is the user trying to accomplish? Can be multiple items if the session covers different tasks.]

## Constraints & Preferences
- [Any constraints, preferences, or requirements mentioned by user]
- [Or "(none)" if none were mentioned]

## Progress
### Done
- [x] [Completed tasks/changes]

### In Progress
- [ ] [Current work]

### Blocked
- [Issues preventing progress, if any]

## Key Decisions
- **[Decision]**: [Brief rationale]

## Next Steps
1. [Ordered list of what should happen next]

## Critical Context
- [Any data, examples, or references needed to continue]
- [Or "(none)" if not applicable]

${CONCISE}`;

const FOLD_PREVIOUS = `The conversation above begins with a summary of earlier history. Fold it into the new summary:
- PRESERVE all existing information from that summary that still matters
- ADD new progress, decisions, and context from the messages after it
- UPDATE the Progress section: move items from "In Progress" to "Done" when completed
- UPDATE "Next Steps" based on what was accomplished
- If something is no longer relevant, you may remove it`;

/** What a sized fold says in its own way; the rest both folds share, so an edit can't split the trial's halves by accident. */
interface FoldWords {
	readonly how: string;
	readonly carry: string;
	readonly finished: string;
	readonly remove: string;
}

/** A sized fold's instruction, from the words that set it apart. */
function sizedFold(words: FoldWords): string {
	return [
		`The conversation above begins with a summary of earlier history. It describes the state at the point it was written, not now. Fold it into the new summary ${words.how}:`,
		"- Check each item in it against the messages after it before carrying it.",
		`- ${words.carry}`,
		"- When the messages after it changed, corrected, replaced or reversed something, write only the latest state as current. Mention the earlier one, if at all, only as what it replaced. Never leave an earlier blocker, plan, stance or instruction standing in In Progress, Blocked, Next Steps or Critical Context once a later message superseded it.",
		`- When something it lists has since been finished, ${words.finished}.`,
		`- ${words.remove}`,
		"- ADD the new progress, decisions and context from the messages after it, and give the user's latest instructions in their own terms.",
	].join("\n");
}

/**
 * How a sized summary folds the one before it. pi's words let each fold
 * compress what it carries again, so a specific kept twice is lost on
 * the third. Asking to carry every specific in its own words lost them
 * less, but carried superseded state forward as current too: an
 * earlier blocker, an earlier stance, a list missing its newest item.
 * So this dates the earlier summary and makes the latest state win
 * everywhere a successor acts from. Over three folds in a row, beside
 * excerpts, it answered 0.727 against 0.684 for pi's words with the
 * same sizing, with 10 answers wrong against 17.5.
 */
const FOLD_CARRY = sizedFold({
	how: "without compressing it again",
	carry:
		"CARRY every specific that still holds forward in its own words: file paths, commands, numbers, names, identifiers, decisions with their reasons, and standing instructions. Do not shorten or merge them; a later fold cannot recover what this one drops.",
	finished: "move it to Done and keep how it ended",
	remove: "Remove only what is now clearly irrelevant to the work ahead.",
});

/**
 * How a fold under a ceiling that binds carries the summary before it.
 * Carrying every specific unshortened outweighed the size asked: held
 * to 6,000 tokens, folds on 12 November 2026 still wrote 8k to 21k. So
 * under a ceiling a fold keeps what the work ahead depends on, and
 * shortens what is finished before what is open.
 */
const FOLD_HELD = sizedFold({
	how: "within the limit below",
	carry:
		"CARRY forward, in their own words, the specifics the work ahead still depends on: file paths, commands, numbers, names, identifiers, decisions with their reasons, and standing instructions. When the limit forces a choice, shorten what is finished before what is open, and never drop a standing instruction.",
	finished: "move it to Done in one line saying how it ended",
	remove: "Remove what the work ahead no longer needs.",
});

/** The instruction that closes the conversation and asks for its summary. */
export function summaryInstruction(options: SummaryInstructionOptions): string {
	const parts = [
		"[This message is from the harness, not the user.] The session is being compacted: the conversation above will be replaced by a summary you write now, and the most recent messages will be kept verbatim after it. Stop work on the task. Do not call any tool and do not continue the conversation. Write a structured context checkpoint summary that you will use to continue the work.",
	];
	if (options.hasPreviousSummary) {
		parts.push(foldFor(options.length));
	}
	parts.push(
		options.length
			? FORMAT.replace(
					CONCISE,
					lengthLine(options.length, options.hasPreviousSummary),
				)
			: FORMAT,
	);
	if (options.customInstructions) {
		parts.push(`Additional focus: ${options.customInstructions}`);
	}
	if (options.kinds === undefined) {
		parts.push("Reply with the summary only.");
	} else {
		parts.push(
			kindAsked(options.hasPreviousSummary, options.kinds),
			"Reply with the summary and that line only.",
		);
	}
	return parts.join("\n\n");
}

/**
 * The paragraph asking for the kind line, worded as it was measured:
 * over one week's real compactions, the model a session started on a
 * lesser role runs on named the move right at 185 of 210 of them. It
 * asks of the stretch since the last summary, which is the stretch
 * this summary is about, and not of the work ahead, which was named
 * no better.
 */
function kindAsked(folding: boolean, kinds: string): string {
	const since = folding
		? "the summary this conversation opens with"
		: "this conversation began";
	return `After the summary, on a last line of its own, name the kind the work since ${since} has mostly been, judged by where its steps went and not by what the session was started for, as \`Kind of work: <kind>\`. The kinds: ${kinds}`;
}

/**
 * A line that opens with the kind line's label, and what follows the
 * label on it. The model's dressing is let by: a list, quote or
 * heading mark, code marks or bold before the label, bold closed
 * between it and its colon, and the label in any case. Each run is
 * bounded, so a line of any length is read once over.
 */
const KIND_LABEL =
	/^[^\p{L}\p{N}]{0,16}kind of work[^\p{L}\p{N}:]{0,8}:(.*)$/iu;

/**
 * A kind's word as it was measured, one word in small letters, within
 * what dresses it on its line: code marks or bold, and a stop after.
 */
const KIND_WORD = /^[`*_ \t]{0,16}([a-z]+)[`*_. \t]{0,16}$/u;

/** A line that opens or closes a fenced block and holds nothing else. */
const FENCE = /^\s{0,8}`{3,8}[\w-]{0,16}\s{0,8}$/u;

/**
 * How many of a reply's last lines its kind line is read from. The
 * line is asked for last, and a model may close a fence or add a
 * sentence after it; one further up is no answer to trust a model
 * change to.
 */
const KIND_TAIL_LINES = 6;

/** A summary less its kind line, and the word the line named. */
export interface KindLineTaken {
	/** The summary, whole where it holds no kind line. */
	readonly summary: string;
	/** The one word the line named; nothing where it named none. */
	readonly word?: string;
}

/**
 * Take the kind line off a summary's text and say the word it named.
 * Every line that opens with the label goes, wherever it stands and
 * whatever it names, with a fence that holds it alone: the line is an
 * answer to the harness and no part of the checkpoint, and one left
 * in would be in the summary the next is folded from. The word is
 * read from the last such line, where that is among the reply's last
 * few; whether it is a kind is its caller's to say. A text that holds
 * no such line is given back as it came.
 */
export function takeKindLine(text: string): KindLineTaken {
	const lines = text.trimEnd().split("\n");
	const gone = new Set<number>();
	let last = -1;
	let said = "";
	for (const [at, line] of lines.entries()) {
		const labelled = KIND_LABEL.exec(line);
		if (labelled === null) continue;
		gone.add(at);
		last = at;
		said = labelled[1] ?? "";
		const after = lines[at + 1];
		if (
			after !== undefined &&
			FENCE.test(lines[at - 1] ?? "") &&
			FENCE.test(after)
		) {
			gone.add(at - 1).add(at + 1);
		}
	}
	if (last < 0) return { summary: text };
	const summary = lines
		.filter((_line, at) => !gone.has(at))
		.join("\n")
		.trimEnd();
	const word =
		last >= lines.length - KIND_TAIL_LINES
			? KIND_WORD.exec(said)?.[1]
			: undefined;
	return word === undefined ? { summary } : { summary, word };
}

/** How a fold carries the summary before it: pi's way unsized, held under a ceiling that binds, else in full. */
function foldFor(length: SummaryLength | undefined): string {
	if (!length) return FOLD_PREVIOUS;
	return limitBinds(length) ? FOLD_HELD : FOLD_CARRY;
}

/**
 * Whether the size is said as a limit: always after a try that stopped
 * at its cap, even at the floor, since that try ran past what it was
 * asked; else when a ceiling holds the summary under its share of what
 * it replaces.
 */
function limitBinds(length: SummaryLength): boolean {
	const { ceilingTokens, halved, ...unheld } = length;
	if (halved === true) return true;
	return (
		ceilingTokens !== undefined && summaryTarget(length) < summaryTarget(unheld)
	);
}

/** The size a summary is asked for: a share of what it replaces, within the floor, the output limit and any ceiling, halved after a try that stopped at its cap. */
function summaryTarget(length: SummaryLength): number {
	const whole = wholeTarget(length);
	if (length.halved !== true) return whole;
	// Held to the floor every other limit is, and never above the whole.
	return Math.max(
		Math.min(whole, MIN_SUMMARY_TARGET_TOKENS),
		roundToHundred(whole / 2),
	);
}

function wholeTarget(length: SummaryLength): number {
	const ceiling = Math.min(
		Math.floor((TARGET_SHARE_OF_OUTPUT * length.maxOutputTokens) / ROUNDING) *
			ROUNDING,
		namedCeiling(length.ceilingTokens),
	);
	const wanted = Math.max(
		MIN_SUMMARY_TARGET_TOKENS,
		roundToHundred(SUMMARY_SHARE_OF_REPLACED * length.replacedTokens),
	);
	return Math.max(ROUNDING, Math.min(ceiling, wanted));
}

/** A named ceiling held to the floor and rounded, so a slip in a setting can't gut a summary; none is no ceiling. */
function namedCeiling(tokens: number | undefined): number {
	if (tokens === undefined) return Number.POSITIVE_INFINITY;
	return Math.max(MIN_SUMMARY_TARGET_TOKENS, roundToHundred(tokens));
}

function roundToHundred(n: number): number {
	return Math.max(ROUNDING, Math.round(n / ROUNDING) * ROUNDING);
}

const count = (n: number) => n.toLocaleString("en-CA");

/**
 * The line that takes the concise one's place, worded as it was
 * measured: the size, the reason for it, and what to spend it on.
 */
function lengthLine(length: SummaryLength, folding: boolean): string {
	const target = summaryTarget(length);
	const words = roundToHundred(target * WORDS_PER_TOKEN);
	const replaces = `This summary replaces about ${count(roundToHundred(length.replacedTokens))} tokens of conversation${folding ? ", the earlier summary included" : ""}.`;
	if (limitBinds(length)) {
		return `${replaces} Keep it to at most ${count(target)} tokens (roughly ${count(words)} words). That is a limit, not a target to stretch toward: what it replaces would fill more, so choose what goes in. Spend it on what a successor needs to carry on without asking: each decision and its reason, what is still open, standing instructions in the user's own terms, and the exact file paths, commands, numbers, names, identifiers and error messages the open work depends on. Give each finished item one line. Do not narrate how the session went.`;
	}
	return `${replaces} Make it about ${count(target)} tokens long (roughly ${count(words)} words): its length should grow with what it replaces, so do not squeeze it onto a short page. Spend that length on what a successor needs to carry on without asking: each decision and its reason, each point where the plan changed course and what replaced it, what was finished and how it ended, what is still open, standing instructions in the user's own terms, and the exact file paths, commands, numbers, names, identifiers and error messages they depend on. Do not narrate how the session went.`;
}

/** Read a summary out of the model's reply, refusing one that cannot be persisted. */
export function readSummary(reply: SummaryReply): SummaryOutcome {
	if (reply.stopReason === "error" || reply.stopReason === "aborted") {
		return { ok: false, reason: reply.errorMessage || reply.stopReason };
	}
	if (reply.content.some((block) => block.type === "toolCall")) {
		return { ok: false, reason: "the summariser called a tool" };
	}
	if (reply.stopReason === "length") {
		return { ok: false, reason: "the summary hit the token cap" };
	}
	const text = reply.content
		.filter((block) => block.type === "text")
		.map((block) => block.text ?? "")
		.join("")
		.trim();
	if (!text) return { ok: false, reason: "the summary was empty" };
	return { ok: true, text };
}

/** The summary with the file lists appended, the way pi's compaction formats them. */
export function withFileLists(summary: string, files: FileOperations) {
	const modified = new Set([...files.edited, ...files.written]);
	const readFiles = [...files.read].filter((f) => !modified.has(f)).sort();
	const modifiedFiles = [...modified].sort();
	const sections: string[] = [];
	if (readFiles.length > 0) {
		sections.push(`<read-files>\n${readFiles.join("\n")}\n</read-files>`);
	}
	if (modifiedFiles.length > 0) {
		sections.push(
			`<modified-files>\n${modifiedFiles.join("\n")}\n</modified-files>`,
		);
	}
	return {
		summary: sections.length
			? `${summary}\n\n${sections.join("\n\n")}`
			: summary,
		readFiles,
		modifiedFiles,
	};
}

/** The spliced request body, or why the two could not be joined. */
export type SpliceOutcome =
	| { ok: true; payload: Record<string, unknown> & { messages: unknown[] } }
	| { ok: false; reason: string };

type MessagesRequest = Record<string, unknown> & { messages: unknown[] };

function isMessagesRequest(value: unknown): value is MessagesRequest {
	return (
		typeof value === "object" &&
		value !== null &&
		Array.isArray((value as { messages?: unknown }).messages)
	);
}

/**
 * The per-request effort marker Anthropic's managed-effort models
 * carry: a system message with no content. pi-ai puts one before each
 * assistant reply and one at the end for the effort now in force.
 */
function isEffortMarker(message: unknown): boolean {
	if (typeof message !== "object" || message === null) return false;
	const m = message as { role?: unknown; content?: unknown };
	return (
		m.role === "system" && Array.isArray(m.content) && m.content.length === 0
	);
}

/**
 * A message with its cache breakpoints taken out. pi-ai marks the last
 * message of every request, but nothing after a compaction starts with
 * this tail, so a cache write there would cost twice the uncached
 * input price for an entry nobody reads.
 */
function withoutBreakpoints(message: unknown): unknown {
	if (typeof message !== "object" || message === null) return message;
	const content = (message as { content?: unknown }).content;
	if (!Array.isArray(content)) return message;
	return {
		...message,
		content: content.map((block) => {
			if (typeof block !== "object" || block === null) return block;
			const { cache_control: _dropped, ...rest } = block as Record<
				string,
				unknown
			>;
			return rest;
		}),
	};
}

function isSystemUpdate(message: unknown): boolean {
	return (
		typeof message === "object" &&
		message !== null &&
		(message as { role?: unknown }).role === "system" &&
		!isEffortMarker(message)
	);
}

/**
 * Close the request the session last sent with the messages it has
 * not sent yet.
 *
 * Everything the session sent stays as it was, system prompt, tools,
 * thinking settings and every message, so the provider reads it back
 * from the cache it wrote. The tail, converted on its own, supplies
 * only what comes after, with no cache breakpoint of its own. The
 * closing effort marker is the session's, so the summary is written at
 * the effort the session runs at.
 *
 * A tail carrying a system update is refused: its rendering depends on
 * which tools the request declared, which the tail was built without.
 */
export function extendSentPayload(
	sent: unknown,
	tail: unknown,
	maxTokens: number,
): SpliceOutcome {
	if (!isMessagesRequest(sent)) {
		return { ok: false, reason: "the last request was not a messages request" };
	}
	if (!isMessagesRequest(tail)) {
		return {
			ok: false,
			reason: "the tail did not convert to a messages request",
		};
	}
	if (tail.messages.some(isSystemUpdate)) {
		return { ok: false, reason: "the tail carries a system update" };
	}
	const closing = sent.messages.at(-1);
	const sentBody = isEffortMarker(closing)
		? sent.messages.slice(0, -1)
		: sent.messages;
	const tailBody = (
		isEffortMarker(tail.messages.at(-1))
			? tail.messages.slice(0, -1)
			: tail.messages
	).map(withoutBreakpoints);
	const messages = [...sentBody, ...tailBody];
	if (isEffortMarker(closing)) messages.push(closing);
	return { ok: true, payload: { ...sent, messages, max_tokens: maxTokens } };
}
