/**
 * The kind of work a summary names, for a session that may be moved
 * up: whether its summary is asked for the line, what the reply's
 * line says, and the kind said on the bus once the compaction lands.
 *
 * Only a session its start put on a role other than building, and
 * still on that start's model, is asked (lib/roles/drift.ts): every
 * other summary is asked for exactly as it was, and its reply kept
 * whole. The kind is kept in the compaction's details, under what the
 * provider kept, and said only of a summary this harness's own
 * summariser wrote: pi's summariser is asked no such line, so a
 * compaction it wrote names no kind and moves nothing. Nor is any
 * summary asked on a machine that has turned the move up off.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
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

/**
 * A reply's summary less its kind line, and the kind the line named,
 * where it named one. A line that names no kind is taken off too.
 */
export function kindRead(reply: string): { summary: string; kind?: WorkKind } {
	const { summary, word } = takeKindLine(reply);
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
