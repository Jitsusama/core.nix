/**
 * What a bash call that is only a timer leaves for another machine to
 * run it again from (lib/internal/priority/only-timer.ts says what a
 * timer is; shell-workflow's timer-again.ts runs one again).
 *
 * It is plain data, kept in the session's log by a carry to another
 * machine, and beside a kept call's own record (carried.ts) through a
 * move on one machine, so a timer taken up by a host is still one any
 * machine takes up after it.
 */

import type { CarriedWork } from "../../jobs/index.ts";

/** The kind of work a timer leaves for another machine. */
export const TIMER_WORK = "shell-timer";

/** What another machine runs a timer again from. */
export interface TimerWork extends CarriedWork {
	readonly kind: typeof TIMER_WORK;
	/** The call's command, as it was first run. */
	readonly command: string;
	/** When the call first started, in milliseconds since the epoch. */
	readonly startedAt: number;
	/** When its time limit ends it, if it had one. */
	readonly deadline?: number;
}

/** Whether a value is a timer's work, as this version says one. */
export function isTimerWork(work: unknown): work is TimerWork {
	if (typeof work !== "object" || work === null) return false;
	const { kind, command, startedAt, deadline } = work as Record<
		string,
		unknown
	>;
	return (
		kind === TIMER_WORK &&
		typeof command === "string" &&
		typeof startedAt === "number" &&
		Number.isFinite(startedAt) &&
		(deadline === undefined ||
			(typeof deadline === "number" && Number.isFinite(deadline)))
	);
}
