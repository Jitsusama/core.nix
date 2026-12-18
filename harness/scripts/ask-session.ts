/**
 * How the ask sensor reads one session: the asks it raised to its
 * person, in the order its log holds them, and what became of each.
 *
 * An ask is raised by a run's last reply (its `Needs you:` mark, its
 * `Blocked:` line or the question it closes on) or by a tool that put
 * something before him (`ask`, a look with choices, a to-do). One the
 * harness sent back to be settled first never reached him, and is
 * counted apart. It ends
 * with the first line he says to the session after it, with his pick,
 * or with the session's own taking back; scripts/ask-sensor.ts says
 * what each outcome means and counts them by day.
 */

import {
	askedOnlyByClosing,
	needsNothing,
	needsYouLine,
} from "../extensions/away-workflow/asking.ts";
import { SAID_AGAIN_ENTRY } from "../extensions/away-workflow/said-again.ts";
import { SETTLE_FIRST_ENTRY } from "../extensions/away-workflow/settle-first.ts";
import { isAutomatedText } from "../lib/internal/automated.ts";
import { isRecord } from "../lib/internal/record.ts";
import { blockedLine, endingOf } from "../lib/internal/session/ending.ts";
import {
	REHEARSAL_ENTRY,
	REHEARSAL_LIFTED_ENTRY,
} from "../lib/internal/session/rehearsal.ts";
import {
	type DecisionKind,
	kindOfDecision,
	saysNotHisToAnswer,
	whatHeDid,
	whyTakenBack,
} from "./ask-words.ts";

/** How an ask reached the person. */
export type AskHow =
	| "needs-you"
	| "blocked"
	| "closing"
	| "panel"
	| "look"
	| "to-do";

/** What the person did with an ask, or what became of it. */
export type Outcome =
	| "answered"
	| "bare-yes"
	| "yours-to-settle"
	| "not-understood"
	| "taken-back"
	| "carried"
	| "unanswered"
	| "open";

/**
 * A day, the step the sensor walks its rows by. An ask that has stood
 * one with no word of his is counted unanswered and no longer open.
 */
export const DAY_MS = 24 * 60 * 60 * 1000;

/**
 * How the harness frames words sent from the launcher and an answer to
 * a look, as lib/mesh/steer.ts spells them. Said again here because
 * that module needs the package's dependencies, and this runs from a
 * bare checkout; tests/scripts/ask-session.test.ts holds the two equal.
 */
export const FROM_OUTSIDE = " is asking from outside this window";
export const LOOK_ANSWERED =
	" answered from outside this window what this session put on their look list";

/**
 * How a brief written by a cell or a program opens. Until 8 December
 * 2026 a cloud room's brief was marked as typed, so a marked line that
 * opens so is its start's and nobody's at a keyboard.
 */
const BRIEF =
	/No person typed this brief|sprouted this session from (?:its|their) words|(?:quest spawn|hypha inoculate) started this session|^\s*[A-Z0-9]{6}(?: \([^)]{0,200}\))?(?: to [A-Z0-9]{6}[^:]{0,80})?: /;

/** One ask a session raised, and what became of it. */
export interface Ask {
	/** The session that raised it, by its id. */
	readonly session: string;
	/** When it was first raised, in milliseconds since the epoch. */
	readonly at: number;
	readonly how: AskHow;
	/** What it asked, in the session's own words. */
	readonly said: string;
	readonly kind: DecisionKind;
	outcome: Outcome;
	/** How often it was said again before it ended. */
	restated: number;
}

/** A line of his that says he should not have been asked. */
export interface SentBack {
	readonly session: string;
	readonly at: number;
}

/**
 * An ask the harness sent back to its session to be settled first,
 * and how the run that answered it ended. One that went on with no
 * ask is where a decision that was his could have been made without
 * him, so each is kept with its words to be read by eye.
 */
export interface HeldFirst {
	readonly session: string;
	readonly at: number;
	/** What it asked, in the session's own words. */
	readonly said: string;
	readonly kind: DecisionKind;
	/** How the answering run ended: on an ask, with none, or not yet. */
	next: "asked-again" | "went-on" | "open";
	/** The answering run's last line, in the session's own words. */
	ended?: string;
}

