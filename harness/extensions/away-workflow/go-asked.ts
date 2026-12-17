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
 * held in the session's file too, as no want, so nothing lists it:
 * a host that ends takes the approval with it, and before the line
 * was held it was a question in that file, said again at a start.
 * So a start says what the file holds, a new asking, or holds it
 * again where an approval stands. A session with no window and no
 * host keeps no file, as for its wants.
 */

import type {
	EventBus,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { hosted } from "../../lib/core/session/index.ts";
import {
	type HeldLine,
	readHeld,
	writeHeld,
} from "../../lib/internal/session/kept-wants.ts";
import { onWants, type WantEvent } from "../../lib/internal/session/wants.ts";
import { waitsOf } from "../../lib/jobs/waits.ts";

/** The go asked of a session's person, by the wants it has heard. */
export interface GoAsked {
	/** Hear the wants `bus` says from now on. Answers what stops it. */
	hears(bus: EventBus): () => void;
	/** When the approval that asks a go began to stand; none where none asks. */
	since(): number | undefined;
	/**
	 * Hold `line`, left to the go, for `ctx`'s session. `rise` is
	 * called once, as the go leaves with no command of it under way.
	 */
	holds(ctx: ExtensionContext, line: HeldLine, rise: () => void): void;
	/** A run of the session ended, however it did: a line held is let go. */
	passed(): void;
	/**
	 * Take up the line the file of `ctx`'s session holds at its start:
	 * `say` is called with it now, or as a go that stands again leaves.
	 */
	restored(ctx: ExtensionContext, say: (line: HeldLine) => void): void;
}

/** A line held, and the session whose command under way lets it go. */
interface Held {
	readonly session: string;
	readonly rise: () => void;
}

/** Whether `ctx`'s session keeps a file, as it does for its wants. */
function keeps(ctx: ExtensionContext): boolean {
	return ctx.hasUI === true || hosted() !== undefined;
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
	let held: Held | undefined;
	let heard: EventBus | undefined;
	/** The session whose file holds a line now. */
	let kept: string | undefined;
	const unkeep = () => {
		if (kept !== undefined) writeHeld(kept, undefined);
		kept = undefined;
	};
	const underWay = (session: string) =>
		heard !== undefined && (waitsOf(heard, session)?.length ?? 0) > 0;
	return {
		hears(bus) {
			heard = bus;
			const deaf = onWants(bus, (want) => {
				if (want.kind !== "approval") return;
				since = goSince(want);
				if (since !== undefined) return;
				const left = held;
				held = undefined;
				// Out of the file first: a line that rises is kept as a want.
				unkeep();
				if (left !== undefined && !underWay(left.session)) left.rise();
			});
			return () => {
				deaf();
				held = undefined;
				heard = undefined;
			};
		},
		since: () => since,
		holds(ctx, line, rise) {
			const session = ctx.sessionManager.getSessionId();
			held = { session, rise };
			if (!keeps(ctx)) return;
			writeHeld(session, line);
			kept = session;
		},
		passed() {
			held = undefined;
			unkeep();
		},
		restored(ctx, say) {
			if (!keeps(ctx)) return;
			const session = ctx.sessionManager.getSessionId();
			const line = readHeld(session);
			if (line === undefined) return;
			kept = session;
			if (since !== undefined) {
				held = { session, rise: () => say(line) };
				return;
			}
			unkeep();
			say(line);
		},
	};
}
