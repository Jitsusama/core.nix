/**
 * What the session's log counts of an answer the person gave from
 * outside the window (steerer.ts): which ask their words went on to,
 * an answer that named no ask and that none took, and a pick a
 * guard's gate turned back for want of the node's window vouch. A
 * count is never what the answer rests on, so one that can't be
 * written costs only itself.
 */

import { ANSWER_UNVOUCHED } from "../../../lib/guardian/approval-vouch.ts";
import type { Steer } from "../../../lib/mesh/steer.ts";
import { ANSWER_UNNAMED_WHY, UNNAMED_ENTRY } from "../steer.ts";
import type { MeshState } from "./mesh.ts";
import { ANSWER_CLEARING_UNVOUCHED } from "./steer-cleared.ts";

/** The session's log, as far as a count needs it. */
type Log = Pick<MeshState["pi"], "appendEntry">;

/**
 * The log entry that says a guard's gate turned a pick back because
 * no node vouched it was given at a window of the person's own: the
 * approval it was for and what the node proved of it, never the pick.
 */
export const UNVOUCHED_PICK_ENTRY = "mesh-gate-pick-unvouched";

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
function countUnnamed(pi: Log, one: Steer): void {
	const picked = one.given !== undefined && "value" in one.given;
	counts(pi, UNNAMED_ENTRY, {
		want: one.want,
		gave: picked ? "pick" : (clearing(one) ?? "words"),
	});
}

/**
 * What the node proved of an answer a gate turned back: that a page
 * gave it, that the person's login gave it at no window, or nothing,
 * where no node spoke for it and it was read by the name its file
 * claims. Only their login is their own hand proved: a page proves
 * no key of theirs, and a file's name is anybody's to sign.
 */
function proved(one: Steer): "page" | "login" | "nothing" {
	if (one.page) return "page";
	return one.asked === undefined ? "nothing" : "login";
}

/**
 * Count a pick a guard's gate turned back for want of the node's
 * window vouch, by the approval it was for, what the node proved and
 * the surface it proved, where it proved one.
 */
function countUnvouched(pi: Log, one: Steer): void {
	const surface = one.asked?.surface;
	const gave = clearing(one);
	counts(pi, UNVOUCHED_PICK_ENTRY, {
		want: one.want,
		...(gave === undefined ? {} : { gave }),
		proved: proved(one),
		...(surface === undefined ? {} : { surface }),
	});
}

/** That `one` gave a clearing, which is no pick and no words. */
function clearing(one: Steer): "clearing" | undefined {
	const cleared = one.given !== undefined && "cleared" in one.given;
	return cleared ? "clearing" : undefined;
}

/**
 * Count the answer `one` that no ask took, where `why` is one the log
 * keeps a count of: it named no asking, or a guard's gate turned it
 * back unvouched, a clearing as a pick. Any other why, and an answer
 * taken, counts nothing.
 */
export function countUntaken(pi: Log, one: Steer, why?: string): void {
	if (why === ANSWER_UNNAMED_WHY) countUnnamed(pi, one);
	const unvouched =
		why === ANSWER_UNVOUCHED || why === ANSWER_CLEARING_UNVOUCHED;
	if (unvouched) countUnvouched(pi, one);
}
