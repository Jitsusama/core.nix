/**
 * The soak's real-model slice: its provider passing each request on to a
 * real model rather than answering from the script. The script's mock
 * takes any conversation; a real API refuses one whose tool results don't
 * follow their calls or whose thinking was changed, which is how a host
 * that carried, parked or restored a conversation wrongly shows, so the
 * slice counts every refusal. The request goes on as pi sent it but for
 * the model, named here, and the soak's rules added to the system
 * prompt, which tell the model what each kind of turn asks of it, as the
 * mock's script does, so the script, its prompts and both sides stay as
 * they are. A real model's words differ run to run and side to side, so
 * a slice's records are compared by their shape: what each entry is, who
 * said it, how it stopped and which tools it called. The key comes from
 * the soak's own environment and goes only in the request's header to
 * the upstream, never to either side of the soak, a file or a log;
 * where the upstream is and which variable holds the key are the
 * machine's to say (`upstream/soak-upstream.ts`).
 */
import type { IncomingHttpHeaders, ServerResponse } from "node:http";
import { isRecord } from "../../../lib/internal/record.ts";
import { JOB } from "./soak-provider.ts";

/** Where a slice's requests go on to, and as what. */
export interface Upstream {
	/** The Anthropic-messages base, such as `https://models.tideline.example/apis/anthropic`. */
	readonly baseUrl: string;
	/** The key the upstream takes, sent as `x-api-key`. */
	readonly key: string;
	/** The model every request is sent on as. */
	readonly model: string;
}

/** One request the upstream refused, that never reached it, or whose answer it cut off. */
export interface Refusal {
	/** The tag of the turn it was for, or nothing outside the script. */
	readonly tag: string | undefined;
	/** Its HTTP status, a cut answer's 200 among them, or 0 when the upstream was never reached. */
	readonly status: number;
	/** The start of what the upstream said, or the error that kept it from answering or cut its answer. */
	readonly said: string;
}

/** How much of a refusal's words a report keeps. */
const REFUSAL_CHARACTERS = 500;

/** The headers a request takes on to the upstream from pi's, by lower-case name. */
const CARRIED_HEADERS = ["anthropic-version", "anthropic-beta", "accept"];

/** The system prompt's addition: what each soak turn asks of the model. */
export const SOAK_RULES = [
	"You are being soak-tested. Each message names a tag such as c3-t41 and",
	"a kind, as in 'soak c3-t41 echo, please'. Do exactly what the kind asks,",
	"say nothing else, and end your last answer of the turn with 'ack <tag>.'",
	"- echo, abort or anything else: answer 'heard, ack <tag>.'",
	"- read: call the read tool on notes.txt, then answer 'done, ack <tag>.'",
	"- bash: run 'echo soak bash <tag>' with the bash tool, then answer 'done, ack <tag>.'",
	`- job: run '${JOB}' with the bash tool in the background (background: true), then answer 'done, ack <tag>.'`,
	"- long: answer 119 lines reading 'line 1' to 'line 119', then a last line 'ack <tag>.'",
	"- steer: run 'echo soak steer <tag>' with the bash tool. When a message",
	"  'soak <tag> steered, please' comes, answer 'steered, ack <tag>.'",
	"Asked to summarise the conversation, summarise it briefly as asked.",
].join("\n");

/** The request pi sent, as it goes on: the slice's model, and the soak's rules after pi's system prompt. */
export function throughBody(
	body: Readonly<Record<string, unknown>>,
	model: string,
): Record<string, unknown> {
	const rules = { type: "text", text: SOAK_RULES };
	const { system } = body;
	const withRules =
		typeof system === "string"
			? [{ type: "text", text: system }, rules]
			: Array.isArray(system)
				? [...system, rules]
				: [rules];
	return { ...body, model, system: withRules };
}

/** The headers a request goes on with: pi's version and betas, and the upstream's key in place of the soak's. */
export function throughHeaders(
	incoming: IncomingHttpHeaders,
	key: string,
): Record<string, string> {
	const headers: Record<string, string> = {
		"content-type": "application/json",
		"x-api-key": key,
	};
	for (const name of CARRIED_HEADERS) {
		const value = incoming[name];
		if (typeof value === "string") headers[name] = value;
	}
	return headers;
}

