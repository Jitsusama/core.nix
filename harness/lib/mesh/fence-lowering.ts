/**
 * The machine's node asked to lower the fence it kept for a session.
 *
 * A node keeps the strictest fence it ever saw a session in and judges
 * the session by it: which senses it may lay, and what it claims the
 * session runs in. So a session begun in the agent fence by default and
 * begun again with none (lib/internal/fence/fence-begun.ts) ran its
 * commands free while its node went on refusing it what it refuses a
 * fenced session, and claimed a fence nothing laid.
 *
 * A node that knows the ask lowers that fence for a session that has
 * ended, on the word of an unfenced asker it proves for itself: nothing
 * said here names who asks. It answers what it kept of the lowering
 * where it made one, refuses in words that are handed on as they are,
 * and one older than the ask says it knows no such request, which is
 * told apart from a refusal since nothing was judged.
 */

import { isRecord } from "../internal/record.ts";
import { hearAt } from "./node.ts";
import { oneLine } from "./one-line.ts";
import { NOTHING_SHOWN, shownLines } from "./shown-line.ts";

/** How long a node has to answer: it judges and writes one small file. */
export const LOWER_PATIENCE_MS = 5000;

/** The most bytes of a why a node takes, on one line. */
export const WHY_MOST_BYTES = 200;

/** A session's id as a node takes one: no more, so none leaves its file. */
const SESSION = /^[A-Za-z0-9_-]{1,128}$/;

/** How a node too old to know the ask says it can't read one. */
const UNKNOWN_ASK = "not a request: unknown variant";

/** The most of a refusal, or of an answer nobody can read, that is quoted. */
const MOST_REFUSAL = 500;
const MOST_UNREAD = 200;

/** The most fields of a lowering that are kept, and of each one's text. */
const MOST_FIELDS = 12;
const MOST_FIELD = 400;

/** What a node kept of a lowering it made, field by field as it wrote it. */
export type Lowered = Readonly<Record<string, string | number>>;

/** What asking a node to lower a session's fence came to. */
export type Lowering =
	/** It said yes: go on. `lowered` is there where it lowered a fence. */
	| { readonly kind: "lowered"; readonly lowered?: Lowered }
	/** It said no, in `refusal`, its own words as they show. */
	| { readonly kind: "refused"; readonly refusal: string }
	/** It is older than the ask, so nothing was judged. */
	| { readonly kind: "unknown" }
	/** Nothing is known to have been asked or answered, and `why`. */
	| { readonly kind: "unasked"; readonly why: string };

/**
 * `text` as one line of at most `most` bytes, cut at a whole character.
 */
function lineWithin(text: string, most: number): string {
	let line = "";
	let bytes = 0;
	for (const character of oneLine(text)) {
		bytes += Buffer.byteLength(character);
		if (bytes > most) break;
		line += character;
	}
	return line.trimEnd();
}

/**
 * The fields of what a node kept of a lowering that are a word or a
 * number, each on one line: the node's words may carry a starter's.
 */
function loweredFrom(kept: unknown): Lowered | undefined {
	if (!isRecord(kept)) return undefined;
	const fields: Record<string, string | number> = {};
	for (const [name, value] of Object.entries(kept).slice(0, MOST_FIELDS)) {
		if (typeof value === "number") fields[name] = value;
		if (typeof value === "string") {
			fields[name] = oneLine(value).slice(0, MOST_FIELD);
		}
	}
	return fields;
}

/** A node's one-line answer to the ask, read. */
export function loweringFrom(line: string): Lowering {
	let reply: unknown;
	try {
		reply = JSON.parse(line);
	} catch {
		// Fall through to the answer this reader can't read.
	}
	const refused = isRecord(reply) ? reply.Err : undefined;
	if (typeof refused === "string") {
		if (refused.startsWith(UNKNOWN_ASK)) return { kind: "unknown" };
		return {
			kind: "refused",
			refusal:
				shownLines(refused, MOST_REFUSAL) ||
				`the node refused and said ${NOTHING_SHOWN}`,
		};
	}
	if (isRecord(reply) && "Ok" in reply) {
		const said = isRecord(reply.Ok) ? reply.Ok.FenceLowered : undefined;
		const lowered = loweredFrom(isRecord(said) ? said.lowered : undefined);
		return { kind: "lowered", ...(lowered ? { lowered } : {}) };
	}
	return {
		kind: "unasked",
		why: `the node answered what this harness can't read: ${shownLines(line, MOST_UNREAD) || NOTHING_SHOWN}`,
	};
}

/**
 * Asks the node serving `socket` to lower the fence it kept for
 * `session`, which has ended, saying its starter's `why`. An id no node
 * takes is never sent, and neither a node that can't be reached nor one
 * that answers nothing within `patience` is a no.
 */
export async function lowerFenceAt(
	socket: string | undefined,
	session: string,
	why: string,
	patience: number = LOWER_PATIENCE_MS,
): Promise<Lowering> {
	if (!SESSION.test(session)) {
		return { kind: "unasked", why: "its id is none a node takes" };
	}
	if (socket === undefined) {
		return {
			kind: "unasked",
			why: "no mycelium realm is named here, so there is no node to ask",
		};
	}
	const ask = {
		LowerFence: { session, why: lineWithin(why, WHY_MOST_BYTES) },
	};
	const heard = await hearAt(socket, ask, patience);
	if (heard.kind === "answered") return loweringFrom(heard.line);
	return {
		kind: "unasked",
		why:
			heard.kind === "silent"
				? `the node took the ask and answered nothing within ${Math.round(patience / 1000)} s, so it may still lower it`
				: `no mycelium node answered at ${socket}`,
	};
}
