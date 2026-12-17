/**
 * Keeping a line of the person's whole in the record of the quest
 * whose work it is (lib/internal/quest/documents/person-lines.ts).
 *
 * Two sessions keep one: the session a line was typed to, for a line
 * that stays with its quest, and the session a carried line reaches,
 * as a mesh message or as the words it was started with, for its own
 * quest. Either way the harness writes it as the message is read,
 * from the record or from the need's own text with its sum checked,
 * so no summary of a session's stands between his words and the quest.
 * A line that holds what reads as a secret is kept in no quest's
 * record, typed here or carried in: a record travels to every machine
 * its quest is read on. A carried line's text proves nothing of who
 * typed it, so the mesh's own word of who sent it is kept beside it,
 * and beside any line what the machine's node said when asked whether
 * it holds the line's mark as typed at a terminal (`marks.ts`).
 * Nothing here throws: a line that can't be kept leaves the session as
 * it was before lines were kept at all.
 */

import { join } from "node:path";
import {
	type KeptLine,
	keepLine,
} from "../../lib/internal/quest/documents/person-lines.ts";
import { isRecord } from "../../lib/internal/record.ts";
import {
	holdsLineNeed,
	LINE_NEED_OPENS,
	lineNeedIn,
	type ReadLine,
	VOID_HOW,
} from "../../lib/mesh/line-need.ts";
import { shortId } from "../../lib/mesh/message.ts";
import type { Vouch } from "../../lib/mesh/typed-mark.ts";
import { holdsSecret } from "./carry.ts";

/** Where a quest's record lies, and who writes there. */
export interface Keeps {
	/** The folder every quest's folder lies in. */
	readonly root: string;
	/** This machine, whose file of lines is written. */
	readonly machine: string;
	readonly now?: () => Date;
}

/** Keep `line` in `quest`'s record; false where it held it or couldn't. */
function keep(quest: string, line: KeptLine, keeps: Keeps): boolean {
	if (holdsSecret(line.words)) return false;
	try {
		return keepLine(join(keeps.root, quest), line, {
			machine: keeps.machine,
			...(keeps.now !== undefined && { now: keeps.now }),
		});
	} catch {
		// A quest folder gone, or a disk that won't write: the line is
		// where it was, in its session, as every line was before this.
		return false;
	}
}

/** A line typed to a session, as its road or the need that carried it knows it. */
export interface TypedLine {
	readonly at: string;
	readonly sha: string;
	readonly how: string;
	readonly words: string;
	readonly address: string;
	readonly session: string;
	readonly machine: string;
	/** What a machine's node said of it, where one was asked. */
	readonly node?: Vouch;
}

/**
 * What a quest keeps of `line` however it came, kept now; `typedTo`
 * is the session it was typed to, where it was typed to one.
 */
function entryOf(
	line: Omit<TypedLine, "address" | "session">,
	typedTo: KeptLine["typedTo"],
	keeps: Keeps,
): Omit<KeptLine, "came"> {
	return {
		sha: line.sha,
		at: line.at,
		how: line.how,
		...(typedTo !== undefined && { typedTo }),
		machine: line.machine,
		...(line.node !== undefined && { node: line.node }),
		kept: (keeps.now ?? (() => new Date()))().toISOString(),
		words: line.words,
	};
}

/**
 * Keep a line that stays with the quest of the session it was typed
 * to: one judged its own, one nothing judged, or one that asked beyond
 * and went nowhere.
 */
export function holdTyped(
	quest: string,
	line: TypedLine,
	came: "within" | "stayed" | "unjudged",
	keeps: Keeps,
): boolean {
	const typedTo = { address: line.address, session: line.session };
	return keep(quest, { ...entryOf(line, typedTo, keeps), came }, keeps);
}

/** A message's text, where it is one a carried line can reach a session in. */
function textOf(message: unknown): string | undefined {
	if (!isRecord(message)) return undefined;
	// A person's or a starter's words, and what an extension hands the
	// model, as the mesh does a message; never a tool's answer, which
	// can quote a need this session only read about.
	if (message.role !== "user" && message.role !== "custom") return undefined;
	const { content } = message;
	if (typeof content === "string") return content;
	if (!Array.isArray(content)) return undefined;
	return content
		.map((part) =>
			isRecord(part) && typeof part.text === "string" ? part.text : "",
		)
		.join("\n");
}

/** The id the mesh gave the message a carried line came in, said in brackets before it. */
function needBefore(text: string): string | undefined {
	const before = text.slice(0, text.indexOf(LINE_NEED_OPENS));
	return [...before.matchAll(/\[([0-9a-f]{8})\]/g)].at(-1)?.[1];
}

/**
 * The message that brought the line with the sum `sha`, as the mesh
 * keeps it: who sent it and its id. Read from the messages a delivery
 * carries beside its text (peer/mesh.ts `delivered`), never from the
 * text, where a sender could write any header it liked before its
 * frame.
 */
function broughtBy(
	message: unknown,
	sha: string,
): { sender: string; need: string; message: string } | undefined {
	if (!isRecord(message) || !isRecord(message.details)) return undefined;
	const { messages } = message.details;
	if (!Array.isArray(messages)) return undefined;
	for (const one of messages) {
		if (!isRecord(one) || typeof one.text !== "string") continue;
		if (typeof one.from !== "string" || typeof one.id !== "string") continue;
		if (!holdsLineNeed(one.text) || lineNeedIn(one.text)?.sha !== sha) continue;
		return { sender: one.from, need: shortId({ id: one.id }), message: one.id };
	}
	return undefined;
}

/** A carried line a message brought, the need it came by and who sent it. */
export interface Carried {
	readonly line: ReadLine;
	readonly need: string | undefined;
	/** Nothing where it came as a start's words, which the mesh sends nobody. */
	readonly sender: string | undefined;
	/** The mesh's id of the message it came in, whole, where it came in one. */
	readonly message?: string;
	/** What this machine's node said of it, or that it was typed on another. */
	readonly node?: Vouch;
}

/**
 * The carried line `message` holds whole, or nothing: where it holds
 * none, or holds one cut short, whose sum no longer stands.
 */
export function carriedIn(message: unknown): Carried | undefined {
	const text = textOf(message);
	if (text === undefined || !holdsLineNeed(text)) return undefined;
	const line = lineNeedIn(text);
	if (line === undefined) return undefined;
	const brought = broughtBy(message, line.sha);
	return {
		line,
		need: brought?.need ?? needBefore(text),
		sender: brought?.sender,
		...(brought !== undefined && { message: brought.message }),
	};
}

/** Keep a carried line in the record of the quest whose cell it reached. */
export function holdCarried(
	quest: string,
	carried: Carried,
	keeps: Keeps,
): boolean {
	const { line, need, sender, node } = carried;
	// A line said into the void was typed to no session.
	const typedTo =
		line.how === VOID_HOW
			? undefined
			: { address: line.address, session: line.session };
	return keep(
		quest,
		{
			...entryOf(
				{ ...line, ...(node !== undefined && { node }) },
				typedTo,
				keeps,
			),
			came: { need },
			...(sender !== undefined && { sentBy: sender }),
		},
		keeps,
	);
}
