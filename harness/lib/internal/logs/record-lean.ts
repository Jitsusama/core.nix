/**
 * The little of a log's entry that a page of a session's history
 * shows.
 *
 * A session's log holds everything a turn read and wrote: a tool's
 * whole answer, pictures, what the model thought, what each call
 * cost. A page of its history shows who said what, what the model
 * thought, where a picture stood, which tool was called with what
 * and whether it failed. Said whole, a long
 * session's record is hundreds of megabytes to bring a page a few
 * thousand lines; on 11 December a far record took minutes to open.
 *
 * So what is kept of an entry is listed here, and nothing else of it
 * is said. A first cut left out the four largest fields and still
 * said two thirds of a log, since what an entry holds grows with
 * each thing pi keeps of a turn; a list of what is kept carries
 * nothing an entry gains later.
 *
 * Kept: every entry's `id`, `parentId`, `type` and `timestamp`. Of a
 * message its `role`, its own `timestamp`, and its `content` in the
 * shape it had: what a person or a
 * model wrote whole, as a string or as `text` parts; what a model
 * thought whole, as `thinking` parts of its words alone, and none
 * that its provider withheld or that has no words; of a picture
 * that it stood there and its `mimeType` where that is shaped as a
 * kind, never its `data`; of a
 * call its `id`, its `name` and the start of each argument that is
 * a string; of a model's turn why it ended (`stopReason`) and the
 * start of its `errorMessage`; of a tool's answer the call it
 * answers (`toolCallId`), its `toolName` and `isError`, each
 * picture it held as a place, and only where it failed the start of
 * its text, ahead of them; of a command a person ran the start
 * of its `command` and its `exitCode`, never what it printed. Of a
 * note its `display` and the start of its
 * text. Of a compaction its `tokensBefore`. Of a rollover's record
 * the log it rolled from and the entry that log's talk had come to.
 * A start is {@link START_BYTES}, cut on a whole character.
 *
 * When a thing was said is kept since a page says it over what a
 * person typed, and a record read lean said no day or hour: a far
 * session's page told him what he said and never when. Where the
 * talk had come to is kept since a log that rolled over holds only
 * what its model still saw, and the talk before it is found from
 * that entry in the log before. What a model thought and where a
 * picture stood are kept since a session's page draws both as the
 * session's own screen does; on one log of 20,726 entries they
 * made a lean record a quarter larger, by another's count.
 *
 * This is a cut for size and no redaction: the start of a command, of
 * a file's path, of a failed answer and of a note not shown still
 * cross, as the whole record says them, and so does what a model
 * thought, whole as what it wrote is. A call's argument names, and
 * how many it has, are not bounded.
 */

import { isRecord } from "../record.ts";

/** The most of a text that is not a person's or a model's words. */
const START_BYTES = 1024;

/** The record a log that rolled over keeps of the one before it. */
const ROLLOVER = "session-rollover";

/** `entry` as a lean record says it. */
export function leanEntry(
	entry: Record<string, unknown>,
): Record<string, unknown> {
	return {
		...kept(entry, ["type", "id", "parentId", "timestamp"]),
		...ofItsKind(entry),
	};
}

/** What is kept of `entry` beyond what every entry keeps. */
function ofItsKind(entry: Record<string, unknown>): Record<string, unknown> {
	if (entry.type === "message") {
		return isRecord(entry.message)
			? { message: leanMessage(entry.message) }
			: {};
	}
	if (entry.type === "custom_message") {
		const text = textOf(entry.content);
		return {
			...kept(entry, ["display"]),
			...(text === undefined ? {} : { content: startOf(text) }),
		};
	}
	if (entry.type === "compaction") return kept(entry, ["tokensBefore"]);
	if (entry.type === "custom" && entry.customType === ROLLOVER) {
		return {
			customType: ROLLOVER,
			...(isRecord(entry.data)
				? { data: kept(entry.data, ["parentSession", "parentLeaf"]) }
				: {}),
		};
	}
	return {};
}

/** A message as a lean record says it. */
function leanMessage(
	message: Record<string, unknown>,
): Record<string, unknown> {
	return { ...ofItsRole(message), ...kept(message, ["timestamp"]) };
}

