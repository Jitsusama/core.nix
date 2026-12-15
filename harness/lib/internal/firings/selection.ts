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
 * the record names the one it had, or where the compaction quoted
 * something all the same, which only a classifier's earlier choice
 * allows. So a line with no firing is a compaction that quoted
 * nothing for want of a classifier.
 *
 * One thing stands a compaction out of the count: quoting switched
 * off on purpose, by the excerpt budget at nothing or the classifier
 * setting at `off`. The selection tells the session nothing then
 * either; a zero nobody wanted otherwise is counted.
 *
 * Known wrong: a classifier that was found and whose every call then
 * failed counts as fired, since the record names it.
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
	/** The selection's reason for having no classifier. */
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
	if (typeof record.chosen === "number" && record.chosen > 0) {
		return { fired: 1 };
	}
	return {
		fired: 0,
		why:
			typeof record.unavailable === "string"
				? record.unavailable
				: "no classifier was asked for before the compaction",
	};
}
