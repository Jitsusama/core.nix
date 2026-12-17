/**
 * What the session's log counts of an answer the person gave from
 * outside the window (steerer.ts): which ask their words went on to,
 * and an answer that named no ask and that none took. A count is
 * never what the answer rests on, so one that can't be written costs
 * only itself.
 */

import type { Steer } from "../../../lib/mesh/steer.ts";
import { UNNAMED_ENTRY } from "../steer.ts";
import type { MeshState } from "./mesh.ts";

/** The session's log, as far as a count needs it. */
type Log = Pick<MeshState["pi"], "appendEntry">;

/**
 * Write a `type` entry to the session's log, to be counted. A log
 * that can't be written to costs a count, and nothing it counts.
 */
export function counts(
	pi: Log,
	type: string,
	data: Record<string, unknown>,
): void {
	try {
		pi.appendEntry(type, data);
	} catch {
		// The words or the refusal it counts went their way already.
	}
}

/**
 * Count an answer that named no asking and that no ask took, by what
 * it gave: a pick of theirs that is not taken leaves them a row that
 * looks unanswered.
 */
export function countUnnamed(pi: Log, one: Steer): void {
	const picked = one.given !== undefined && "value" in one.given;
	counts(pi, UNNAMED_ENTRY, {
		want: one.want,
		gave: picked ? "pick" : "words",
	});
}
