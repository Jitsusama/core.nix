/**
 * The kind of work a summary names, for a session that may be moved
 * up: whether its summary is asked for the line, what the reply's
 * line says, and the kind said on the bus once the compaction lands.
 *
 * Only a session its start put on a role other than building, and
 * still on that start's model, is asked (lib/roles/drift.ts): every
 * other summary is asked for exactly as it was, and its reply kept
 * whole. Both summarisers ask it, each in its own way: the harness's
 * own closes its instruction on the ask (lib/compaction/summary.ts),
 * and pi's is handed it as its focus (lib/compaction/pi-kind.ts),
 * where the session runs on a model the harness's own can't ask at
 * all. That way of asking was measured on GPT-6.3 Astra at high
 * alone. Any other model off that API is asked the same, unmeasured,
 * since nothing else would ever ask it and a needless move costs
 * money alone. A summary pi's writes for a session the harness's own
 * could have asked, as when its cache has expired, is asked no line,
 * as before: the harness's own asks at its next compaction, in the
 * way that was measured for it. The kind is kept in the compaction's
 * details, under what the provider kept, and each provider says the
 * kind of a summary it wrote itself, so one a provider outside these
 * two wrote names no kind and moves nothing. Nor is any summary asked
 * on a machine that has turned the move up off.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { takeKindLines } from "../../lib/compaction/pi-kind.ts";
import type { CompactionPreparation } from "../../lib/compaction/provider.ts";
import { takeKindLine } from "../../lib/compaction/summary.ts";
import { isRecord } from "../../lib/internal/record.ts";
import {
	isWorkKind,
	KINDS_MEAN,
	movesUpFrom,
	moveUpOff,
	sayKindNamed,
	type WorkKind,
} from "../../lib/roles/index.ts";

/**
 * What each kind means, where the summary of a session on `branch`,
 * running on `model`, is to name one; nothing where it is asked for
 * none.
 */
export function kindsToName(
	branch: readonly unknown[],
	model: { readonly provider: string; readonly id: string },
): string | undefined {
	if (movesUpFrom(branch, model) === undefined) return undefined;
	// Read only for a session that would be asked, and as it is asked:
	// the switch turns the move off under sessions already running.
	return moveUpOff() ? undefined : KINDS_MEAN;
}

/** The one API the harness's own summariser can ask a model over. */
export const CONVERSATION_API = "anthropic-messages";

/**
 * What each kind means, where the summary pi's summariser writes of
 * a session on `branch`, running on `model`, is to name one: as
 * {@link kindsToName} says, and only for a model the harness's own
 * summariser can't ask.
 */
export function kindsToNameOfPi(
	branch: readonly unknown[],
	model: {
		readonly provider: string;
		readonly id: string;
		readonly api: string;
	},
): string | undefined {
	if (model.api === CONVERSATION_API) return undefined;
	return kindsToName(branch, model);
}

/**
 * A reply's summary less its kind line, and the kind the line named,
 * where it named one. A line that names no kind is taken off too.
 */
export function kindRead(reply: string): { summary: string; kind?: WorkKind } {
	const { summary, word } = takeKindLine(reply);
	return isWorkKind(word) ? { summary, kind: word } : { summary };
}

/**
 * The summary pi's summariser wrote from `preparation` less its kind
 * lines, and the kind the stretch's line named, where it named one.
 * The summary is empty where a part of it was its kind line alone.
 */
export function kindReadOfPi(
	text: string,
	preparation: CompactionPreparation,
): { summary: string; kind?: WorkKind } {
	const { summary, word } = takeKindLines(text, {
		split: preparation.isSplitTurn && preparation.turnPrefixMessages.length > 0,
		history: preparation.messagesToSummarize.length,
		opening: preparation.turnPrefixMessages.length,
	});
	return isWorkKind(word) ? { summary, kind: word } : { summary };
}

/**
 * Say the kind the summary of the landed compaction `entry` named,
 * where `summariser` wrote it and it named one, and wait for what is
 * done of it.
 */
export async function sayKindOf(
	events: { emit(channel: string, data: unknown): void },
	ctx: ExtensionContext,
	entry: unknown,
	summariser: string,
): Promise<void> {
	if (!isRecord(entry) || typeof entry.id !== "string") return;
	const { details } = entry;
	if (!isRecord(details) || details.summariser !== summariser) return;
	const kind = isRecord(details.provider) ? details.provider.kind : undefined;
	if (isWorkKind(kind)) await sayKindNamed(events, ctx, kind, entry.id);
}
