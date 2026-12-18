/**
 * One call to autolyse or regress, in the order its steps are taken:
 * what the call's line of theirs answers, what is asked of the
 * changes' hosts, the person's machines and the session's node before
 * anything is counted, the hold for the person's word
 * (../verbs/seal-asked.ts), the seal itself (../verbs/conclude.ts),
 * and what is said and put once it has gone on (./unticked.ts).
 *
 * Apart from the dispatcher (../transitions.ts), which routes an
 * action to its verb and holds no step of one.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { keptRowOf } from "../../../lib/guardian/kept-rows.ts";
import { leftOnItsRow } from "../../../lib/guardian/wanted.ts";
import {
	forgetLeftAtSeal,
	keepAskedAtSeal,
	keepAwaitedAtSeal,
	keepLeftAtSeal,
	sealActKey,
} from "../../../lib/mesh/looks/awaited.ts";
import { saidOfTheirLine, takenInLog } from "../sessions/answered-in-log.ts";
import { heldAtSweep } from "../sessions/held-by-id.ts";
import type { QuestState } from "../state.ts";
import { concludeOrRetire } from "../verbs/conclude.ts";
import {
	changesAskedAtSeal,
	draftsAtRetire,
	rewordedAtSeal,
	saidWithSeal,
	sealHeld,
	startAtSeal,
	undeliveredAtSeal,
} from "../verbs/seal-asked.ts";
import {
	currentSessionId,
	type QuestResult,
	type QuestToolParams,
} from "../verbs/shared.ts";
import { untickedAtSeal, untickedPut } from "./unticked.ts";

/** Autolyse or regress as `params` ask, in the session `ctx`. */
export async function sealCall(
	state: QuestState,
	pi: ExtensionAPI,
	ctx: ExtensionContext,
	action: "conclude" | "retire",
	params: QuestToolParams,
	signal?: AbortSignal,
): Promise<QuestResult> {
	const taken = takenInLog(state, ctx, action, params);
	if (typeof taken === "object") return taken;
	const said = (result: QuestResult) =>
		saidOfTheirLine(result, ctx, action, params, taken);
	// Read before the seal: what it leaves unticked, and for which cell.
	const unticked = untickedAtSeal(state, action, params);
	// Asked before anything is counted, and first, since a change its
	// host says has merged is then held against their machines: only
	// a change read open now, or one whose host won't say, is open.
	const askedAt = await changesAskedAtSeal(state, pi, action, params, signal);
	// A merge is not a delivery, so what the quest merged that no
	// machine of theirs runs is open.
	const undelivered = await undeliveredAtSeal(
		state,
		pi,
		action,
		params,
		signal,
	);
	// A record that names nobody, or a cell only by the cell its work
	// split from, says nothing of who asked the start: its node is asked.
	const start = await startAtSeal(state, params);
	// What a retire would close is said on the row that holds it for
	// their word, so it is counted before the row is raised.
	const closing = await draftsAtRetire(state, action, params);
	// Their "Keep It Open" is kept before the seal may ask them anew.
	const row = sealActKey("conclude", state.questId ?? "");
	const before = leftOnItsRow(ctx, row) ? "left" : keptRowOf(row);
	keepLeftAtSeal(state, before);
	const held = sealHeld(
		state,
		ctx,
		action,
		params,
		undelivered,
		askedAt,
		start,
		closing,
	);
	// A conclude held by the merge alone is kept, so delivery gives it.
	keepAwaitedAtSeal(state, action, held, undelivered);
	// Whether a row stands for their word is read, not taken from the call.
	keepAskedAtSeal(state, before, keptRowOf(row));
	if (held) return said(held);
	const session = currentSessionId(ctx, undefined);
	const sealed = await concludeOrRetire(
		state,
		action,
		params,
		signal,
		rewordedAtSeal(state, ctx, action, params),
		// Where this session's commands start, so a carried tree's git
		// runs where they do.
		session ? { session, cwd: ctx.cwd } : undefined,
		// Read only where the call comes to a sweep, of each quest it
		// names that this session doesn't have loaded.
		() => heldAtSweep(state, pi, ctx, action, params, signal),
	);
	// Sealed by its session: what they were asked before holds nothing after.
	forgetLeftAtSeal(state, sealed.ok && params.dryRun !== true);
	// What it left unticked goes to the cell that asked for it.
	const put = await untickedPut(state, pi.events, unticked, sealed);
	return said(saidWithSeal(put, undelivered));
}
