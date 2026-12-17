/**
 * What a session's jobs leave in its log as a carry takes it to another
 * machine.
 *
 * A move to a host on the same machine hands a job's work on, and the
 * session's log says its end where it went (job-workflow's moved.ts).
 * A carry to another machine copies the log and then closes the
 * session, and the close stops what it has out. A command that only
 * waits keeps no carry (ordered-carry.ts), so it was stopped there
 * and named in a note that begins no turn, and a result that had
 * finished and was not yet said was written into the log at the close,
 * after its copy had gone. Neither was said where the session landed:
 * a session whose next turn was to begin at its wait's end rested
 * there with nothing to begin it. On 15 December 2026 the program that
 * empties a machine passed over one session 68 times for a command it
 * had out, since nothing could say that moving it would lose no wait.
 *
 * So the carry asks, before it copies the log, that whoever keeps the
 * session's jobs writes there an end for each job its close stops and
 * each result not yet said, as a move's record holds them. The
 * session's start where it lands says each under its job's own id,
 * which begins a turn there, and the session lays its wait again. A
 * job whose work any machine takes up (`JobCarry.anywhere`), as a wait
 * for word of what the session senses is, is left there as that work
 * and no end: the start runs it again under its id, from what it had
 * read. A carry ordered of the session asks (ordered-carry.ts), and
 * so does the person's own Carry (pausing.ts).
 *
 * The carry and the jobs' keeper live in extensions that may not
 * import each other, so the ask goes on the bus, answered before
 * `emit` returns: nobody there reads as nothing written.
 */

import type { EventBus } from "@earendil-works/pi-coding-agent";
import { isRecord } from "../internal/record.ts";

/** The end of one job a carry's close stops, as its session reads it. */
export interface LeftEnd {
	/** The job's id, as the job list names it. */
	readonly jobId: string;
	readonly label: string;
	/** What the session is told of it where it lands. */
	readonly text: string;
}

/** Asked by a carry to another machine, before it copies the log. */
const JOBS_LEAVE = "jobs:leave:v1";

/** What the ask holds, and what its answer adds. */
interface LeaveAsk {
	readonly session: string;
	readonly ends: readonly LeftEnd[];
	/** Takes back what was written, set by whoever wrote it. */
	back?: () => void;
}

/** Whether a value is one job's end, as this version says one. */
function isLeftEnd(value: unknown): value is LeftEnd {
	return (
		isRecord(value) &&
		typeof value.jobId === "string" &&
		typeof value.label === "string" &&
		typeof value.text === "string"
	);
}

/**
 * Ask on `bus` that `session`'s log holds `ends` and each result not
 * yet said, for its start on another machine to say. Returns how to
 * take that back, for a carry that then doesn't go; nothing where
 * nobody wrote anything. It acts once: a carry that fails and is then
 * found never to have left asks twice, and takes one record back.
 */
export function leaveEnds(
	bus: Pick<EventBus, "emit">,
	session: string,
	ends: readonly LeftEnd[],
): (() => void) | undefined {
	const ask: LeaveAsk = { session, ends };
	bus.emit(JOBS_LEAVE, ask);
	const { back } = ask;
	if (typeof back !== "function") return undefined;
	let taken = false;
	return () => {
		if (!taken) back();
		taken = true;
	};
}

/**
 * Answer each carry's ask with `write`, which answers how to take back
 * what it wrote, or nothing where it wrote nothing. Returns a disposer.
 */
export function answerLeaveEnds(
	bus: Pick<EventBus, "on">,
	write: (
		session: string,
		ends: readonly LeftEnd[],
	) => (() => void) | undefined,
): () => void {
	return bus.on(JOBS_LEAVE, (data) => {
		if (!isRecord(data) || typeof data.session !== "string") return;
		if (!Array.isArray(data.ends) || !data.ends.every(isLeftEnd)) return;
		if (data.back !== undefined) return;
		const back = write(data.session, data.ends);
		if (back) data.back = back;
	});
}