/** What fetch says of every request it tried to send that got no answer. */
const TRIED = "fetch failed";

/** What stands in for fetch's words of a request it wouldn't try. */
export const UNTRIED =
	"the request was refused before it was sent, in words kept from here since they quote what was refused, which may be a header's value. A slice's gate takes no key that is refused so, so see what the soak itself sends, in passOn of tests/host/soak/soak-real.ts, then run again";

/** What stands where an upstream's refusal said the key back. */
export const KEY_SAID_BACK = "(the key it was sent, kept from here)";

/** What stands where an upstream's refusal ended before its words did. */
export const CUT_OFF =
	"(its refusal's words were cut off before their end, and none is kept)";

/** What stands where an upstream's answer ended before its stream did. */
export const ANSWER_CUT_OFF =
	"(its answer was cut off before its end, and pi's side was cut with it)";

/**
 * The fewest characters of a key, in a row, that are kept from a
 * refusal: a gateway quotes a key by its opening or its end as often
 * as whole. A key shorter than this is kept from it only whole.
 */
const PART_AT_LEAST = 8;

/**
 * The most of a refusal's words that are read for a key and handed
 * on. No API's refusal is as long, and a gateway's error page that
 * is longer would hold the soak's one loop while each of its
 * characters is weighed against the key's. The whole of it is still
 * taken off the wire first, so this bounds the weighing and not the
 * memory a page takes.
 */
export const READ_CHARACTERS = 32_768;

/** A character a refusal may hold at one place, and where the next begins. */
interface Reading {
	readonly character: string;
	readonly next: number;
}

/** A row of a key's characters a refusal holds: how many, and where it ends. */
interface Row {
	readonly length: number;
	readonly end: number;
}

/** A character spelt by its code, as JSON and a URL each do. */
const SPELT = /\\u([0-9a-f]{4})|%([0-9a-f]{2})|\\(.)/iuy;

/**
 * What `said` may read as at `at`: the character that stands there,
 * and, where an escape begins there, the one it spells: `\u003c`,
 * `%3C` and `\/` are each one character, in either case of their
 * digits.
 */
function readingsAt(said: string, at: number): Reading[] {
	const readings = [{ character: said.charAt(at), next: at + 1 }];
	SPELT.lastIndex = at;
	const spelt = SPELT.exec(said);
	if (spelt === null) return readings;
	const code = spelt[1] ?? spelt[2];
	const character =
		code === undefined
			? (spelt[3] ?? "")
			: String.fromCharCode(Number.parseInt(code, 16));
	readings.push({ character, next: at + spelt[0].length });
	return readings;
}

/** Where each of `key`'s characters stands in it. */
function placesOf(key: string): Map<string, number[]> {
	const places = new Map<string, number[]>();
	for (let at = 0; at < key.length; at++) {
		const character = key.charAt(at);
		places.set(character, [...(places.get(character) ?? []), at]);
	}
	return places;
}

/** Where `said` stands after `wanted`, read either way from each of `from`. */
function after(
	said: string,
	from: readonly number[],
	wanted: string,
): number[] {
	const next = new Set<number>();
	for (const at of from) {
		for (const reading of readingsAt(said, at)) {
			if (reading.character === wanted) next.add(reading.next);
		}
	}
	return [...next];
}

/**
 * The longest row of `key`'s characters `said` holds from `at`, each
 * character read either way: a key said in JSON has some of its
 * characters behind escapes and the rest as they stand, and its own
 * characters may spell an escape.
 */
function rowAt(
	said: string,
	at: number,
	key: string,
	places: ReadonlyMap<string, readonly number[]>,
): Row {
	let longest: Row = { length: 0, end: at };
	const starts = readingsAt(said, at).flatMap(
		({ character }) => places.get(character) ?? [],
	);
	for (const start of new Set(starts)) {
		let reached = [at];
		let length = 0;
		while (start + length < key.length) {
			const next = after(said, reached, key.charAt(start + length));
			if (next.length === 0) break;
			reached = next;
			length++;
		}
		if (length > longest.length)
			longest = { length, end: Math.max(...reached) };
	}
	return longest;
}

