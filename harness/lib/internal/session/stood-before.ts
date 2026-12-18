/**
 * When an act first asked the person, where the session that asked
 * was cut off with the asking unanswered and asks again on its
 * return.
 *
 * A call's approval raised again by the call made again said nothing
 * of when it first stood: an ask 83 minutes old was named anew and
 * read a minute old on the person's list. The record a cut leaves
 * names each act that stood (cut-off-record.ts, `CutWait`); the
 * session that returns keeps them here, and the gate that asks one
 * again takes its first start from here, to say beside the new one
 * (`firstSince`, first-since.ts). An act is taken once: an asking
 * after that one stands from its own start.
 *
 * What is kept lasts until its act is asked or the session starts
 * anew, and no longer than its session. Nothing ages it within the
 * session: the same act, to the byte, asked hours after the return
 * is the ask the person never answered, and is said as old as that.
 */

import { sessionSlot } from "../../core/session/index.ts";
import type { CutWait } from "./cut-off-record.ts";

/** When each act first stood, in ms, by its sum. */
const before = () =>
	sessionSlot<Map<string, number>>(
		"pi:approval-stood-before",
		undefined,
		() => new Map(),
	);

/** Keep what the cut this session returns from left standing. */
export function standBefore(waited: readonly CutWait[]): void {
	const acts = before();
	acts.clear();
	for (const wait of waited)
		if (wait.act !== undefined) acts.set(wait.act, wait.since);
}

/**
 * Take when `act` first stood, where the cut this session returned
 * from left it standing: answered once, and nothing for an act no
 * gate summed.
 */
export function takeFirstStood(act: string | undefined): number | undefined {
	if (act === undefined) return undefined;
	const acts = before();
	const since = acts.get(act);
	acts.delete(act);
	return since;
}
