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
 *
 * A line left to a go is held here, never dropped: a session that
 * closes on a line asking something else and then rests would not
 * say it again. As the go leaves their list the line's holder is
 * told, and raises it where that reply is still the session's last
 * and nothing of the session is to run. A reply ended since lets it
 * go, and so does a command under way, whose end is a run of the
 * session: on 17 December the gated script still ran as they
 * answered, and the line would have rung just after their yes. It is
 * held in memory alone, so a host that restarts loses it.
 */

import type { EventBus } from "@earendil-works/pi-coding-agent";
import { onWants, type WantEvent } from "../../lib/internal/session/wants.ts";
import { waitsOf } from "../../lib/jobs/waits.ts";

/** The go asked of a session's person, by the wants it has heard. */
export interface GoAsked {
	/** Hear the wants `bus` says from now on. Answers what stops it. */
	hears(bus: EventBus): () => void;
	/** When the approval that asks a go began to stand; none where none asks. */
	since(): number | undefined;
	/** Hold a line left to the go: `rise` is called once, as the go leaves. */
	holds(rise: () => void): void;
	/** A reply of the session ended: a line held under an earlier one is let go. */
	passed(): void;
	/** Whether `session` has a command under way, as the bus heard answers. */
	underWay(session: string): boolean;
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
	let held: (() => void) | undefined;
	let heard: EventBus | undefined;
	return {
		hears(bus) {
			heard = bus;
			const deaf = onWants(bus, (want) => {
				if (want.kind !== "approval") return;
				since = goSince(want);
				if (since !== undefined) return;
				const rise = held;
				held = undefined;
				rise?.();
			});
			return () => {
				deaf();
				held = undefined;
				heard = undefined;
			};
		},
		since: () => since,
		holds(rise) {
			held = rise;
		},
		passed() {
			held = undefined;
		},
		underWay: (session) =>
			heard !== undefined && (waitsOf(heard, session)?.length ?? 0) > 0,
	};
}