/**
 * `said` with fixed words wherever it holds `key`, or eight of its
 * characters in a row: as it was sent, and as JSON or a URL spells
 * it, a character by its code or behind a backslash. An upstream
 * that says back the key it refused would otherwise put it in the
 * slice's log, its report and the conversation pi keeps, and one
 * that answers in JSON escapes a quote, a backslash or a slash of
 * it. Each character of a row is read either way, as its escape
 * spells it or as it stands, so a key whose own characters spell an
 * escape is caught whole however the rest of it is said. Not caught:
 * fewer than eight of its characters, a key encoded twice over, and
 * one said in another form altogether, as base64 or with a page's
 * entities for its marks. Taking a part out
 * tells whoever reads the result that the part is the key's: a
 * refusal that says back words its asker chose would answer a guess
 * at eight characters, which the soak's scripted requests don't give.
 */
export function keyless(said: string, key: string): string {
	if (key === "") return said;
	const places = placesOf(key);
	const atLeast = Math.min(PART_AT_LEAST, key.length);
	let kept = "";
	let at = 0;
	// Whether what is kept ends on a backslash that escapes nothing yet.
	let open = false;
	while (at < said.length) {
		const row = rowAt(said, at, key, places);
		const character = row.length >= atLeast ? undefined : said.charAt(at);
		// A row may begin in the second half of an escaped backslash: the
		// first half is given its pair back, or it would escape the fixed
		// words, which is no JSON.
		kept += character ?? (open ? `\\${KEY_SAID_BACK}` : KEY_SAID_BACK);
		open = character === "\\" && !open;
		at = character === undefined ? row.end : at + 1;
	}
	return kept;
}

/** What stands in for a cause that says nothing of itself. */
const NO_CAUSE = "and its cause says nothing more";

/**
 * What the cause of a request tried and unanswered says: its own
 * words, the words of each try where it made several, as it does for
 * a host of two addresses, or its code where it has no words.
 */
function causeSaid(cause: unknown): string {
	if (cause instanceof AggregateError) {
		const each = cause.errors
			.map(causeSaid)
			.filter((said) => said !== NO_CAUSE);
		if (each.length > 0) return each.join("; ");
	}
	if (!(cause instanceof Error)) return NO_CAUSE;
	if (cause.message !== "") return cause.message;
	const code: unknown = Reflect.get(cause, "code");
	return typeof code === "string" && code !== "" ? code : NO_CAUSE;
}

/**
 * What an answer cut off mid-stream is counted as saying: the fixed
 * words, and after them the failure's own and its cause's, which
 * tell an upstream that hung up from a stall and from a body that
 * wouldn't decode.
 */
function cutOffSaying(error: unknown): string {
	const cause = error instanceof Error ? error.cause : undefined;
	const words = [causeSaid(error), causeSaid(cause)]
		.filter((said) => said !== NO_CAUSE)
		.join(": ");
	if (words === "") return ANSWER_CUT_OFF;
	return `${ANSWER_CUT_OFF} Its stream ended saying: ${words}`;
}

/**
 * Why a request never reached an answer. Where fetch tried to send
 * it, its own words are the same for every cause and its cause's are
 * the network's, which tell a redirect it refused from a host of no
 * address and a network that is down. Where it wouldn't try, its
 * words quote what it refused, and a key with a line break inside it
 * is a header's value it refuses: fixed words stand in for those.
 */
export function whyUnsent(error: unknown): string {
	if (!(error instanceof Error) || error.message !== TRIED) return UNTRIED;
	return `${TRIED}: ${causeSaid(error.cause)}`;
}

/**
 * Send `body` on to `upstream` and stream its answer back on `response`,
 * as it came, until the soak's side goes. Resolves with the refusal when
 * the upstream refused it, couldn't be reached or hung up mid-answer,
 * nothing otherwise. An answer the upstream ends cleanly but short of
 * its last event is passed on as it came and counted as none: only a
 * stream that fails is told from a whole one here.
 */
