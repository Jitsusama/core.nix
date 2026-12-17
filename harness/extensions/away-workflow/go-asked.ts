/**
 * The go a gate asks of a session's person, as its wants say it.
 *
 * A call a guard gates raises a panel, which stands on their list as
 * an approval and rings. Where the call runs in the background its
 * session may end a reply meanwhile, and a reply closing on a
 * `Needs you:` line that asks them to approve that call stood beside
 * the approval as a question and rang again: on 17 December one
 * session's approval stood from 17:24:23Z and its question from
 * 17:26:00Z, 96 seconds apart, for one go. So such a line is left to
 * the approval's row while a go is asked (here.ts), and this says
 * whether one is.
 *
 * A go is the session's approval as its wants say it now, where that
 * is no look's ask, which is weighed by the look's own rule, and no
 * call held for their return, which asks nothing of them now. It is
 * read from the bus the wants are said on, as a launcher reads it,
 * so what is known here is what their list shows: a look raised over
 * a panel covers its row, and is no go for as long as it does.
 */

import type { EventBus } from "@earendil-works/pi-coding-agent";
import { onWants, type WantEvent } from "../../lib/internal/session/wants.ts";

/** The go asked of a session's person, by the wants it has heard. */
export interface GoAsked {
	/** Hear the wants `bus` says from now on. Answers what stops it. */
	hears(bus: EventBus): () => void;
	/** When the approval that asks a go began to stand; none where none asks. */
	since(): number | undefined;
}

/** Since when `want`, an approval, asks a go of the person; none where it asks none. */
function goSince(want: WantEvent): number | undefined {
	if (want.said === null) return undefined;
	if (want.held === true || want.ask?.look !== undefined) return undefined;
	return Date.parse(want.since);
}

/** Nothing heard yet, so no go asked. */
export function goAsked(): GoAsked {
	let since: number | undefined;
	return {
		hears: (bus) =>
			onWants(bus, (want) => {
				if (want.kind === "approval") since = goSince(want);
			}),
		since: () => since,
	};
}
