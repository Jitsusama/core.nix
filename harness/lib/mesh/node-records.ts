/**
 * The records a node's list answers with, as its one answer line holds
 * them, read by a need's road (need-route.ts) and by what it passes by
 * (need-passes-by.ts).
 */

import { isRecord } from "../internal/record.ts";

/** Whether a node answered a list with its records, if none. */
export function lists(line: string | undefined): line is string {
	if (line === undefined) return false;
	try {
		const answer: unknown = JSON.parse(line);
		return isRecord(answer) && Array.isArray(answer.records);
	} catch {
		// Not an answer this reader knows: it listed nothing.
		return false;
	}
}

/** The records a node's list answers with, or none. */
export function recordsOf(line: string): Record<string, unknown>[] {
	let answer: unknown;
	try {
		answer = JSON.parse(line);
	} catch {
		// Not a list this reader knows: it lists nothing.
		return [];
	}
	if (!isRecord(answer) || !Array.isArray(answer.records)) return [];
	return answer.records.filter(isRecord);
}
