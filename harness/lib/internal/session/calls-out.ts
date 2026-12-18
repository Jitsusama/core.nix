/**
 * What a pi says as it ends with a tool call unanswered.
 *
 * Node ends a process once nothing it counts as live is left,
 * whatever promise is still awaited, and it counts no timer or socket
 * that was unref'd. A tool whose call waits on nothing else holds
 * nothing, so a pi with no window, which only its work keeps running,
 * ended in the middle of its run with status 0 and nothing said: on
 * 17 December 13 of 45 headless runs did, each read as a run that
 * had finished with no answer.
 *
 * Node emits `beforeExit` only as it ends for want of work, never for
 * an exit that was asked for or a signal, so a call still out then
 * will never be answered. The pi says which on stderr, once, and ends
 * with {@link CALLS_OUT_EXIT} unless a code was set already. It keeps
 * nothing running: what mends such an end is the tool's own wait
 * holding the process, and this only keeps the next one from passing
 * for a run that finished.
 */

/** The status a pi ends with when a tool call was out: sysexits' internal software error. */
export const CALLS_OUT_EXIT = 70;

/** Milliseconds in a second, for how long a call was out. */
const MS_PER_SECOND = 1000;

/** A tool call that was started and hasn't ended. */
export interface CallOut {
	name: string;
	/** How long it has been out, in milliseconds. */
	outMs: number;
}

/** The part of a process the watch listens on. */
export interface EndsForWantOfWork {
	on(event: "beforeExit", listener: () => void): unknown;
	off(event: "beforeExit", listener: () => void): unknown;
}

/** What the watch needs of its process. */
export interface CallsOutOptions {
	/** The process, for the event node emits as it ends for want of work. */
	events: EndsForWantOfWork;
	/** A clock in milliseconds that only moves forward. */
	now: () => number;
	/** Told once, with the calls out, as the process ends with any. */
	ending: (calls: readonly CallOut[]) => void;
}

/** A watch over one session's tool calls. */
export interface CallsOut {
	/** A call has started. */
	started(id: string, name: string): void;
	/** A call has ended, however it ended. */
	ended(id: string): void;
	/** Stops watching, as when the session ends. */
	stop(): void;
}

/** Watches for the process ending with a tool call out. */
export function watchCallsOut(options: CallsOutOptions): CallsOut {
	const out = new Map<string, { name: string; at: number }>();
	let told = false;
	function onBeforeExit(): void {
		// Node emits it again where a listener leaves work behind.
		if (told || out.size === 0) return;
		told = true;
		const now = options.now();
		options.ending(
			[...out.values()].map(({ name, at }) => ({ name, outMs: now - at })),
		);
	}
	options.events.on("beforeExit", onBeforeExit);
	return {
		started(id, name) {
			out.set(id, { name, at: options.now() });
		},
		ended(id) {
			out.delete(id);
		},
		stop() {
			options.events.off("beforeExit", onBeforeExit);
			out.clear();
		},
	};
}

/** The line a pi says on stderr as it ends with `calls` out. */
export function callsOutLine(calls: readonly CallOut[]): string {
	const named = calls
		.map(({ name, outMs }) => `${name}, out ${seconds(outMs)} s`)
		.join("; ");
	const count =
		calls.length === 1
			? "a tool call unanswered"
			: `${calls.length} tool calls unanswered`;
	return `pi: ended with ${count} (${named}): nothing held the process open while it waited, so the run is unfinished and status is ${CALLS_OUT_EXIT}. The tool's wait must hold the process.`;
}

/** Milliseconds as seconds, to one decimal. */
function seconds(ms: number): string {
	return (ms / MS_PER_SECOND).toFixed(1);
}
