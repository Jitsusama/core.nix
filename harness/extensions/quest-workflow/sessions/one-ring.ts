/**
 * One close call rings the person once, however many rows it raises.
 *
 * A close that names several hyphae by id raises a row for each one
 * held for their word (./held-by-id.ts). Each was counted one past
 * the last, which is a new ask to whatever rings, so a call that
 * named five rang five times for what they read as one thing
 * (VV0WMB's ruling, 17 December). The harness rings nothing itself:
 * the bell of their shell lets by unrung an ask whose count is a
 * start's count past the highest that went by it under the same
 * want, reading it as that ask said again
 * (modules/quickshell/WantRaisings.js). So each row a call raises
 * after its first is said that far past the row the call raised
 * before it (`WantMore.past`, lib/internal/session/wants.ts). The
 * first row is the one their list shows, and each of the rest comes
 * up, under that count, as the one before it is answered
 * (lib/guardian/rows-in-order.ts).
 *
 * Where it stops: their daemon's notices go by what an ask says, not
 * by its count, so each row may be told there as it was; and a
 * session's count runs a start's count on for each such row, which
 * wants allow for, since a start counts from the clock.
 */

import type { Wants } from "../../../lib/internal/session/wants.ts";

/** Wants that ring once for one call, and the call's end. */
export interface OneRing {
	/** `inner`, with each new ask after the call's first said past it. */
	readonly wants: Wants;
	/** End the call: an ask raised on these wants after it counts as ever. */
	ends(): void;
}

/**
 * The wants `inner` for the span of one call: the first new ask
 * raised on them counts as ever, and each new one after it is said a
 * start's count past the highest the call has raised, so what rings
 * for an ask reads it as the first said again. An ask kept and
 * raised again under the count it had is the ask it was, and is
 * passed on as it is.
 */
export function ringsOnce(inner: Wants): OneRing {
	let highest: number | undefined;
	let open = true;
	const wants: Wants = {
		...inner,
		raise(kind, said, now, ask, asked, held, answer, more) {
			const again =
				open && highest !== undefined && more?.raised === undefined
					? { ...more, past: Math.max(highest, more?.past ?? 0) }
					: more;
			const lower = inner.raise(
				kind,
				said,
				now,
				ask,
				asked,
				held,
				answer,
				again,
			);
			const raised = open ? inner.namedAs?.(lower)?.raised : undefined;
			if (raised !== undefined) highest = Math.max(highest ?? 0, raised);
			return lower;
		},
	};
	const ends = () => {
		open = false;
	};
	return { wants, ends };
}
