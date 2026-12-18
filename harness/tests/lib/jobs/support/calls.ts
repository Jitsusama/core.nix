/**
 * What the tests of a call moving to the background share: a job host
 * that records what it is asked to hold, a call that runs until told
 * to end, what a call answered, and how long each waits.
 */

import {
	type AgentToolResult,
	createEventBus,
} from "@earendil-works/pi-coding-agent";
import { afterEach } from "vitest";
import { announceJobHost, type JobSpec } from "../../../../lib/jobs/index.ts";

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
