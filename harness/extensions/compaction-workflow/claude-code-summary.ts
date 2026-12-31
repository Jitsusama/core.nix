/**
 * The `claude-code` provider: write the compaction summary of a session
 * on a Claude Code model from the conversation it last sent, through
 * Claude Code itself, ahead of the compaction as well as on the spot.
 *
 * The `conversation` provider splices the Anthropic request the session
 * last sent, which a Claude Code session never builds: Claude Code
 * makes its own request in its own process, so pi's payload hook never
 * fires and the provider declines every such model. Until this, every
 * compaction of a Claude Code session waited on pi's summariser on the
 * spot, which reads a clipped text copy of the history uncached.
 *
 * Here the transcript the session last sent is kept as pi handed it to
 * the model, after every other extension's change, and the summary is
 * asked by sending it again with the reply, any tool results since and
 * one closing instruction, through the model registry, which routes it
 * to Claude Code. Claude Code marks its requests for an hour's cache,
 * so the prefix is read back from cache, the model sees every token it
 * summarises, and it is one call.
 *
 * Anything it can't do cleanly it declines, with the reason, and the
 * host asks the next provider. The kept transcript lives only in the
 * process, so the first compaction after a reload or a restart goes to
 * the next provider.
 */

import type { Api, Model } from "@earendil-works/pi-ai";
import {
	convertToLlm,
	type ExtensionAPI,
} from "@earendil-works/pi-coding-agent";
import {
	type CompactionProvider,
	type CompactionRequest,
	type CompactionWritten,
	combinedFocus,
} from "../../lib/compaction/provider.ts";
import {
	readSummary,
	SUMMARY_SPAN,
	summaryInstruction,
} from "../../lib/compaction/summary.ts";
import { isTransientFailure } from "../../lib/internal/errors/model-failure.ts";
import { summaryCeiling } from "./ceiling.ts";
import { neededRoom, unsentMessages, windowRoom } from "./conversation.ts";
import { kindRead, kindsToName, sayKindOf } from "./kind.ts";
import { ratesOf } from "./listed-rates.ts";

/** Marks a compaction entry's details as written by this provider. */
export const CLAUDE_CODE_PROVIDER_ID = "claude-code";

/** The API the Claude Code provider registers its models under. */
export const CLAUDE_CODE_API = "claude-code-stream-json";

/** Beside the conversation provider, which declines these models. */
const CLAUDE_CODE_PRECEDENCE = 110;

/** Claude Code marks every breakpoint for an hour's cache. */
const CACHE_LIFETIME_MS = 60 * 60_000;

/** Slack under the lifetime, for the time the request takes to arrive. */
const CACHE_EXPIRY_MARGIN_MS = 30_000;

/** pi prices models in dollars per million tokens. */
const TOKENS_PER_PRICE_UNIT = 1_000_000;

/** A message as pi holds it, before it is turned into the model's. */
type AgentMessage = Parameters<typeof convertToLlm>[0][number];

/** The transcript the session last sent, as the model was handed it. */
interface SentTranscript {
	readonly messages: readonly AgentMessage[];
	readonly leafId: string | null;
	readonly modelId: string;
	readonly at: number;
}

type Planned =
	| {
			ok: true;
			model: Model<Api>;
			sent: SentTranscript;
			tail: readonly AgentMessage[];
			room?: number;
	  }
	| { ok: false; reason: string };

/**
 * Keep each transcript a Claude Code session sends, and write summaries
 * of it when the host asks. Register it after every other extension's
 * `context_with_system` handler, so what it keeps is what was sent.
 */
export function claudeCodeProvider(pi: ExtensionAPI): CompactionProvider {
	let sent: SentTranscript | null = null;

	pi.on("context_with_system", async (event, ctx) => {
		const model = ctx.model;
		sent =
			model?.api === CLAUDE_CODE_API
				? {
						messages: event.messages,
						leafId: ctx.sessionManager.getLeafId(),
						modelId: model.id,
						at: Date.now(),
					}
				: null;
		return undefined;
	});
	pi.on("session_compact", async (event, ctx) => {
		sent = null;
		await sayKindOf(
			pi.events,
			ctx,
			event.compactionEntry,
			CLAUDE_CODE_PROVIDER_ID,
		);
	});
	pi.on("session_start", async () => {
		sent = null;
	});

	return {
		id: CLAUDE_CODE_PROVIDER_ID,
		precedence: CLAUDE_CODE_PRECEDENCE,
		followsFocus: true,
		assess(request) {
			const planned = plan(request, sent, Date.now());
			if (!planned.ok) return planned;
			return { ok: true, dollars: priced(request, planned.model) };
		},
		async write(request, signal) {
			const planned = plan(request, sent, Date.now());
			if (!planned.ok) return planned;
			try {
				return await writeFrom(pi, request, planned, signal);
			} catch (error) {
				return {
					ok: false,
					reason: error instanceof Error ? error.message : String(error),
				};
			}
		},
	};
}

