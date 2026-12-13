/**
 * What show_person is called with, and the pointing a call says.
 */

import type { Pointing } from "../../../lib/mesh/looks/looks.ts";

/** What show_person is called with: a pointing, or a withdraw of one. */
export interface ShowPersonParams {
	readonly kind: Pointing["kind"];
	readonly target: string;
	readonly title?: string;
	readonly happened?: string;
	readonly matters?: string;
	readonly stake?: string;
	readonly act?: string;
	readonly choices?: readonly string[];
	readonly follows?: readonly string[];
	readonly thread?: string;
	readonly withdraw?: boolean;
}

/**
 * The pointing `params` say at `target`, as the tool read it. Said in
 * the second form always, so a look made from the tool carries what
 * happened and why it matters (Joel, 22 November: the look list is
 * inscrutable).
 */
export function pointingSaid(
	params: ShowPersonParams,
	target: string,
): Pointing {
	return {
		kind: params.kind,
		target,
		title: params.title ?? "",
		why: "",
		ask: "",
		happened: params.happened ?? "",
		matters: params.matters ?? "",
		act: params.act ?? "",
		...(params.stake ? { stake: params.stake } : {}),
		...(params.choices ? { choices: params.choices } : {}),
		...(params.follows ? { follows: params.follows } : {}),
		...(params.thread ? { thread: params.thread } : {}),
	};
}