/** What is kept of `message` beyond when it was sent. */
function ofItsRole(message: Record<string, unknown>): Record<string, unknown> {
	const { role, content } = message;
	if (role === "toolResult") {
		const text = message.isError === true ? textOf(content) : undefined;
		const shown = [
			...(text === undefined ? [] : [{ type: "text", text: startOf(text) }]),
			...(Array.isArray(content) ? content.flatMap(pictured) : []),
		];
		return {
			...kept(message, ["role", "toolCallId", "toolName", "isError"]),
			...(shown.length === 0 ? {} : { content: shown }),
		};
	}
	if (role === "bashExecution") {
		return {
			...kept(message, ["role", "exitCode"]),
			...startsOf(message, ["command"]),
		};
	}
	if (role !== "user" && role !== "assistant") return kept(message, ["role"]);
	// Why a model's turn ended, and what failed where one did.
	const ended =
		role === "assistant"
			? {
					...kept(message, ["stopReason"]),
					...startsOf(message, ["errorMessage"]),
				}
			: {};
	if (typeof content === "string") return { role, content, ...ended };
	if (!Array.isArray(content)) return { role, ...ended };
	const parts = content.flatMap((part: unknown) =>
		role === "assistant"
			? [...thought(part), ...leanPart(part)]
			: leanPart(part),
	);
	return { role, content: parts, ...ended };
}

/** The start of each of `names` that `from` holds as a string. */
function startsOf(
	from: Record<string, unknown>,
	names: readonly string[],
): Record<string, unknown> {
	return Object.fromEntries(
		names.flatMap((name) => {
			const value = from[name];
			return typeof value === "string" ? [[name, startOf(value)]] : [];
		}),
	);
}

/**
 * A picture's kind as a log says one: a short word, a slash and a
 * short word. The log's writer chose it, so any other string is left
 * out rather than carried whole.
 */
const KIND = /^[a-z]{1,16}\/[a-z0-9.+-]{1,48}$/u;

/** Where a picture stood, and of what kind: never the picture. */
function pictured(part: unknown): Record<string, unknown>[] {
	if (!isRecord(part) || part.type !== "image") return [];
	const kind = part.mimeType;
	return [
		{
			type: "image",
			...(typeof kind === "string" && KIND.test(kind)
				? { mimeType: kind }
				: {}),
		},
	];
}

/**
 * What a model thought, in its own words. One its provider withheld
 * holds only what the provider reads back, and that and the
 * signature are megabytes no page draws.
 */
function thought(part: unknown): Record<string, unknown>[] {
	if (!isRecord(part) || part.type !== "thinking") return [];
	if (part.redacted === true) return [];
	return typeof part.thinking === "string" && part.thinking !== ""
		? [{ type: "thinking", thinking: part.thinking }]
		: [];
}

/** A part of what a person or a model wrote, where a page shows it. */
function leanPart(part: unknown): Record<string, unknown>[] {
	if (!isRecord(part)) return [];
	if (part.type === "text") {
		return typeof part.text === "string"
			? [{ type: "text", text: part.text }]
			: [];
	}
	if (part.type === "image") return pictured(part);
	if (part.type !== "toolCall") return [];
	const said = isRecord(part.arguments) ? part.arguments : {};
	const starts = Object.entries(said).flatMap(([name, value]) =>
		typeof value === "string" ? [[name, startOf(value)] as const] : [],
	);
	return [
		{
			type: "toolCall",
			...kept(part, ["id", "name"]),
			arguments: Object.fromEntries(starts),
		},
	];
}

/** The words `from` holds under each of `names`, where it holds any. */
function kept(
	from: Record<string, unknown>,
	names: readonly string[],
): Record<string, unknown> {
	return Object.fromEntries(
		names.flatMap((name) => (name in from ? [[name, from[name]]] : [])),
	);
}

/**
 * The text a content is: a string, or its `text` parts each from a
 * line of its own, as whoever reads the log itself joins them.
 */
function textOf(content: unknown): string | undefined {
	if (typeof content === "string") return content;
	if (!Array.isArray(content)) return undefined;
	return content
		.flatMap((part: unknown) =>
			isRecord(part) && part.type === "text" && typeof part.text === "string"
				? [part.text]
				: [],
		)
		.join("\n");
}

/** The start of `text`: no more than {@link START_BYTES}, and no part of a character. */
function startOf(text: string): string {
	// A character is a byte at least, so the start lies in as many
	// characters as it has bytes: only those are encoded, never a huge
	// text whole.
	const head = text.length > START_BYTES ? text.slice(0, START_BYTES) : text;
	const whole = Buffer.from(head, "utf8");
	if (whole.length <= START_BYTES) return head;
	let end = START_BYTES;
	// A byte that continues a character is never where one begins.
	while (end > 0 && ((whole[end] ?? 0) & 0xc0) === 0x80) end--;
	return whole.subarray(0, end).toString("utf8");
}
