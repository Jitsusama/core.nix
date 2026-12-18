/**
 * A call that would hold the call it runs under asks that one to move
 * to the background now: the call above moves at once and says why, an
 * ask from under another call moves nothing, and one nothing hears is
 * answered no, so its asker can say what is true where it runs.
 */

import type {
	AgentToolResult,
	createEventBus,
} from "@earendil-works/pi-coding-agent";
import { describe, expect, it } from "vitest";
import { runOrHandOff } from "../../../lib/jobs/hand-off.ts";
import { askMoveAbove } from "../../../lib/jobs/move-above.ts";
import {
	answered,
	controllable,
	MINUTE_MS,
	recordingHost,
	said,
} from "./support/calls.ts";

const WHY = "A call it made sleeps ten seconds or more";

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