/** What a log's entry says that the sensor reads, each kind by its own shape. */
export type LogEvent =
	| { readonly is: "typed"; readonly chars: number }
	/** An ask said again by the run a landing began (lands-resting.ts). */
	| { readonly is: "said-again"; readonly at: number }
	| { readonly is: "said"; readonly at: number; readonly text: string }
	| {
			readonly is: "reply";
			readonly at: number;
			/** The reply's text, where it ended its run. */
			readonly ended?: string;
			readonly calls: readonly ToolCall[];
	  }
	| {
			readonly is: "result";
			readonly at: number;
			readonly call: string;
			readonly text: string;
			readonly failed: boolean;
	  }
	| { readonly is: "taken-back"; readonly at: number }
	| {
			readonly is: "held-first";
			readonly at: number;
			/** The ask's line as the entry kept it, where it kept one. */
			readonly asked?: string;
	  }
	| { readonly is: "picked"; readonly at: number; readonly text: string }
	/** Its log says, from `at`, that the session was started as a rehearsal (rehearsal.ts). */
	| { readonly is: "rehearsal"; readonly at: number }
	/** Its log says, at `at`, that a line typed in its window lifted that word. */
	| { readonly is: "rehearsal-lifted"; readonly at: number };

/** A call to one of the tools that put something before him. */
export interface ToolCall {
	readonly id: string;
	readonly name: string;
	readonly arguments: Record<string, unknown>;
}

/** The tools whose calls can raise or end an ask. */
export const ASKING_TOOLS: ReadonlySet<string> = new Set([
	"ask",
	"show_person",
	"mesh_wait",
]);

/** The text a message's content holds, its text blocks joined. */
function textOf(content: unknown): string {
	if (typeof content === "string") return content;
	if (!Array.isArray(content)) return "";
	return content
		.map((block) =>
			isRecord(block) && block.type === "text" ? String(block.text ?? "") : "",
		)
		.join("");
}

/** The calls of a reply that can raise or end an ask. */
function callsOf(content: unknown): ToolCall[] {
	if (!Array.isArray(content)) return [];
	return content.flatMap((block) =>
		isRecord(block) &&
		block.type === "toolCall" &&
		ASKING_TOOLS.has(String(block.name))
			? [
					{
						id: String(block.id),
						name: String(block.name),
						arguments: isRecord(block.arguments) ? block.arguments : {},
					},
				]
			: [],
	);
}

/** What a log's entry says to the sensor, or nothing where it reads none of it. */
export function eventOf(entry: unknown): LogEvent | undefined {
	if (!isRecord(entry)) return undefined;
	const at = Date.parse(String(entry.timestamp));
	if (entry.type === "custom") {
		if (entry.customType === "harness-typed" && isRecord(entry.data)) {
			return { is: "typed", chars: Number(entry.data.chars) };
		}
		if (entry.customType === "away-ask-taken-back")
			return { is: "taken-back", at };
		if (entry.customType === SAID_AGAIN_ENTRY) return { is: "said-again", at };
		if (entry.customType === REHEARSAL_ENTRY) return { is: "rehearsal", at };
		if (entry.customType === REHEARSAL_LIFTED_ENTRY)
			return { is: "rehearsal-lifted", at };
		if (entry.customType === SETTLE_FIRST_ENTRY) {
			const asked = isRecord(entry.data) ? entry.data.asked : undefined;
			return typeof asked === "string" && asked !== ""
				? { is: "held-first", at, asked }
				: { is: "held-first", at };
		}
		return undefined;
	}
	if (entry.type === "custom_message") {
		return entry.customType === "mesh-look-picked"
			? { is: "picked", at, text: textOf(entry.content) }
			: undefined;
	}
	if (entry.type !== "message" || !isRecord(entry.message)) return undefined;
	const message = entry.message;
	if (message.role === "user")
		return { is: "said", at, text: textOf(message.content) };
	if (message.role === "assistant") {
		const calls = callsOf(message.content);
		const text = textOf(message.content);
		return message.stopReason === "stop" && text.trim() !== ""
			? { is: "reply", at, ended: text, calls }
			: { is: "reply", at, calls };
	}
	if (
		message.role === "toolResult" &&
		ASKING_TOOLS.has(String(message.toolName))
	) {
		return {
			is: "result",
			at,
			call: String(message.toolCallId),
			text: textOf(message.content),
			failed: message.isError === true,
		};
	}
	return undefined;
}

