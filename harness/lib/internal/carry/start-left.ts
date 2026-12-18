/**
 * What is said of a checkout a carry takes nothing of though files
 * never added lie in it: each stays, for its age (older-files.ts) or
 * as read for a credential or read by nothing
 * (credential-files.ts), and nothing else in it is the session's
 * own. Its session is told which stayed, so it reads as no loss
 * where it lands.
 */

import { count } from "../../ui/count.ts";
import type { Kept } from "./credential-files.ts";
import type { Older } from "./older-files.ts";

/**
 * The files never added that stay in such a checkout: its top,
 * those older than its session, none where every one was made
 * since, and those kept back as read for a credential or unread.
 */
export type Left = Older & {
	readonly folder: string;
	readonly kept?: Kept;
};

/**
 * Why the checkout at `folder` holds nothing a carry takes, and what
 * stays in it, where `older` or `kept` names a file never added
 * that does; nothing where neither does.
 */
export function leftClean(
	folder: string,
	older: Older | undefined,
	kept: Kept | undefined,
): { readonly why: string; readonly left: Left } | undefined {
	if (older === undefined && kept === undefined) return undefined;
	const tracked =
		"a remote has every commit of its branch, no file git tracks in it is changed";
	const aged =
		older === undefined
			? undefined
			: `${count(older.count, "file")} never added ${older.since === "unknown" ? "can't be weighed against a start nothing says" : "lay there before its session began"}`;
	const left: Left = {
		...(older ?? { count: 0, names: [], since: "unknown" }),
		folder,
		...(kept === undefined ? {} : { kept }),
	};
	if (kept === undefined) {
		return {
			why: `It holds nothing of its session's own: ${tracked}, and its ${aged}.`,
			left,
		};
	}
	const read = `${count(kept.matched + kept.unread, "file")} never added that would have gone ${kept.matched + kept.unread === 1 ? "reads" : "read"} as holding a credential or went unread for one`;
	return {
		why: `It holds nothing a carry takes: ${tracked}, and its ${aged === undefined ? read : `${aged} and its ${read}`}.`,
		left,
	};
}
