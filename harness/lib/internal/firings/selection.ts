/**
 * A compaction, as the count of the compaction classifier judges it.
 *
 * The harness's compaction asks the selection
 * (`extensions/compaction-selection-provider`) which of the words it
 * drops are worth quoting after the summary, and the selection chooses
 * with a classifier model. It says what it did in a record the
 * compaction entry keeps as `details.contributions.selection`; this
 * reads that record and nothing else, so the count needs no hand in
 * the selection.
 *
 * The condition holds for a compaction that carries the record: the
 * selection was asked. A compaction with none (pi's own summary where
 * the harness's stood down, or a pi without the selection) holds
 * nothing, since no classifier was due. The classifier fired where
 * the record names the one it had. It did not where the record names
 * none and the compaction quoted nothing: the line keeps the
 * selection's reason where it gave one, and none where the selection
 * had not learnt whether it has a classifier, since the count knows
 * no more than that.
 *
 * Two things stand a compaction out of the count. One is quoting
 * switched off on purpose, by the excerpt budget at nothing, which
 * quotes nothing whatever the classifier, or by the classifier
 * setting at `off`, which is how the selection is told none is
 * wanted. The other is a compaction with no classifier that quoted
 * something all the same: what an earlier classifier tagged stays on
 * the session and is quoted at every later compaction, so it says
 * nothing of a classifier now. Counted as fired it would hide one
 * that was lost, and counted as not it would make the notice's
 * "none of the words it dropped" untrue.
 *
 * Known wrong: a classifier that was found and whose every call then
 * failed counts as fired, since the record names it. A session still
 * quoting an earlier classifier's tags is not counted, so on a
 * machine that lost its classifier only the sessions begun since
 * show it.
 */

import { isRecord } from "../record.ts";

/** The compaction classifier, as the file names it. */
export const CLASSIFIER = "classifier";

/** The setting that names the classifier, or switches it `off`. */
const CLASSIFIER_SETTING = "PI_COMPACTION_CLASSIFIER";

/** The selection's record among a compaction's contributions. */
const SELECTION_RECORD = "selection";

/** What the record says where the selection was never to quote. */
const QUOTING_OFF = "off";

/** What a compaction comes to: whether the classifier fired, and why not. */
export interface SelectionFiring {
	readonly fired: number;
	/** The selection's reason for having no classifier, where it gave one. */
	readonly why?: string;
}

/**
 * What the compaction whose entry carries `details` comes to for the
 * classifier's count under `env`, or nothing where it holds nothing;
 * see the module comment.
 */
export function selectionFiring(
	details: unknown,
	env: Readonly<Record<string, string | undefined>>,
): SelectionFiring | undefined {
	if (!isRecord(details) || !isRecord(details.contributions)) return undefined;
	const record = details.contributions[SELECTION_RECORD];
	if (!isRecord(record)) return undefined;
	if (record.nothingQuoted === QUOTING_OFF) return undefined;
	if (env[CLASSIFIER_SETTING]?.trim() === QUOTING_OFF) return undefined;
	if (typeof record.label === "string") return { fired: 1 };
	if (typeof record.chosen === "number" && record.chosen > 0) return undefined;
	return typeof record.unavailable === "string"
		? { fired: 0, why: record.unavailable }
		: { fired: 0 };
}