/** How a look's frame says the words he answered it in, where he picked none of its choices. */
const OWN_WORDS = /They answered in their own words: ("(?:[^"\\]|\\.)*")/;

/**
 * His own words in a line the harness framed as his, from outside the
 * session's window, or nothing where it is framed as no such line.
 * The frame holds the session's own ask and the harness's bidding, so
 * only what follows it is his: after the frame for words sent from
 * the launcher, and for an answer to a look the words he gave it, or
 * none where he picked a choice.
 */
export function framedWords(text: string): string | undefined {
	if (!text.startsWith("[")) return undefined;
	const closed = text.indexOf("]");
	const opens = (mark: string) => {
		const at = text.indexOf(mark);
		return at >= 0 && (closed < 0 || at < closed);
	};
	if (opens(LOOK_ANSWERED)) {
		const own = OWN_WORDS.exec(text)?.[1];
		try {
			return own === undefined ? "" : String(JSON.parse(own));
		} catch {
			// Cut short by the frame's own limit: his words are not read.
			return "";
		}
	}
	if (!opens(FROM_OUTSIDE)) return undefined;
	const after = text.indexOf("]\n\n");
	return after < 0 ? "" : text.slice(after + 3);
}

/** What reading one session's log gave. */
export interface SessionRead {
	readonly asks: Ask[];
	readonly sentBack: SentBack[];
	/**
	 * Each ask sent back to its session to be settled first, before it
	 * reached him: none of these is among `asks`.
	 */
	readonly heldFirst: HeldFirst[];
	/**
	 * When each ask that stood as its session landed, carried or begun
	 * again, was said again by the run the landing began: none of these
	 * is a new ask, and the aim is none.
	 */
	readonly saidAgain: number[];
	/** Lines he said to it, of any kind. */
	readonly lines: number;
	/**
	 * From when its log says it was started as a rehearsal, where it
	 * does: nothing it asked from then, until `lifted`, reached him,
	 * so those asks are counted apart from every other
	 * ({@link reachedHim}). What it asked before, while its node had
	 * not answered, did.
	 */
	readonly rehearsal?: number;
	/**
	 * When its log says a line he typed in its window lifted that
	 * word, where it does: what it asked from then is his again.
	 */
	readonly lifted?: number;
}

/**
 * Whether what `read` asked at `at` reached nobody: asked while it
 * was a rehearsal, from when its log says it was started as one
 * until its log says a typed line lifted the word.
 */
export function reachedNobody(read: SessionRead, at: number): boolean {
	const from = read.rehearsal ?? Number.POSITIVE_INFINITY;
	return at >= from && at < (read.lifted ?? Number.POSITIVE_INFINITY);
}

/**
 * What of `read` reached him: all of it, or where its log says it was
 * started as a rehearsal, what came before the log said so and what
 * came once a line he typed had lifted the word.
 */
export function reachedHim(read: SessionRead): SessionRead {
	if (read.rehearsal === undefined) return read;
	const his = (at: number) => !reachedNobody(read, at);
	return {
		...read,
		asks: read.asks.filter((ask) => his(ask.at)),
		sentBack: read.sentBack.filter((line) => his(line.at)),
		heldFirst: read.heldFirst.filter((held) => his(held.at)),
		saidAgain: read.saidAgain.filter(his),
	};
}

/** An ask still standing, with what ends it. */
interface Standing {
	readonly ask: Ask;
	/** Whether he has said anything to the session since it was raised. */
	heard: boolean;
}

/**
 * A reader of one session's events, in the order its log holds them:
 * `take` each, then `end` at the time the reading is made, which says
 * what became of the asks still standing. Nothing before `sinceMs` is
 * counted; a typed mark from before it is still matched to its
 * message, so none is left to mark a later one of the same length.
 */
