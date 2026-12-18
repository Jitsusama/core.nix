/**
 * Which program of the harness is stopping a session's run, said for
 * as long as the stop takes to make.
 *
 * In pi's window a program's stop of the run empties pi's queue too:
 * each line waiting there goes back into the editor unsent, as it
 * does when the person presses Escape, and nothing in pi says which
 * of the two emptied it. A program stops a run through `stopRunAs`,
 * which names it and its reason while pi makes the stop, and what
 * records how a queued line left
 * (`extensions/observability-workflow/queued.ts`) reads that name as
 * the queue empties. A queue emptied with no name said was emptied by
 * pi's own call, which only the person's key makes.
 */

import {
	type SessionContext,
	type SessionRef,
	sessionSlot,
} from "../../core/session/index.ts";

/** A program stopping a run, and why it does. */
export interface RunStopper {
	/** The program, by the folder it lives in. */
	readonly by: string;
	/** Why it stops the run, in a few plain words. */
	readonly why: string;
}

/** A session's context, as far as stopping its run needs it. */
type Stoppable = SessionContext & { abort?(): void };

interface Stopping {
	now?: RunStopper;
}

function stopping(ref: SessionRef): Stopping {
	return sessionSlot<Stopping>("pi:harness:run-stopper", ref, () => ({}));
}

/** The program stopping the session's run at this instant, where one is. */
export function runStopper(ref: SessionRef): RunStopper | undefined {
	return stopping(ref).now;
}

/**
 * Stop the session's run as the program `by`, for the reason `why`:
 * pi's own stop, with the program named while it is made.
 */
export function stopRunAs(ctx: Stoppable, by: string, why: string): void {
	const slot = stopping(ctx);
	const before = slot.now;
	slot.now = { by, why };
	try {
		ctx.abort?.();
	} finally {
		slot.now = before;
	}
}
