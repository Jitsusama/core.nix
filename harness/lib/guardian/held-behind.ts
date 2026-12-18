/**
 * What a session is told of an act it holds for the person's word
 * behind others (rows-in-order.ts): how many it waits behind, in the
 * words its refusal says.
 *
 * On 18 December a session held a rerun and then the merge that
 * waits on it, and said of both that they stood on the person's
 * list, where one row showed. A refusal that holds an act behind
 * others says so, so its session promises the person no row they
 * can't see.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { heldActs, heldOnRow } from "./wanted.ts";

/**
 * How many acts `session` holds on rows before the act `key`, in the
 * order held: those the person answers before its row comes up. None
 * where it is the row they see, or no row holds it.
 */
export function heldBehind(session: ExtensionContext, key: string): number {
	if (!heldOnRow(session, key)) return 0;
	let ahead = 0;
	for (const act of heldActs(session)) {
		if (act.key === key) return ahead;
		if (heldOnRow(session, act.key)) ahead += 1;
	}
	return 0;
}

/**
 * What a refusal says of `subject`, an act held behind `ahead`
 * others, in the place of saying that it stands on a row: what was
 * done with it, why, and when the person sees it. It ends with no
 * stop, for what its row's answers do to follow.
 */
export function behindTold(ahead: number, subject = "It"): string {
	const others = ahead === 1 ? "1 other act" : `${ahead} other acts`;
	const those = ahead === 1 ? "that one is" : "those are";
	return `${subject} is held behind ${others} this session holds for the person's word, since their launcher shows them one such act of a session at a time: the person sees it on a row of its own once ${those} answered`;
}
