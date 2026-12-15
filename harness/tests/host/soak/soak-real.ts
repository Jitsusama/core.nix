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

/** One request the upstream refused, or that never reached it. */
export interface Refusal {
	/** The tag of the turn it was for, or nothing outside the script. */
	readonly tag: string | undefined;
	/** Its HTTP status, or 0 when the upstream was never reached. */
	readonly status: number;
	/** The start of what the upstream said, or the error that kept it from answering. */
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

/**
 * `said` with fixed words wherever it holds `key` as it was sent. An
 * upstream that says back the key it refused would otherwise put it
 * in the slice's log, its report and the conversation pi keeps. One
 * that says it back spelt another way, or a part of it, isn't caught.
 */
function keyless(said: string, key: string): string {
	return key === "" ? said : said.replaceAll(key, KEY_SAID_BACK);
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
 * the upstream refused it or couldn't be reached, nothing otherwise.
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
		const said = whyUnsent(error);
		if (!response.headersSent) response.writeHead(502);
		response.end();
		return { tag, status: 0, said: said.slice(0, REFUSAL_CHARACTERS) };
	}
	response.writeHead(answer.status, {
		"content-type": answer.headers.get("content-type") ?? "text/event-stream",
	});
	if (!answer.ok) {
		// Before the cut, so no key lying across it is left in part.
		const said = keyless(await answer.text(), upstream.key);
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
		throw error;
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
