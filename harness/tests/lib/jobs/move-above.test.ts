/**
 * A call that would hold the call it runs under asks that one to move
 * to the background now: the call above moves at once and says why, an
 * ask from under another call moves nothing, and one nothing hears is
 * answered no, so its asker can say what is true where it runs.
 */

import {
	type AgentToolResult,
	createEventBus,
} from "@earendil-works/pi-coding-agent";
import { afterEach, describe, expect, it } from "vitest";
import { runOrHandOff } from "../../../lib/jobs/hand-off.ts";
import { announceJobHost, type JobSpec } from "../../../lib/jobs/index.ts";
import { askMoveAbove } from "../../../lib/jobs/move-above.ts";

/** A minute, as a call waits before it moves on its own. */
const MINUTE_MS = 60_000;

/**
 * How long a test waits for a call that should have moved. Far short of
 * the minute, so a call that waited it out fails here, not at the
 * test's own timeout.
 */
const MOVES_WITHIN_MS = 2_000;

const WHY = "A call it made sleeps ten seconds or more";

const disposers: (() => void)[] = [];
afterEach(() => {
	for (const dispose of disposers.splice(0)) dispose();
});

/** A bus with a job host that records what it was asked to hold. */
function recordingHost() {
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

const said = (text: string): AgentToolResult<undefined> => ({
	content: [{ type: "text", text }],
	details: undefined,
});

/** A call that runs until it is told to end. */
function controllable() {
	let end: (result: AgentToolResult<undefined>) => void = () => {};
	const run = () =>
		new Promise<AgentToolResult<undefined>>((resolve) => {
			end = resolve;
		});
	return { run, end: (result: AgentToolResult<undefined>) => end(result) };
}

/** Run a script's call numbered `toolCallId` through the hand-off. */
function script(
	bus: ReturnType<typeof createEventBus>,
	run: () => Promise<AgentToolResult<undefined>>,
	{ toolCallId = "t1", nested = false } = {},
) {
	return runOrHandOff({
		kind: "codemode",
		label: "a script that pauses",
		noun: "background script",
		stopping: (jobId) => `Stop it with ${jobId}.`,
		filePrefix: "pi-test",
		session: `test-${process.pid}`,
		toolCallId,
		nested,
		signal: undefined,
		onUpdate: undefined,
		bus,
		run,
		afterMs: MINUTE_MS,
	});
}

/** The text a result says, or what a call that never answered says. */
async function answered(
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

describe("a call that asks the one above it to move", () => {
	it("moves it to the background at once, its answer saying why", async () => {
		const { bus, specs } = recordingHost();
		const work = controllable();
		const running = script(bus, work.run);

		expect(askMoveAbove(bus, "t1/2", WHY), "taken").toBe(true);
		const text = await answered(running);

		expect(specs, "the script moved to a job").toHaveLength(1);
		expect(text).toContain(`${WHY}, so it now runs as background script j1.`);
		work.end(said("done"));
	});

	it("is taken as things stand once the one above has moved", async () => {
		const { bus, specs } = recordingHost();
		const work = controllable();
		const running = script(bus, work.run);
		askMoveAbove(bus, "t1/2", WHY);
		await answered(running);

		expect(askMoveAbove(bus, "t1/3", WHY), "taken again").toBe(true);
		expect(specs, "no second job").toHaveLength(1);
		work.end(said("done"));
	});

	it("moves nothing it does not run under", async () => {
		const { bus, specs } = recordingHost();
		const work = controllable();
		const running = script(bus, work.run);

		expect(askMoveAbove(bus, "t12/2", WHY), "another call's").toBe(false);
		expect(askMoveAbove(bus, "t1", WHY), "the call's own").toBe(false);
		work.end(said("done"));

		expect(await answered(running)).toBe("done");
		expect(specs, "no job was started").toEqual([]);
	});

	it("is answered no where the one above can't be handed off", async () => {
		const { bus, specs } = recordingHost();
		const work = controllable();
		const running = script(bus, work.run, { nested: true });

		expect(askMoveAbove(bus, "t1/2", WHY), "taken by nobody").toBe(false);
		work.end(said("done"));

		expect(await answered(running)).toBe("done");
		expect(specs, "no job was started").toEqual([]);
	});

	it("is answered no once the one above has ended", async () => {
		const { bus } = recordingHost();
		const work = controllable();
		const running = script(bus, work.run);
		work.end(said("done"));
		await answered(running);

		expect(askMoveAbove(bus, "t1/2", WHY), "taken by nobody").toBe(false);
	});
});