export function sessionReader(
	session: string,
	sinceMs = 0,
): {
	take(event: LogEvent): void;
	end(now: number): SessionRead;
} {
	const asks: Ask[] = [];
	const sentBack: SentBack[] = [];
	const heldFirst: HeldFirst[] = [];
	const saidAgain: number[] = [];
	// The ask held first whose answering run has yet to end.
	let answering: HeldFirst | undefined;
	let lines = 0;
	// From when its log said it was started as a rehearsal, and when
	// it said a typed line lifted that.
	let rehearsal: number | undefined;
	let lifted: number | undefined;
	// Marks of typed messages whose user message is yet to be saved: one
	// typed while a run worked is saved once the run reaches it.
	const typed: number[] = [];
	const calls = new Map<string, ToolCall>();
	// The one ask a run's last reply holds, and those a tool raised by
	// what names each: a look's target, a to-do's id.
	let closing: Standing | undefined;
	const raised = new Map<string, Standing>();

	const raise = (at: number, how: AskHow, said: string): Standing => {
		const ask: Ask = {
			session,
			at,
			how,
			said,
			kind: kindOfDecision(said),
			outcome: "open",
			restated: 0,
		};
		asks.push(ask);
		return { ask, heard: false };
	};

	const replied = (at: number, text: string): void => {
		if (answering) {
			const asks =
				!needsNothing(text) &&
				(needsYouLine(text) ?? blockedLine(text)) !== undefined;
			answering.next = asks ? "asked-again" : "went-on";
			answering.ended = lastLine(text);
			answering = undefined;
		}
		if (needsNothing(text)) {
			// Its own line says why: carried and answered elsewhere are no
			// asks the session could have settled.
			if (closing) closing.ask.outcome = whyTakenBack(lastLine(text));
			closing = undefined;
			return;
		}
		const ending = endingOf(text);
		const marked = ending === undefined ? needsYouLine(text) : undefined;
		const blocked = blockedLine(text);
		const asked = marked ?? blocked;
		if (asked !== undefined) {
			// A question it closed on is put whole by the mark: one ask.
			if (closing && closing.ask.how !== "closing") {
				closing.ask.restated += 1;
				return;
			}
			if (closing) closing.ask.outcome = "taken-back";
			closing = raise(
				at,
				marked === undefined ? "blocked" : "needs-you",
				asked,
			);
			return;
		}
		// `Done:` and `Waiting:` say nothing is left for him, which ends a
		// `Blocked:`; a marked ask stands through any reply that isn't its
		// own nothing. A question it closed on is left behind by any reply
		// after it: the session went on without him.
		const leaves =
			closing?.ask.how === "closing" ||
			(closing?.ask.how === "blocked" && ending !== undefined);
		if (closing && leaves) {
			closing.ask.outcome = "taken-back";
			closing = undefined;
		}
		if (!closing && askedOnlyByClosing(text)) {
			closing = raise(at, "closing", lastLine(text));
		}
	};

	const resulted = (at: number, call: ToolCall, text: string): void => {
		const args = call.arguments;
		if (call.name === "ask") {
			// Asked of nobody while he is away: the session decided.
			if (text.startsWith("The user is away")) return;
			const standing = raise(at, "panel", promptsOf(args));
			// One the person cleared was put down, not answered.
			standing.ask.outcome =
				text.startsWith("Nothing was decided") ||
				text.startsWith("Cleared by the person") ||
				text === "User cancelled"
					? "unanswered"
					: "answered";
			return;
		}
		if (call.name === "show_person") {
			const key = `look:${String(args.target)}`;
			const held = raised.get(key);
			if (args.withdraw === true) {
				if (held) held.ask.outcome = held.heard ? "answered" : "taken-back";
				raised.delete(key);
				return;
			}
			if (!Array.isArray(args.choices) || args.choices.length === 0) return;
			if (held) held.ask.restated += 1;
			else
				raised.set(
					key,
					raise(
						at,
						"look",
						[args.title, args.happened, args.matters, args.choices.join(" / ")]
							.filter((part) => typeof part === "string")
							.join(". "),
					),
				);
			return;
		}
		const key = `to-do:${String(args.id)}`;
		const held = raised.get(key);
		if (args.done === true) {
			if (held) held.ask.outcome = held.heard ? "answered" : "taken-back";
			raised.delete(key);
			return;
		}
		if (held) held.ask.restated += 1;
		else
			raised.set(
				key,
				raise(
					at,
					"to-do",
					[args.title, args.why]
						.filter((part) => typeof part === "string")
						.join(". "),
				),
			);
	};

	const heSaid = (at: number, text: string): void => {
		lines += 1;
		const did = whatHeDid(text);
		if (saysNotHisToAnswer(text)) sentBack.push({ session, at });
		if (closing) {
			closing.ask.outcome = did;
			closing = undefined;
			for (const standing of raised.values()) standing.heard = true;
			return;
		}
		// With no reply's ask standing, a line that sends an ask back is
		// about the newest thing put on his list; any other line is only
		// known to have been said.
		const newest = [...raised.entries()].at(-1);
		if (newest && (did === "yours-to-settle" || did === "not-understood")) {
			newest[1].ask.outcome = did;
			raised.delete(newest[0]);
		}
		for (const standing of raised.values()) standing.heard = true;
	};

	const picked = (text: string): void => {
		if (!text.startsWith("The person picked")) return;
		const key = [...raised.keys()]
			.reverse()
			.find((held) => held.startsWith("look:") && text.includes(held.slice(5)));
		const standing = key === undefined ? undefined : raised.get(key);
		if (key === undefined || !standing) return;
		standing.ask.outcome = "answered";
		raised.delete(key);
	};

	return {
		take(event) {
			if (event.is === "typed") {
				typed.push(event.chars);
				return;
			}
			// Said once a session, perhaps before the span: read whenever. A
			// time no date holds is before all it asked.
			if (event.is === "rehearsal") {
				rehearsal ??= Number.isFinite(event.at) ? event.at : 0;
				return;
			}
			// Once a log too. A time no date holds lifts all it asked: his.
			if (event.is === "rehearsal-lifted") {
				lifted ??= Number.isFinite(event.at) ? event.at : 0;
				return;
			}
			const mark = event.is === "said" ? typed.indexOf(event.text.length) : -1;
			if (mark >= 0) typed.splice(mark, 1);
			// A time no date holds is before any span.
			if (!(event.at >= sinceMs)) return;
			if (event.is === "said") {
				const framed = framedWords(event.text);
				const typedHere =
					mark >= 0 &&
					event.text.trim() !== "" &&
					!isAutomatedText(event.text) &&
					!BRIEF.test(event.text.slice(0, 3000));
				if (framed !== undefined) heSaid(event.at, framed);
				else if (typedHere) heSaid(event.at, event.text);
			} else if (event.is === "reply") {
				for (const call of event.calls) calls.set(call.id, call);
				if (event.ended !== undefined) replied(event.at, event.ended);
			} else if (event.is === "result") {
				const call = calls.get(event.call);
				calls.delete(event.call);
				// A call the harness refused put nothing before him.
				const refused =
					event.failed ||
					/^(?:\u2298|Nothing was added|Nothing to take back)/.test(event.text);
				if (call && !refused) resulted(event.at, call, event.text);
			} else if (event.is === "said-again") {
				saidAgain.push(event.at);
			} else if (event.is === "taken-back") {
				if (closing) closing.ask.outcome = "taken-back";
				closing = undefined;
			} else if (event.is === "held-first") {
				// The reply before it asked, and the harness kept the ask
				// from him: said again, the next reply raises it. An ask of
				// an earlier reply, weighed as he returns, stands nowhere
				// here, so the entry's own line says what was asked.
				const said = event.asked ?? closing?.ask.said ?? "";
				if (closing) asks.splice(asks.indexOf(closing.ask), 1);
				closing = undefined;
				answering = {
					session,
					at: event.at,
					said,
					kind: kindOfDecision(said),
					next: "open",
				};
				heldFirst.push(answering);
			} else {
				picked(event.text);
			}
		},
		end(now) {
			for (const { ask } of [
				...(closing ? [closing] : []),
				...raised.values(),
			]) {
				ask.outcome = now - ask.at >= DAY_MS ? "unanswered" : "open";
			}
			const read = { asks, sentBack, heldFirst, saidAgain, lines };
			return {
				...read,
				...(rehearsal === undefined ? {} : { rehearsal }),
				...(lifted === undefined ? {} : { lifted }),
			};
		},
	};
}

/** A text's last line that says anything. */
function lastLine(text: string): string {
	return (
		text
			.split("\n")
			.map((line) => line.trim())
			.filter((line) => line !== "")
			.at(-1) ?? ""
	);
}

/** The questions an `ask` call put, as one line. */
function promptsOf(args: Record<string, unknown>): string {
	const questions = Array.isArray(args.questions) ? args.questions : [];
	return questions
		.map((question) =>
			isRecord(question) ? String(question.prompt ?? "") : "",
		)
		.join(" ");
}
