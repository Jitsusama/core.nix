/**
 * A pick on a look, as the session that laid it is told: the message
 * the mesh writes, and what a reader of the session's log takes from
 * one.
 *
 * The mesh tells a session of a pick in a sentence, and until a held
 * review's row nothing read that sentence back. The review tools now
 * do: a session told the person pressed to post a review, whose node
 * holds no such press, got an answer of theirs it could not act on,
 * and keeps a line for it. They and the mesh import neither the
 * other, so the sentence and its reading live here, side by side,
 * and one can't move without the other.
 */

import { isRecord } from "../../internal/record.ts";

/** The custom type a pick told to a session is written under. */
export const LOOK_PICKED = "mesh-look-picked";

/**
 * What a session is told where the person picked `label` on the look
 * titled `title`, which opens `target`.
 */
export function pickedSaid(
	label: string,
	title: string,
	target: string,
): string {
	return `The person picked "${label}" on the look "${title}" (${target}).`;
}

/** {@link pickedSaid}'s sentence: the label first, what it opens last. */
const PICKED = /^The person picked "(.+?)" on the look ".*" \((.+)\)\.$/s;

/**
 * The pick the session-log entry `entry` tells of: the label picked
 * and what its look opens. Nothing where it is no telling of a pick,
 * as one that says they saw a look or answered in their own words.
 */
export function pickedIn(
	entry: unknown,
): { readonly label: string; readonly target: string } | undefined {
	if (
		!isRecord(entry) ||
		entry.type !== "custom_message" ||
		entry.customType !== LOOK_PICKED ||
		typeof entry.content !== "string"
	) {
		return undefined;
	}
	const [, label, target] = PICKED.exec(entry.content) ?? [];
	return label === undefined || target === undefined
		? undefined
		: { label, target };
}
