/**
 * What show_person is called with, and the pointing a call says.
 */

import type { SaidNoticeKind } from "../../../lib/internal/session/notice-kind.ts";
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
	readonly noticeKind?: SaidNoticeKind;
	readonly withdraw?: boolean;
}

/**
 * What show_person adds to its answer for a kind of notice said on a
 * look with choices: such a look waits on the person, which is worked
 * out from what it is and never a session's to say, so the kind is
 * left off and the session is told why.
 */
export const NOTICE_KIND_LEFT_OFF =
	"Its noticeKind was left off: a look with choices needs them, which is worked out from what it is and never said.";

/** Whether `params` say a kind of notice the look can't keep. */
export function noticeKindLeftOff(params: ShowPersonParams): boolean {
	return params.noticeKind !== undefined && (params.choices?.length ?? 0) > 0;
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
		...(params.noticeKind && !noticeKindLeftOff(params)
			? { noticeKind: params.noticeKind }
			: {}),
	};
}