export async function passOn(
	body: Readonly<Record<string, unknown>>,
	incoming: IncomingHttpHeaders,
	upstream: Upstream,
	response: ServerResponse,
	tag: string | undefined,
): Promise<Refusal | undefined> {
	const gone = new AbortController();
	response.on("close", () => gone.abort());
	let answer: Response;
	try {
		answer = await fetch(`${upstream.baseUrl}/v1/messages`, {
			method: "POST",
			headers: throughHeaders(incoming, upstream.key),
			body: JSON.stringify(throughBody(body, upstream.model)),
			signal: gone.signal,
			// A request sent again where the upstream points would carry
			// the key there, to a place the machine never named.
			redirect: "error",
		});
	} catch (error) {
		if (gone.signal.aborted) return undefined;
		const said = keyless(whyUnsent(error), upstream.key);
		if (!response.headersSent) response.writeHead(502);
		response.end();
		return { tag, status: 0, said: said.slice(0, REFUSAL_CHARACTERS) };
	}
	response.writeHead(answer.status, {
		"content-type": answer.headers.get("content-type") ?? "text/event-stream",
	});
	if (!answer.ok) {
		let words: string;
		try {
			words = await answer.text();
		} catch {
			// The soak's side went as the refusal was read: no refusal.
			if (gone.signal.aborted) return undefined;
			// An upstream that hung up mid-refusal: a fault to count, and
			// not the end of a paid run. What it had said is in no hand.
			words = CUT_OFF;
		}
		// Before the cut to its start, so no key lying across that cut is
		// left in part; after the cut to what is read at all.
		const said = keyless(words.slice(0, READ_CHARACTERS), upstream.key);
		response.end(said);
		return {
			tag,
			status: answer.status,
			said: said.slice(0, REFUSAL_CHARACTERS),
		};
	}
	try {
		for await (const chunk of answer.body ?? []) {
			// The soak's side went mid-answer: an abort, which takes no more.
			if (response.destroyed) return undefined;
			response.write(chunk);
		}
	} catch (error) {
		// The fetch ends with an abort when the soak's side goes: no refusal.
		if (gone.signal.aborted) return undefined;
		// An upstream that hung up mid-answer: a fault to count, and not
		// the end of a paid run. pi's side is cut as the upstream's was,
		// since an answer ended cleanly there would read as a whole one.
		response.destroy();
		const said = keyless(cutOffSaying(error), upstream.key);
		return {
			tag,
			status: answer.status,
			said: said.slice(0, REFUSAL_CHARACTERS),
		};
	}
	response.end();
	return undefined;
}

/** Tokens a slice's answers took, by how the upstream bills them. */
export interface Usage {
	readonly input: number;
	readonly output: number;
	readonly cacheRead: number;
	readonly cacheWrite: number;
}

/** The ways a usage counts tokens, as pi records them. */
const USAGE_NAMES = ["input", "output", "cacheRead", "cacheWrite"] as const;

/** The tokens every answer in `logs` took, as pi recorded each message's usage. */
export function usageOf(
	logs: readonly (readonly Readonly<Record<string, unknown>>[])[],
): Usage {
	const total = { input: 0, output: 0, cacheRead: 0, cacheWrite: 0 };
	for (const entry of logs.flat()) {
		const usage = isRecord(entry.message) ? entry.message.usage : undefined;
		if (!isRecord(usage)) continue;
		for (const name of USAGE_NAMES) {
			const count = usage[name];
			if (typeof count === "number") total[name] += count;
		}
	}
	return total;
}

/**
 * An entry by its shape alone: its type, what kind of custom entry it
 * is, and for a message who said it, how it stopped, what its parts are
 * and which tools it called, without the words a real model chooses.
 */
export function shapeOf(
	entry: Readonly<Record<string, unknown>>,
): Record<string, unknown> {
	const shape: Record<string, unknown> = { type: entry.type };
	if (typeof entry.customType === "string") shape.customType = entry.customType;
	const { message } = entry;
	if (!isRecord(message)) return shape;
	const parts = Array.isArray(message.content) ? message.content : [];
	return {
		...shape,
		role: message.role,
		...(message.stopReason === undefined
			? {}
			: { stopReason: message.stopReason }),
		...(typeof message.toolName === "string"
			? { toolName: message.toolName }
			: {}),
		parts: parts.map((part) =>
			isRecord(part)
				? part.type === "toolCall"
					? `toolCall:${String(part.name)}`
					: String(part.type)
				: typeof part,
		),
	};
}
