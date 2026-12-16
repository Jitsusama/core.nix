/**
 * What a finished tool call comes to as a pain: a call that was
 * refused, or a tool that failed, told by a rule and never by a model.
 *
 * Until 16 December 2026 what slowed or blocked the sessions was found
 * by one watcher cell reading the laptop's logs every twenty minutes,
 * and by Joel. He ruled that out (16 December, 04:25Z): "I really
 * don't want to have to rely on dedicated cells that the system
 * maintains keeping the system in check either. those won't scale. the
 * system has to somehow know when it is lacking a need". So the
 * session that meets a pain reads it itself, as the call ends.
 *
 * Two kinds are read here:
 *
 * - refused: the call never ran, since a guard, an interceptor or
 *   pi's own check of its arguments stopped it, or it ran and its
 *   answer opens with the harness's mark for no, `⊘`, or with the
 *   mesh's and the leases' "Not sent:", "Not changed yet:" and their
 *   like, or with a guard's "Blocked:".
 * - failed: a tool ran and answered with an error. bash, codemode and
 *   the three file tools are left out: a failing test, a grep that
 *   found nothing and an edit whose old text was not there are the
 *   work's own answers, and nothing in them says the system is at
 *   fault.
 *
 * A call the person stopped is neither: pi answers it "Operation
 * aborted", and nothing refused it.
 *
 * A pain is known again by its signature: its kind, its tool and the
 * first six words of its answer's first line, with whatever differs
 * from one call to the next taken out (quoted text, paths, addresses,
 * ids and numbers). The signature's words are all that is kept of an
 * answer, so a file of pains holds nothing a call said of the work.
 *
 * Known wrong: a guard that words one refusal two ways counts as two
 * pains, and two refusals that open alike count as one. A bash that
 * fails for the machine's reasons, as a gate red for a cause that is
 * not the change's, is not read here at all.
 */

import { createHash } from "node:crypto";

/** The kinds of pain a finished call is read for. */
export type PainKind = "refused" | "failed";

/** A tool call as it ended, as far as a pain is read from it. */
export interface EndedCall {
	readonly tool: string;
	readonly isError: boolean;
	/** Whether the tool ran: a call stopped before it did has no duration. */
	readonly ran: boolean;
	/** The text of its answer. */
	readonly text: string;
}

/** A pain a call came to. */
export interface Met {
	readonly kind: PainKind;
	readonly tool: string;
	/** The signature's words: what the answer opened with, made alike. */
	readonly words: string;
	/** The signature: `pain-` and ten hex digits, the same for the same pain. */
	readonly sign: string;
}

/** Tools whose error is the work's own answer, never read as failed. */
const OWN_ANSWERS: ReadonlySet<string> = new Set([
	"bash",
	"codemode",
	"read",
	"edit",
	"write",
]);

/**
 * How a refusal opens: the harness's mark for no, what the mesh and
 * the leases say of a thing not done, or a guard's own word.
 */
const REFUSAL = /^(?:⊘|Not [a-z]+(?: [a-z]+){0,2}:|Blocked:)/u;

/**
 * An answer that opens with the mark for no and refuses nothing: a
 * review's finding dismissed as asked is marked as left out.
 */
const DONE_AS_ASKED = /^⊘ F\d+ dismissed\b/u;

/** What pi answers a call with that was stopped before or as it ran. */
const STOPPED = /^Operation aborted\b/u;

/** How many words of an answer's first line a signature keeps. */
const SIGNATURE_WORDS = 6;

/** The longest first line read for a signature. */
const FIRST_LINE_MAX = 400;

/** The longest tool name kept, which is also the longest a row is read with. */
export const TOOL_MAX = 80;

/** What a signature reads as: it is also part of a file's name. */
export const SIGN = /^pain-[0-9a-f]{10}$/u;

/**
 * The first line of `text` that says anything, with what differs from
 * one call to the next made alike, cut to its first words.
 */
export function signatureWords(text: string): string {
	const first =
		text
			.split("\n")
			.find((line) => line.trim() !== "")
			?.trim()
			.slice(0, FIRST_LINE_MAX) ?? "";
	return first
		.replace(/«[^»]*»|"[^"]*"|`[^`]*`/gu, "Q")
		.replace(/\S*\/\S+/gu, "P")
		.replace(/\b(?:[A-Z0-9]{6}|[0-9A-F]{8})\b/gu, "A")
		.replace(/\b[0-9a-f]{7,}\b/gu, "H")
		.replace(/\d+/gu, "N")
		.replace(/[\p{Cc}\s]+/gu, " ")
		.trim()
		.split(" ")
		.slice(0, SIGNATURE_WORDS)
		.join(" ");
}

/** The signature of a pain of `kind` from `tool` that opens with `words`. */
export function signOf(kind: PainKind, tool: string, words: string): string {
	const digest = createHash("sha1")
		.update(kind)
		.update("\0")
		.update(tool)
		.update("\0")
		.update(words)
		.digest("hex");
	return `pain-${digest.slice(0, 10)}`;
}

/** What kind of pain `call` is, or nothing where it is none. */
function kindOf(call: EndedCall): PainKind | undefined {
	const opening = call.text.trimStart();
	if (STOPPED.test(opening)) return undefined;
	if (REFUSAL.test(opening) && !DONE_AS_ASKED.test(opening)) return "refused";
	if (!call.isError) return undefined;
	if (!call.ran) return "refused";
	return OWN_ANSWERS.has(call.tool) ? undefined : "failed";
}

/**
 * The pain `call` came to, or nothing where it came to none: a call
 * that went as asked, an error that is the work's own answer, or a
 * tool whose name is too long to be one.
 */
export function painOf(call: EndedCall): Met | undefined {
	if (call.tool === "" || call.tool.length > TOOL_MAX) return undefined;
	const kind = kindOf(call);
	if (kind === undefined) return undefined;
	const words = signatureWords(call.text);
	return { kind, tool: call.tool, words, sign: signOf(kind, call.tool, words) };
}