/** Everything that decides, before any call, whether the cache can be used. */
function plan(
	request: CompactionRequest,
	sent: SentTranscript | null,
	now: number,
): Planned {
	const model = request.ctx.model;
	if (!model) return { ok: false, reason: "no model is selected" };
	if (model.api !== CLAUDE_CODE_API) {
		return { ok: false, reason: `the ${model.api} API is not Claude Code's` };
	}
	// The kept transcript is the one that overflowed, so sending it
	// again with more on the end can only fail the same way.
	if (request.reason === "overflow") {
		return {
			ok: false,
			reason: "the last request overflowed the context window",
		};
	}
	if (!sent) return { ok: false, reason: "nothing has been sent this session" };
	if (sent.modelId !== model.id) {
		return { ok: false, reason: "the model changed since the last request" };
	}
	if (now - sent.at > CACHE_LIFETIME_MS - CACHE_EXPIRY_MARGIN_MS) {
		return { ok: false, reason: "the cached conversation may have expired" };
	}
	const tail = unsentMessages(request.branch, sent.leafId);
	if (!tail.ok) return tail;
	const room = windowRoom(request, model);
	if (room !== undefined && room < neededRoom(request)) {
		return {
			ok: false,
			reason: "too little of the window is left to write the summary",
		};
	}
	return {
		ok: true,
		model,
		sent,
		tail: tail.messages,
		...(room !== undefined ? { room } : {}),
	};
}

/** Reading the context back from cache, and writing the summary. */
function priced(request: CompactionRequest, model: Model<Api>): number {
	const rates = ratesOf(model, request.ctx.modelRegistry);
	const read = rates.cacheRead > 0 ? rates.cacheRead : rates.input;
	return (
		(request.contextTokens * read +
			request.expectedOutputTokens * rates.output) /
		TOKENS_PER_PRICE_UNIT
	);
}

async function writeFrom(
	pi: ExtensionAPI,
	request: CompactionRequest,
	planned: Extract<Planned, { ok: true }>,
	signal: AbortSignal,
): Promise<CompactionWritten> {
	const { ctx } = request;
	const { model, sent } = planned;
	const maxTokens = Math.min(
		request.maxSummaryTokens,
		model.maxTokens,
		planned.room ?? Number.POSITIVE_INFINITY,
	);
	const replacedTokens = request.replacedTokens;
	const ceilingTokens = summaryCeiling(
		ctx.sessionManager.getSessionId(),
		process.env.PI_COMPACTION_SUMMARY_CEILING,
	);
	const kinds = kindsToName(request.branch, model);
	const instruction = summaryInstruction({
		hasPreviousSummary: request.hasPreviousSummary,
		customInstructions: combinedFocus(request.focus),
		...(replacedTokens !== undefined
			? {
					length: {
						replacedTokens,
						maxOutputTokens: maxTokens,
						...(ceilingTokens !== undefined ? { ceilingTokens } : {}),
						...(request.afterCap === true ? { halved: true } : {}),
					},
				}
			: {}),
		...(kinds !== undefined ? { kinds } : {}),
	});
	const messages = convertToLlm([
		...sent.messages,
		...planned.tail,
		{
			role: "user",
			content: [{ type: "text", text: instruction }],
			timestamp: Date.now(),
		},
	]);
	const thinking = pi.getThinkingLevel();
	// No session id: Claude Code keeps a warm process per session, and a
	// summary sent through it would leave the session's next turn a
	// history it never had. The cache is the API's, so it is read anyway.
	const reply = await ctx.modelRegistry
		.streamSimple(
			model,
			{ messages },
			{
				signal,
				maxTokens,
				...(thinking !== "off" ? { reasoning: thinking } : {}),
			},
		)
		.result();
	const read = readSummary(reply);
	if (!read.ok) {
		return {
			ok: false,
			reason: read.reason,
			...(isTransientFailure(reply) ? { retryable: true } : {}),
			...(reply.stopReason === "length" ? { capped: true } : {}),
		};
	}
	const usage = reply.usage;
	if (kinds === undefined) {
		return { ok: true, text: `${SUMMARY_SPAN}\n\n${read.text}`, usage };
	}
	const { summary, kind } = kindRead(read.text);
	if (!summary) return { ok: false, reason: "the summary was empty" };
	return {
		ok: true,
		text: `${SUMMARY_SPAN}\n\n${summary}`,
		usage,
		...(kind !== undefined ? { details: { kind } } : {}),
	};
}
