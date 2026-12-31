/**
 * The `pi` provider: write the summary with pi's own summariser, the
 * one pi runs when no extension answers a compaction.
 *
 * It is last in the chain because it is the dearest: it serialises the
 * history into a fresh, uncached request. What running it through the
 * host buys over leaving the compaction to pi is everything the host
 * does around a summary: the focus other extensions contribute is
 * followed, their appendix is kept, and the attempt is recorded beside
 * the ones before it.
 *
 * It writes only on the spot, since it needs pi's preparation of the
 * compaction, and declines only when there is no model to write with.
 *
 * It is the summariser of every session on a model the conversation
 * provider can't ask, so the summary of such a session that may be
 * moved up is asked through its focus to name the kind its work has
 * been, and that kind is said once the compaction lands (see
 * `kind.ts`).
 */

import { compact, type ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { PI_PROVIDER_ID } from "../../lib/compaction/chain.ts";
import { focusNamingKind } from "../../lib/compaction/pi-kind.ts";
import {
	type CompactionProvider,
	combinedFocus,
} from "../../lib/compaction/provider.ts";
import { kindReadOfPi, kindsToNameOfPi, sayKindOf } from "./kind.ts";

/** Asked after every other provider unless the chain says otherwise. */
const PI_PRECEDENCE = 1000;

/**
 * Why a summary asked for its kind is refused where the line was all
 * a part of it held: the stretch that part stood for would be in no
 * checkpoint.
 */
export const KIND_LINE_ALONE =
	"the summary, or a part of it, was its kind line alone";

/** pi prices models in dollars per million tokens. */
const TOKENS_PER_PRICE_UNIT = 1_000_000;

/** The headers that carry a value; a null one means leave it unset. */
function presentHeaders(
	headers: Readonly<Record<string, string | null>> | undefined,
): Record<string, string> | undefined {
	if (!headers) return undefined;
	return Object.fromEntries(
		Object.entries(headers).filter(
			(entry): entry is [string, string] => entry[1] !== null,
		),
	);
}

/** A compaction with pi's summariser. */
export function piSummaryProvider(pi: ExtensionAPI): CompactionProvider {
	pi.on("session_compact", async (event, ctx) => {
		await sayKindOf(pi.events, ctx, event.compactionEntry, PI_PROVIDER_ID);
	});
	return {
		id: PI_PROVIDER_ID,
		precedence: PI_PRECEDENCE,
		followsFocus: true,
		assess(request) {
			if (request.timing === "ahead") {
				return {
					ok: false,
					reason: "pi's summariser writes only when the compaction comes",
				};
			}
			const model = request.ctx.model;
			if (!model) return { ok: false, reason: "no model is selected" };
			// Uncached: the whole context is read at the input price.
			const dollars =
				(request.contextTokens * model.cost.input +
					request.expectedOutputTokens * model.cost.output) /
				TOKENS_PER_PRICE_UNIT;
			return { ok: true, dollars };
		},
		async write(request, signal) {
			const { ctx, preparation } = request;
			const model = ctx.model;
			if (!model) return { ok: false, reason: "no model is selected" };
			if (!preparation) {
				return { ok: false, reason: "pi's summariser needs its preparation" };
			}
			try {
				const auth = await ctx.modelRegistry.getApiKeyAndHeaders(model);
				if (!auth.ok || !auth.apiKey) {
					return { ok: false, reason: "no credentials for the model" };
				}
				const focus = combinedFocus(request.focus);
				const kinds = kindsToNameOfPi(request.branch, model);
				// The host appends the file lists itself, as it does for
				// every provider, so pi is handed none to append.
				const result = await compact(
					{
						...preparation,
						fileOps: { read: new Set(), edited: new Set(), written: new Set() },
					},
					model,
					auth.apiKey,
					presentHeaders(auth.headers),
					kinds === undefined ? focus : focusNamingKind(focus, kinds),
					signal,
					pi.getThinkingLevel(),
					// Through the registry, since the global streamer knows
					// no API an extension registered, such as Claude Code's.
					(streamModel, context, options) =>
						ctx.modelRegistry.streamSimple(streamModel, context, options),
					undefined,
					undefined,
					undefined,
					ctx.sessionManager.getSessionId(),
				);
				const { usage } = result;
				if (kinds === undefined) {
					return { ok: true, text: result.summary, usage };
				}
				const { summary, kind } = kindReadOfPi(result.summary, preparation);
				// A reason of its own, so the compactions the ask itself cost
				// a second writing can be counted apart from an empty reply.
				if (!summary) return { ok: false, reason: KIND_LINE_ALONE };
				return {
					ok: true,
					text: summary,
					usage,
					...(kind !== undefined ? { details: { kind } } : {}),
				};
			} catch (error) {
				return {
					ok: false,
					reason: error instanceof Error ? error.message : String(error),
				};
			}
		},
	};
}
