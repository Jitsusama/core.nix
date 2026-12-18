/**
 * What the tests of a call moving to the background share: a job host
 * that records what it is asked to hold, one whose jobs a test can
 * stop, a script handed off as a job, a call that runs until told to
 * end, what a call answered, and how long each waits.
 */

import {
	type AgentToolResult,
	createEventBus,
} from "@earendil-works/pi-coding-agent";
import { afterEach } from "vitest";
import { runOrHandOff } from "../../../../lib/jobs/hand-off.ts";
import {
	announceJobHost,
	type JobSpec,
	jobStopReason,
} from "../../../../lib/jobs/index.ts";

/** The conversation calling: one per test process, as each pi has its own. */
export const SESSION = `test-${process.pid}`;

/** A minute, as a call waits before it moves on its own. */
export const MINUTE_MS = 60_000;

/**
 * How long a test waits for a call that should have moved. Far short of
 * the minute, so a call that waited it out fails here, not at the
 * test's own timeout.
 */
export const MOVES_WITHIN_MS = 2_000;

/** What each test leaves to be undone once it ends. */
export const disposers: (() => void)[] = [];
afterEach(() => {
	for (const dispose of disposers.splice(0)) dispose();
});

/** A bus with a job host that records what it was asked to hold. */
export function recordingHost() {
	const bus = createEventBus();
	const specs: JobSpec[] = [];
	disposers.push(
		announceJobHost(bus, {
			start(spec) {
				specs.push(spec);
				return {
					id: `j${specs.length}`,
					signal: new AbortController().signal,
					finish: () => {},
					onDelivered: () => {},
					withdraw: () => false,
				};
			},
		}),
	);
	return { bus, specs };
}

/**
 * A bus with a job host whose jobs a test can stop, newest last. Each
 * still running as its test ends is stopped, as its session would.
 */
export function stoppableHost() {
	const bus = createEventBus();
	const jobs: AbortController[] = [];
	const start = () => {
		const controller = new AbortController();
		jobs.push(controller);
		return {
			id: `j${jobs.length}`,
			signal: controller.signal,
			finish: () => {},
			onDelivered: () => {},
			withdraw: () => false,
		};
	};
	disposers.push(announceJobHost(bus, { start }), () => {
		for (const job of jobs) job.abort(jobStopReason("agent"));
	});
	return { bus, jobs };
}

/**
 * A script whose work is `run`, handed off on `bus` as a job after
 * `afterMs`; `signal` is its call's own, where a case stops the call.
 */
export function scriptHandedOff(
	bus: ReturnType<typeof createEventBus>,
	run: () => Promise<AgentToolResult<undefined>>,
	afterMs = 10,
	signal?: AbortSignal,
): Promise<AgentToolResult<unknown>> {
	return runOrHandOff({
		kind: "codemode",
		label: "a script",
		noun: "background script",
		stopping: (jobId) => `Stop it with ${jobId}.`,
		filePrefix: "pi-test",
		session: SESSION,
		nested: false,
		signal,
		onUpdate: undefined,
		bus,
		afterMs,
		run,
	});
}

/** A call's result saying `text`. */
export const said = (text: string): AgentToolResult<undefined> => ({
	content: [{ type: "text", text }],
	details: undefined,
});

/** A call that runs until it is told to end. */
export function controllable() {
	let end: (result: AgentToolResult<undefined>) => void = () => {};
	const run = () =>
		new Promise<AgentToolResult<undefined>>((resolve) => {
			end = resolve;
		});
	return { run, end: (result: AgentToolResult<undefined>) => end(result) };
}

/** The text a result says, or what a call that never answered says. */
export async function answered(
	running: Promise<AgentToolResult<unknown>>,
): Promise<string> {
	const late = new Promise<string>((resolve) =>
		setTimeout(() => resolve("no answer in time"), MOVES_WITHIN_MS),
	);
	const result = await Promise.race([running, late]);
	if (typeof result === "string") return result;
	return result.content
		.map((block) => (block.type === "text" ? block.text : ""))
		.join("");
}
