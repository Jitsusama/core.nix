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
 * call its `id`, its `name`, the start of each argument that is
 * a string and each that is a number, a yes or no or nothing, as
 * given; of a model's turn why it ended (`stopReason`) and the
 * start of its `errorMessage`; of a tool's answer the call it
 * answers (`toolCallId`), its `toolName` and `isError`, each
 * picture it held as a place, and only where it failed the start of
 * its text, ahead of them; of a command a person ran the start
 * of its `command` and its `exitCode`, never what it printed. Of a
 * note its `display` and its text: as much as {@link NOTE_BYTES}
 * of one that is shown, the start of one that is not. Of a compaction its `tokensBefore`. Of a rollover's record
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
 * A message, a note or a compaction that the pass below left nothing
 * out of and cut nothing of, of what a page's reader holds, says so:
 * `leanWhole: true`, the one key here that is no log's own, named so
 * that pi never writes it. Whoever opens an entry in place asks for
 * it whole only where that gains something, and an entry that says
 * no such key, as every one from a reader before the word, is taken
 * as short, as is a message of a role or with a part of a kind not
 * known here. It is set by
 * the steps that drop and cut, as they do, and never by a second
 * look at the entry. What no reader of a page
 * holds is no part of it: what a command printed, what a turn cost,
 * a picture's bytes, a thought its provider withheld.
 *
 * This is a cut for size and no redaction: the start of a command, of
 * a file's path, of a failed answer and of a note not shown still
 * cross, as the whole record says them, and so does what a model
 * thought, whole as what it wrote is. A call's argument names, and
 * how many it has, are not bounded.
 *
 * A call's number, yes or no and nothing are kept since most calls
 * are given one beside their words (a time allowed, where to read
 * from), and with each left out most calls said they were short: a
 * page then asked for each again, whole, to gain a few bytes. A
 * list, or names within a name, is still left out: it has no bound.
 *
 * A note that is shown is what a peer or a program said to the
 * session, and a page draws it as it draws what a person typed.
 * Several peers' messages can come as one note, and a page draws a
 * row for each: by its start alone a far session's page shows the
 * first of them and none of the rest, with nothing to say so. Of the
 * 5,477 shown notes of one real session three hold more than one,
 * 1,960 are longer than a start and the longest is 17,375 bytes;
 * whole they are 7.2 MB where their starts are 3.7 MB.
 */

import { isRecord } from "../record.ts";

/** The most of a text that is not a person's or a model's words. */
const START_BYTES = 1024;

/**
 * The most of a note that is shown: more than any such note seen,
 * and well under the megabyte a reader of these lines takes of one.
 */
const NOTE_BYTES = 64 * 1024;

/** The record a log that rolled over keeps of the one before it. */
const ROLLOVER = "session-rollover";

/** Whether one pass over an entry left out or cut what a page holds. */
interface Pass {
	short: boolean;
}

/** The word an entry says where `pass` left it whole, and else nothing. */
function wholeness(pass: Pass): Record<string, unknown> {
	return pass.short ? {} : { leanWhole: true };
}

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
	const pass: Pass = { short: false };
	if (entry.type === "message") {
		if (!isRecord(entry.message)) return {};
		const message = leanMessage(entry.message, pass);
		return { message, ...wholeness(pass) };
	}
	if (entry.type === "custom_message") {
		const text = textOf(entry.content);
		const most = entry.display === true ? NOTE_BYTES : START_BYTES;
		// A note's pictures are not said, where a message's are.
		if (Array.isArray(entry.content) && entry.content.some(isPicture))
			pass.short = true;
		return {
			...kept(entry, ["display"]),
			...(text === undefined ? {} : { content: startOf(text, pass, most) }),
			...wholeness(pass),
		};
	}
	if (entry.type === "compaction") {
		if (typeof entry.summary === "string" && entry.summary !== "")
			pass.short = true;
		return { ...kept(entry, ["tokensBefore"]), ...wholeness(pass) };
	}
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
	pass: Pass,
): Record<string, unknown> {
	return { ...ofItsRole(message, pass), ...kept(message, ["timestamp"]) };
}

/** What is kept of `message` beyond when it was sent. */
function ofItsRole(
	message: Record<string, unknown>,
	pass: Pass,
): Record<string, unknown> {
	const { role, content } = message;
	if (role === "toolResult") {
		const printed = textOf(content);
		const text = message.isError === true ? printed : undefined;
		// What a call that passed printed is left out whole.
		if (text === undefined && printed !== undefined && printed !== "")
			pass.short = true;
		const shown = [
			...(text === undefined
				? []
				: [{ type: "text", text: startOf(text, pass) }]),
			...(Array.isArray(content)
				? content.flatMap((part: unknown) => pictured(part, pass))
				: []),
		];
		return {
			...kept(message, ["role", "toolCallId", "toolName", "isError"]),
			...(shown.length === 0 ? {} : { content: shown }),
		};
	}
	if (role === "bashExecution") {
		return {
			...kept(message, ["role", "exitCode"]),
			...startsOf(message, ["command"], pass),
		};
	}
	if (role !== "user" && role !== "assistant") {
		// Of a role not known here, nothing says what was left out.
		pass.short = true;
		return kept(message, ["role"]);
	}
	// Why a model's turn ended, and what failed where one did.
	const ended =
		role === "assistant"
			? {
					...kept(message, ["stopReason"]),
					...startsOf(message, ["errorMessage"], pass),
				}
			: {};
	if (typeof content === "string") return { role, content, ...ended };
	if (!Array.isArray(content)) return { role, ...ended };
	const parts = content.flatMap((part: unknown) =>
		role === "assistant"
			? [...thought(part), ...leanPart(part, pass)]
			: leanPart(part, pass),
	);
	return { role, content: parts, ...ended };
}

/** The start of each of `names` that `from` holds as a string. */
function startsOf(
	from: Record<string, unknown>,
	names: readonly string[],
	pass: Pass,
): Record<string, unknown> {
	return Object.fromEntries(
		names.flatMap((name) => {
			const value = from[name];
			return typeof value === "string" ? [[name, startOf(value, pass)]] : [];
		}),
	);
}

/**
 * A picture's kind as a log says one: a short word, a slash and a
 * short word. The log's writer chose it, so any other string is left
 * out rather than carried whole.
 */
const KIND = /^[a-z]{1,16}\/[a-z0-9.+-]{1,48}$/u;

/** Whether `part` is a picture, as a log keeps one. */
function isPicture(part: unknown): boolean {
	return isRecord(part) && part.type === "image";
}

/** Where a picture stood, and of what kind: never the picture. */
function pictured(part: unknown, pass: Pass): Record<string, unknown>[] {
	if (!isRecord(part) || part.type !== "image") return [];
	const kind = part.mimeType;
	if (typeof kind !== "string") return [{ type: "image" }];
	if (KIND.test(kind)) return [{ type: "image", mimeType: kind }];
	pass.short = true;
	return [{ type: "image" }];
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
function leanPart(part: unknown, pass: Pass): Record<string, unknown>[] {
	if (!isRecord(part)) return [];
	if (part.type === "text") {
		return typeof part.text === "string"
			? [{ type: "text", text: part.text }]
			: [];
	}
	if (part.type === "image") return pictured(part, pass);
	// What a model thought is said beside this, where it is said.
	if (part.type === "thinking") return [];
	if (part.type !== "toolCall") {
		// Of a kind not known here, nothing says what was left out.
		pass.short = true;
		return [];
	}
	const given = part.arguments;
	const said = isRecord(given) ? given : {};
	// Words given as no list of names are left out, where any were.
	if (!isRecord(given) && given !== undefined && given !== null)
		pass.short = true;
	const starts = Object.entries(said).flatMap(
		([name, value]): (readonly [string, unknown])[] => {
			if (typeof value === "string") return [[name, startOf(value, pass)]];
			if (isPlain(value)) return [[name, value]];
			pass.short = true;
			return [];
		},
	);
	return [
		{
			type: "toolCall",
			...kept(part, ["id", "name"]),
			arguments: Object.fromEntries(starts),
		},
	];
}

/**
 * Whether `value` is a number, a yes or no or nothing: a few bytes
 * however it is said, and said again here as the log's writer said
 * it, so it is kept as given.
 */
function isPlain(value: unknown): value is number | boolean | null {
	return (
		value === null || typeof value === "number" || typeof value === "boolean"
	);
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

/**
 * The start of `text`: no more than `most` bytes, and no part
 * of a character. `pass` is told where that is less than the text.
 */
function startOf(text: string, pass: Pass, most = START_BYTES): string {
	// A character is a byte at least, so the start lies in as many
	// characters as it has bytes: only those are encoded, never a huge
	// text whole.
	const head = text.length > most ? text.slice(0, most) : text;
	const whole = Buffer.from(head, "utf8");
	if (whole.length <= most) {
		if (head.length < text.length) pass.short = true;
		return head;
	}
	pass.short = true;
	let end = most;
	// A byte that continues a character is never where one begins.
	while (end > 0 && ((whole[end] ?? 0) & 0xc0) === 0x80) end--;
	return whole.subarray(0, end).toString("utf8");
}
